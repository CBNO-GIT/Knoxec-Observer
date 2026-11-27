import { useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { AudioLines, Check, ChevronRight, Circle, Download, FileAudio, LoaderCircle, Mic, Plus, Sparkles, TriangleAlert, X } from "lucide-react";
import { api, DOC_EXT, errText, fmtDateTime, glossaryKey, LANGS, onStage, promptLang, subjectsOf, templateFor, whisperHint } from "../api";
import SubjectFields from "../components/SubjectFields";
import RolePicker from "../components/RolePicker";
import { ReceiveDialog } from "../components/Share";
import { cn } from "../lib/cn";
import { useI18n } from "../i18n";
import type { Prefs, RoleId, Screen, SetupState, StageEvent, Summary } from "../types";
import { Alert, Badge, Button, Card, CardHeader, Dot, EmptyState, Label, PageHeader, Progress, Select } from "../components/ui";

interface Props {
  state: SetupState;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  items: Summary[];
  onOpen: (id: string) => void;
  go: (s: Screen) => void;
  ready: boolean;
}

const EXT = ["mp3", "m4a", "wav", "flac", "ogg", "mp4", "mkv", "webm", "aac"];
const STEP_OF: Record<string, number> = { decoderen: 0, ontruisen: 0, transcriberen: 1, sprekers: 1, samenvatten: 2, samenvoegen: 2, structureren: 3 };

export default function Home({ state, prefs, setPrefs, items, onOpen, go, ready }: Props) {
  const { t, r, locale, lang } = useI18n();
  const STEPS = [t("Audio inlezen"), t("Transcriberen"), t("Samenvatten"), t("{output} opstellen", { output: r.output })];
  const [file, setFile] = useState<string | null>(null);
  const [receiving, setReceiving] = useState(false);
  const [subject, setSubject] = useState("");
  const [docs, setDocs] = useState<string[]>([]);
  const [role, setRole] = useState<RoleId>(prefs.role);
  const [busy, setBusy] = useState(false);
  const [stage, setStage] = useState<StageEvent | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [partialId, setPartialId] = useState<string | null>(null);
  const [dragging, setDragging] = useState(false);
  const busyRef = useRef(false);
  busyRef.current = busy;

  useEffect(() => {
    const un = onStage(setStage);
    return () => { un.then((f) => f()); };
  }, []);

  useEffect(() => {
    const un = getCurrentWebview().onDragDropEvent((e) => {
      if (e.payload.type === "enter" || e.payload.type === "over") setDragging(true);
      else setDragging(false);
      if (e.payload.type === "drop" && !busyRef.current) {
        const p = e.payload.paths.find((x) => EXT.includes(x.split(".").pop()?.toLowerCase() ?? ""));
        if (p) setFile(p);
      }
    });
    return () => { un.then((f) => f()); };
  }, []);

  async function pick() {
    const r = await open({ multiple: false, filters: [{ name: t("Audio en video"), extensions: EXT }] });
    if (typeof r === "string") setFile(r);
  }

  async function pickDocs() {
    const r = await open({ multiple: true, filters: [{ name: t("Dia's en documenten"), extensions: DOC_EXT }] });
    const list = Array.isArray(r) ? r : typeof r === "string" ? [r] : [];
    setDocs((d) => [...new Set([...d, ...list])].slice(0, 10));
  }

  async function start() {
    if (!file) return;
    setBusy(true);
    setError(null);
    setPartialId(null);
    setStage(null);
    try {
      const extra = docs.length ? await api.documentKeywords(docs).catch(() => "") : "";
      const item = await api.transcribe(file, prefs.whisperId, prefs.language, whisperHint(subject, prefs.glossary[glossaryKey(subject)] ?? "", extra), prefs.denoise, subject.trim() || null, prefs.keepAudio, prefs.speakers);
      setPartialId(item.id);
      for (const d of docs) await api.attachDocument(item.id, d).catch(() => {});
      await api.generateNotes(item.id, prefs.llmId, subject || null, promptLang(prefs.language, lang), role, templateFor(prefs, subject));
      setDocs([]);
      setFile(null);
      setSubject("");
      onOpen(item.id);
    } catch (e) {
      setError(errText(e));
    } finally {
      setBusy(false);
    }
  }

  const current = stage ? STEP_OF[stage.stage] ?? 0 : 0;
  const pct = stage && stage.total > 0 ? (stage.done / stage.total) * 100 : 0;
  const w = state.whisper.find((x) => x.id === prefs.whisperId);
  const l = state.llm.find((x) => x.id === prefs.llmId);
  const name = file?.split(/[\\/]/).pop();

  return (
    <div>
      <PageHeader
        title={r.newItem}
        description={t("Zet een opname om in een transcript en {output}, of neem live op.", { output: r.output.toLowerCase() })}
        actions={
          <>
            <Button onClick={() => setReceiving(true)} disabled={busy} title={t("Ontvangen van een klasgenoot")}><Download /> {t("Ontvangen")}</Button>
            <Button onClick={() => go("live")} disabled={busy}><Mic /> {t("Live opnemen")}</Button>
            <Button variant="primary" onClick={pick} disabled={busy}><Plus /> {t("Bestand kiezen")}</Button>
          </>
        }
      />

      {receiving && <ReceiveDialog onClose={() => setReceiving(false)} onReceived={(it) => { setReceiving(false); onOpen(it.id); }} />}

      {!ready && (
        <Alert tone="warning" icon={TriangleAlert} className="mb-4">
          {t("Nog niet alles is geïnstalleerd.")}{" "}
          <button className="font-medium text-white underline underline-offset-2" onClick={() => go("setup")}>{t("Open de installatie")}</button>
        </Alert>
      )}

      <div className="grid gap-4 lg:grid-cols-3">
        <div className="space-y-4 lg:col-span-2">
          <Card className={cn("border-dashed transition-colors", dragging && "border-zinc-400 bg-elevated")}>
            {file ? (
              <div className="flex items-center gap-3 px-4 py-3.5">
                <div className="flex size-9 items-center justify-center rounded-md border border-line bg-elevated"><FileAudio className="size-4 text-muted" /></div>
                <div className="min-w-0 flex-1">
                  <div className="truncate text-[13px] font-medium">{name}</div>
                  <div className="truncate text-xs text-faint">{file}</div>
                </div>
                <Button variant="ghost" size="sm" disabled={busy} onClick={pick}>{t("Wijzig")}</Button>
                <Button variant="ghost" size="icon" disabled={busy} onClick={() => setFile(null)} title={t("Verwijderen")}><X /></Button>
              </div>
            ) : (
              <EmptyState
                icon={AudioLines}
                title={t("Sleep een opname hierheen")}
                description={t("Of kies een bestand. Ondersteund: mp3, m4a, wav, flac, ogg, mp4, mkv en webm.")}
                action={<Button size="sm" onClick={pick}>{t("Bestand kiezen")}</Button>}
              />
            )}
          </Card>

          <Card>
            <CardHeader title={t("Opties")} description={t("Gelden voor deze {item}.", { item: r.item })} />
            <div className="grid gap-4 p-4 sm:grid-cols-2">
              <div>
                <Label>{t("Gesproken taal")}</Label>
                <Select value={prefs.language} disabled={busy} onChange={(e) => setPrefs({ ...prefs, language: e.target.value })}>
                  {LANGS.map((x) => <option key={x.code} value={x.code}>{t(x.label)}</option>)}
                </Select>
              </div>
              <SubjectFields subject={subject} setSubject={setSubject} prefs={prefs} setPrefs={setPrefs} disabled={busy} subjects={subjectsOf(items)} />
              <RolePicker prefs={prefs} value={role} onChange={setRole} disabled={busy} />
              <div className="sm:col-span-2">
                <Label hint={t("optioneel · PDF, PowerPoint of Word")}>{t("Dia's of documenten bij deze {item}", { item: r.item })}</Label>
                <div className="flex flex-wrap items-center gap-2">
                  {docs.map((d) => (
                    <span key={d} className="inline-flex items-center gap-1.5 rounded-md border border-line bg-elevated px-2 py-1 text-xs">
                      {d.split(/[\\/]/).pop()}
                      <button disabled={busy} className="text-faint hover:text-white" onClick={() => setDocs(docs.filter((x) => x !== d))}><X className="size-3" /></button>
                    </span>
                  ))}
                  <Button size="sm" disabled={busy} onClick={pickDocs}><Plus /> {t("Toevoegen")}</Button>
                </div>
                <p className="mt-1.5 text-xs text-faint">{t("Helpt het taalmodel met de juiste begrippen en structuur, en Whisper met vaktermen.")}</p>
              </div>
            </div>
            <div className="flex items-center justify-between gap-3 border-t border-line px-4 py-3">
              <p className="text-xs text-faint">{t("Neem alleen op met toestemming en deel transcripten niet zonder akkoord.")}</p>
              <Button variant="primary" disabled={!file || busy || !ready} onClick={start}>
                {busy ? <LoaderCircle className="animate-spin" /> : <Sparkles />}
                {busy ? t("Bezig…") : r.makeOutput}
              </Button>
            </div>
          </Card>

          {(busy || error) && (
            <Card>
              <CardHeader title={busy ? t("Bezig met verwerken") : t("Er ging iets mis")} description={busy ? t("Laat de app open staan. Een lange opname duurt een paar minuten.") : undefined} />
              {busy && (
                <ol className="space-y-2.5 p-4">
                  {STEPS.map((label, i) => {
                    const done = i < current;
                    const active = i === current;
                    return (
                      <li key={label} className="flex items-center gap-3">
                        <span className={cn("flex size-5 items-center justify-center rounded-full border", done ? "border-white bg-white text-black" : active ? "border-white text-white" : "border-line text-faint")}>
                          {done ? <Check className="size-3" strokeWidth={3} /> : active ? <LoaderCircle className="size-3 animate-spin" /> : <Circle className="size-1.5 fill-current" />}
                        </span>
                        <span className={cn("w-40 text-[13px]", active || done ? "text-white" : "text-faint")}>{label}</span>
                        {active && stage && (stage.stage === "transcriberen" || stage.total > 1) && (
                          <div className="flex flex-1 items-center gap-3">
                            <Progress value={pct} />
                            <span className="w-16 text-end font-mono text-[11px] text-muted">
                              {stage.stage === "transcriberen" ? `${Math.round(pct)}%` : `${Math.min(stage.done + 1, stage.total)}/${stage.total}`}
                            </span>
                          </div>
                        )}
                      </li>
                    );
                  })}
                </ol>
              )}
              {error && (
                <div className="space-y-3 p-4">
                  <Alert tone="danger" icon={TriangleAlert}>{error}</Alert>
                  {partialId && <Button size="sm" onClick={() => onOpen(partialId)}>{t("Transcript is wel gelukt: openen")}</Button>}
                </div>
              )}
            </Card>
          )}
        </div>

        <div className="space-y-4">
          <Card>
            <CardHeader title={t("Systeem")} action={<Button variant="ghost" size="sm" onClick={() => go("setup")}>{t("Beheren")}</Button>} />
            <dl className="divide-y divide-line text-xs">
              {[
                [t("Spraakmodel"), w ? t(w.label) : "-", !!w?.installed],
                ["Ollama", state.ollama.running ? `${t("draait")}${state.ollama.version ? ` · v${state.ollama.version}` : ""}` : t("draait niet"), state.ollama.running],
                [t("Taalmodel"), l ? t(l.label) : "-", !!l?.installed],
                [t("Opslag"), state.library_encrypted ? t("versleuteld") : t("alleen in geheugen"), state.library_encrypted],
              ].map(([k, v, ok]) => (
                <div key={k as string} className="flex items-center justify-between gap-3 px-4 py-2.5">
                  <dt className="text-muted">{k}</dt>
                  <dd className="flex min-w-0 items-center gap-2 truncate text-white"><span className="truncate">{v}</span><Dot ok={ok as boolean} /></dd>
                </div>
              ))}
            </dl>
          </Card>

          <Card>
            <CardHeader title={t("Recent")} action={items.length > 0 ? <Button variant="ghost" size="sm" onClick={() => go("library")}>{t("Alles")}</Button> : undefined} />
            {items.length === 0 ? (
              <p className="px-4 py-6 text-center text-xs text-faint">{t("Nog geen {items}.", { items: r.items })}</p>
            ) : (
              <ul className="divide-y divide-line">
                {items.slice(0, 5).map((i) => (
                  <li key={i.id}>
                    <button onClick={() => onOpen(i.id)} className="flex w-full items-center gap-2 px-4 py-2.5 text-start hover:bg-hover">
                      <div className="min-w-0 flex-1">
                        <div className="truncate text-[13px]">{i.title}</div>
                        <div className="text-[11px] text-faint">{fmtDateTime(i.created_ms, locale)}</div>
                      </div>
                      {!i.has_notes && <Badge tone="warning">{t("transcript")}</Badge>}
                      <ChevronRight className="size-3.5 text-faint" />
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </Card>
        </div>
      </div>
    </div>
  );
}
