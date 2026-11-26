import { useState } from "react";
import { AudioLines, Bot, CircleCheck, Cpu, Download, HardDrive, LoaderCircle, MemoryStick, Monitor, Play, RefreshCw, Server, TriangleAlert } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { api, errText, fmtBytes, onDownload } from "../api";
import { cn } from "../lib/cn";
import { useI18n } from "../i18n";
import type { DownloadEvent, Prefs, SetupState } from "../types";
import { Alert, Badge, Button, Card, CardHeader, PageHeader, Progress } from "../components/ui";

interface Props {
  state: SetupState;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  refresh: () => Promise<SetupState | null>;
  onDone: () => void;
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const GB = 1024 ** 3;

function Stat({ icon: Icon, label, value, warn }: { icon: LucideIcon; label: string; value: string; warn?: boolean }) {
  return (
    <div className="min-w-0 px-4 py-3">
      <div className="mb-1 flex items-center gap-1.5 text-xs text-muted"><Icon className="size-3.5" /> {label}</div>
      <div className={cn("truncate text-[13px] font-medium", warn && "text-amber-400")} title={value}>{value}</div>
    </div>
  );
}

function Status({ ok, okText, badText }: { ok: boolean; okText: string; badText: string }) {
  return ok ? <Badge tone="success"><CircleCheck className="size-3" /> {okText}</Badge> : <Badge tone="warning">{badText}</Badge>;
}

function Choice({ checked, disabled, onSelect, title, meta, recommended, installed, warn }: {
  checked: boolean; disabled: boolean; onSelect: () => void; title: string; meta: string; recommended: boolean; installed: boolean; warn?: string;
}) {
  const { t } = useI18n();
  return (
    <label className={cn("flex cursor-pointer items-start gap-3 rounded-md border px-3 py-2.5 transition-colors", checked ? "border-zinc-500 bg-elevated" : "border-line hover:bg-hover", disabled && "cursor-not-allowed opacity-60")}>
      <input type="radio" className="mt-1" checked={checked} disabled={disabled} onChange={onSelect} />
      <div className="min-w-0 flex-1">
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-[13px] font-medium">{title}</span>
          {recommended && <Badge tone="solid">{t("Aanbevolen")}</Badge>}
          {installed && <Badge tone="success">{t("Geïnstalleerd")}</Badge>}
        </div>
        <div className="text-xs text-muted">{meta}</div>
        {warn && <div className="mt-0.5 text-xs text-amber-400">{warn}</div>}
      </div>
    </label>
  );
}

export default function Wizard({ state, prefs, setPrefs, refresh, onDone }: Props) {
  const { t, r } = useI18n();
  const [running, setRunning] = useState(false);
  const [step, setStep] = useState("");
  const [progress, setProgress] = useState<DownloadEvent | null>(null);
  const [error, setError] = useState<string | null>(null);

  const w = state.whisper.find((x) => x.id === prefs.whisperId) ?? state.whisper[0];
  const l = state.llm.find((x) => x.id === prefs.llmId) ?? state.llm[0];
  const ready = w.installed && state.ollama.running && l.installed;
  const ram = Math.round(state.system.total_ram_gb);
  const missingGb = (w.installed ? 0 : w.bytes / GB) + (l.installed ? 0 : l.approx_gb) + (state.ollama.running ? 0 : state.ollama_installer?.approx_gb ?? 0);
  const lowDisk = state.system.free_disk_gb > 0 && missingGb > state.system.free_disk_gb;

  async function waitForOllama(timeoutMs: number, tryStart: boolean): Promise<boolean> {
    const t0 = Date.now();
    let lastStart = 0;
    while (Date.now() - t0 < timeoutMs) {
      const s = await refresh();
      if (s?.ollama.running) return true;
      if (tryStart && Date.now() - lastStart > 20_000) {
        lastStart = Date.now();
        api.startOllama().catch(() => {});
      }
      await sleep(2000);
    }
    return false;
  }

  async function installAll() {
    setRunning(true);
    setError(null);
    const un = await onDownload(setProgress);
    try {
      let s: SetupState = state;
      if (!w.installed) {
        setStep(t("Spraakmodel downloaden: {name}", { name: t(w.label) }));
        await api.downloadWhisper(w.id);
        s = (await refresh()) ?? s;
      }
      if (!s.ollama.running) {
        setProgress(null);
        setStep(t("Kijken of Ollama al geïnstalleerd is…"));
        api.startOllama().catch(() => {});
        let ok = await waitForOllama(10_000, false);
        if (!ok) {
          if (!s.ollama_installer) throw new Error(t("Installeer Ollama via https://ollama.com/download en klik daarna op ‘Opnieuw controleren’."));
          setStep(t("Ollama downloaden ({gb} GB)", { gb: s.ollama_installer.approx_gb }));
          await api.installOllama();
          setProgress(null);
          setStep(t("Klik door de installatie van Ollama. Ik wacht tot het klaar is…"));
          ok = await waitForOllama(15 * 60_000, true);
        }
        if (!ok) throw new Error(t("Ollama draait nog niet. Rond de installatie af en klik op ‘Opnieuw controleren’."));
        s = (await refresh()) ?? s;
      }
      if (!s.llm.find((x) => x.id === l.id)?.installed) {
        setStep(t("Taalmodel downloaden: {name}", { name: t(l.label) }));
        await api.pullLlm(l.id);
      }
      await refresh();
      setStep("");
    } catch (e) {
      setError(errText(e));
    } finally {
      un();
      setProgress(null);
      setRunning(false);
    }
  }

  const pct = progress && progress.total > 0 ? (progress.downloaded / progress.total) * 100 : 0;

  return (
    <div>
      <PageHeader
        title={t("Installatie")}
        description={t("Alles draait lokaal. Deze wizard downloadt wat ontbreekt en controleert of alles werkt.")}
        actions={
          <>
            <Button disabled={running} onClick={() => { setError(null); refresh(); }}><RefreshCw /> {t("Opnieuw controleren")}</Button>
            {ready ? (
              <Button variant="primary" onClick={onDone}>{t("Naar de app")}</Button>
            ) : (
              <Button variant="primary" disabled={running} onClick={installAll}>
                {running ? <LoaderCircle className="animate-spin" /> : <Download />} {running ? t("Bezig…") : error ? t("Opnieuw proberen") : t("Alles installeren")}
              </Button>
            )}
          </>
        }
      />

      <div className="space-y-4">
        {(running || error || ready) && (
          <Card className="p-4">
            {running && (
              <div className="space-y-2">
                <div className="flex items-center justify-between gap-3 text-[13px]">
                  <span className="flex items-center gap-2"><LoaderCircle className="size-3.5 animate-spin text-muted" /> {step}</span>
                  {progress && progress.total > 0 && <span className="font-mono text-[11px] text-muted">{fmtBytes(progress.downloaded)} / {fmtBytes(progress.total)}</span>}
                </div>
                {progress && <Progress value={pct} />}
                {progress && progress.total === 0 && progress.status && <div className="text-xs text-faint">{progress.status}</div>}
              </div>
            )}
            {!running && error && <Alert tone="danger" icon={TriangleAlert}>{error}</Alert>}
            {!running && !error && ready && <Alert tone="success" icon={CircleCheck}>{t("Alles staat klaar. Je kunt {items} verwerken.", { items: r.items })}</Alert>}
          </Card>
        )}

        <Card>
          <CardHeader title={t("Jouw computer")} icon={Monitor} />
          <div className="grid grid-cols-2 divide-x divide-line md:grid-cols-4">
            <Stat icon={Monitor} label={t("Systeem")} value={state.system.os || state.platform} />
            <Stat icon={Cpu} label={t("Processor")} value={`${t("{n} kernen", { n: state.system.cpu_cores })}${state.system.apple_silicon ? " · Apple Silicon" : ""}`} />
            <Stat icon={MemoryStick} label={t("Geheugen")} value={`${ram} GB`} warn={ram < 8} />
            <Stat icon={HardDrive} label={t("Vrije schijf")} value={`${state.system.free_disk_gb.toFixed(0)} GB`} warn={lowDisk} />
          </div>
          {lowDisk && (
            <div className="border-t border-line p-3">
              <Alert tone="warning" icon={TriangleAlert}>{t("Je hebt ongeveer {need} GB nodig, maar er is {free} GB vrij.", { need: missingGb.toFixed(1), free: state.system.free_disk_gb.toFixed(1) })}</Alert>
            </div>
          )}
        </Card>

        <Card>
          <CardHeader title={t("Spraakmodel (Whisper)")} description={t("Zet spraak om in tekst.")} icon={AudioLines} action={<Status ok={w.installed} okText={t("Klaar")} badText={t("Ontbreekt")} />} />
          <div className="space-y-2 p-4">
            {state.whisper.map((m) => (
              <Choice
                key={m.id}
                checked={prefs.whisperId === m.id}
                disabled={running}
                onSelect={() => setPrefs({ ...prefs, whisperId: m.id })}
                title={t(m.label)}
                meta={`${t(m.description)} · ${fmtBytes(m.bytes)}`}
                recommended={m.id === state.recommendation.whisper_id}
                installed={m.installed}
                warn={m.min_ram_gb > ram ? t("Zwaar voor {ram} GB geheugen.", { ram }) : undefined}
              />
            ))}
          </div>
        </Card>

        <Card>
          <CardHeader
            title="Ollama"
            description={t("Voert het taalmodel lokaal uit.")}
            icon={Server}
            action={<Status ok={state.ollama.running} okText={`${t("Draait")}${state.ollama.version ? ` · v${state.ollama.version}` : ""}`} badText={t("Draait niet")} />}
          />
          {!state.ollama.running && (
            <div className="flex flex-wrap items-center justify-between gap-3 p-4">
              <p className="text-xs text-muted">
                {t("Al geïnstalleerd? Start het hier. Anders download ik het via ‘Alles installeren’.")}{state.ollama_installer ? ` (${state.ollama_installer.approx_gb} GB)` : ""}
              </p>
              <Button size="sm" disabled={running} onClick={() => api.startOllama().then(() => sleep(2500)).then(refresh).catch((e) => setError(errText(e)))}><Play /> {t("Start Ollama")}</Button>
            </div>
          )}
        </Card>

        <Card>
          <CardHeader title={t("Taalmodel")} description={t("Schrijft de {output}.", { output: r.output.toLowerCase() })} icon={Bot} action={<Status ok={l.installed} okText={t("Klaar")} badText={t("Ontbreekt")} />} />
          <div className="space-y-2 p-4">
            {state.llm.map((m) => (
              <Choice
                key={m.id}
                checked={prefs.llmId === m.id}
                disabled={running}
                onSelect={() => setPrefs({ ...prefs, llmId: m.id })}
                title={t(m.label)}
                meta={t("{tag} · ongeveer {gb} GB · {ram} GB geheugen of meer", { tag: m.ollama_tag, gb: m.approx_gb, ram: m.min_ram_gb })}
                recommended={m.id === state.recommendation.llm_id}
                installed={m.installed}
                warn={m.min_ram_gb > ram ? t("Kan traag of onstabiel zijn op deze computer.") : undefined}
              />
            ))}
          </div>
        </Card>
      </div>
    </div>
  );
}
