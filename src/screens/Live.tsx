import { useEffect, useRef, useState } from "react";
import { History, LoaderCircle, Mic, MicOff, NotebookPen, Pause, Play, RefreshCw, Sparkles, Square, Star, TriangleAlert, X } from "lucide-react";
import { api, errText, fmtClock, glossaryKey, LANGS, liveApi, onLive, onStage, promptLang, subjectsOf, templateFor, whisperHint } from "../api";
import SubjectFields from "../components/SubjectFields";
import RolePicker from "../components/RolePicker";
import { cn } from "../lib/cn";
import { useI18n } from "../i18n";
import { egg, saysExam } from "../eggs";
import type { InputDevice, OwnNote, Prefs, RoleId, Screen, Segment, SetupState, StageEvent, Summary } from "../types";
import { Alert, Badge, Button, Card, CardHeader, EmptyState, Input, Kbd, Label, PageHeader, Progress, Select } from "../components/ui";

interface Props {
  state: SetupState;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  onOpen: (id: string) => void;
  go: (s: Screen) => void;
  items: Summary[];
  /** Vak uit het rooster ("je les begint"). */
  initialSubject?: string;
}

type Phase = "idle" | "starting" | "recording" | "stopping" | "notes";

/** Zelfde venster als in de Rust-kern (notes::MARK_BEFORE_MS / MARK_AFTER_MS). */
const MARK_BEFORE = 30_000;
const MARK_AFTER = 5_000;
const isMarked = (s: Segment, marks: number[]) => marks.some((m) => s.end_ms > m - MARK_BEFORE && s.start_ms < m + MARK_AFTER);


const defaultTitle = (subject: string, locale: string, item: string) => {
  const d = new Date().toLocaleString(locale, { day: "numeric", month: "long", hour: "2-digit", minute: "2-digit" });
  return subject.trim() ? `${subject.trim()} · ${d}` : `Live ${item} · ${d}`;
};

/** Volume als balkjes, op een logaritmische schaal zoals je oor het hoort. */
function LevelMeter({ level, active }: { level: number; active: boolean }) {
  const db = level > 0 ? 20 * Math.log10(level) : -100;
  const pct = Math.max(0, Math.min(1, (db + 55) / 50));
  const bars = 24;
  return (
    <div className="flex h-6 items-end gap-[3px]" aria-hidden>
      {Array.from({ length: bars }, (_, i) => {
        const on = active && i / bars < pct;
        return (
          <div
            key={i}
            className={cn("w-1 rounded-sm transition-colors duration-75", on ? (i > bars * 0.85 ? "bg-amber-400" : "bg-white") : "bg-elevated")}
            style={{ height: `${30 + (i / bars) * 70}%` }}
          />
        );
      })}
    </div>
  );
}

export default function Live({ state, prefs, setPrefs, onOpen, go, items, initialSubject }: Props) {
  const { t, r, locale, lang } = useI18n();
  const STAGE_LABEL: Record<string, string> = {
    samenvatten: t("Delen van de opname samenvatten"),
    samenvoegen: t("Samenvattingen samenvoegen"),
    structureren: t("{output} opstellen", { output: r.output }),
  };
  const [mics, setMics] = useState<InputDevice[] | null>(null);
  const [micError, setMicError] = useState<string | null>(null);
  const [subject, setSubject] = useState(initialSubject ?? "");
  const [phase, setPhase] = useState<Phase>("idle");
  const [paused, setPaused] = useState(false);
  const [busy, setBusy] = useState(false);
  const [segments, setSegments] = useState<Segment[]>([]);
  const [level, setLevel] = useState(0);
  const [elapsed, setElapsed] = useState(0);
  const [title, setTitle] = useState("");
  const [deviceName, setDeviceName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [stage, setStage] = useState<StageEvent | null>(null);
  const [savedId, setSavedId] = useState<string | null>(null);
  const [quiet, setQuiet] = useState(0);
  const [marks, setMarks] = useState<number[]>([]);
  const [ownNotes, setOwnNotes] = useState<OwnNote[]>([]);
  const [role, setRole] = useState<RoleId>(prefs.role);
  const [draft, setDraft] = useState("");
  const [markFlash, setMarkFlash] = useState<number | null>(null);
  const [catchUp, setCatchUp] = useState<{ loading: boolean; text: string | null; error: string | null; at: number } | null>(null);
  // Easter eggs tijdens een opname.
  const eggs = useRef({ examAt: 0, important: [] as number[], missed: 0, long: false, lastSpeech: Date.now(), silent: false });
  const examRef = useRef<() => void>(() => {});
  const flashTimer = useRef<number | undefined>(undefined);
  const scroller = useRef<HTMLDivElement>(null);
  const stick = useRef(true);

  const whisper = state.whisper.find((w) => w.id === prefs.whisperId);
  const llm = state.llm.find((l) => l.id === prefs.llmId);
  const canRecord = !!whisper?.installed;
  const canNotes = state.ollama.running && !!llm?.installed;

  const loadMics = () => {
    setMicError(null);
    liveApi.microphones().then(setMics).catch((e) => { setMics([]); setMicError(errText(e)); });
  };

  useEffect(() => {
    loadMics();
    // Loopt er al een opname (je was even naar een andere pagina)? Dan gaan we daar verder.
    liveApi.status().then((s) => {
      if (!s.running) return;
      setPhase("recording");
      setPaused(s.paused);
      setSegments(s.segments);
      setElapsed(s.elapsed_ms);
      setTitle(s.title);
      setDeviceName(s.device_name);
      setMarks(s.marks ?? []);
      setOwnNotes(s.own_notes ?? []);
    });
    const unLive = onLive((e) => {
      if (e.type === "level") { setLevel(e.level); setElapsed(e.elapsed_ms); }
      else if (e.type === "segments") {
        setSegments((prev) => [...prev, ...e.segments]);
        setQuiet(0);
        eggs.current.lastSpeech = Date.now();
        eggs.current.silent = false;
        // "Dit komt op het examen": vanzelf als belangrijk markeren.
        if (e.segments.some((x) => saysExam(x.text))) examRef.current();
      }
      else if (e.type === "quiet") setQuiet((n) => n + 1);
      else if (e.type === "busy") setBusy(e.busy);
      else if (e.type === "error") setError(e.message);
    });
    const unStage = onStage(setStage);
    return () => { unLive.then((f) => f()); unStage.then((f) => f()); };
  }, []);

  useEffect(() => {
    const el = scroller.current;
    if (el && stick.current) el.scrollTop = el.scrollHeight;
  }, [segments]);

  const selectedMic = mics?.find((m) => m.id === prefs.micId) ?? mics?.find((m) => m.default) ?? mics?.[0];
  // Systeemgeluid komt als uitvoerapparaat binnen; de naam zetten we hier in de taal van de app.
  const micLabel = (m: { id: string; name: string }) =>
    m.id.startsWith("mix:") ? t("Microfoon + systeemgeluid ({name})", { name: m.name })
      : m.id.startsWith("loopback:") ? t("Systeemgeluid: {name}", { name: m.name })
        : m.name;
  const hasSystemAudio = !!mics?.some((m) => m.id.startsWith("loopback:"));

  async function start() {
    setError(null);
    setSavedId(null);
    setSegments([]);
    setElapsed(0);
    setPaused(false);
    setQuiet(0);
    setMarks([]);
    setOwnNotes([]);
    setDraft("");
    setCatchUp(null);
    eggs.current = { examAt: 0, important: [], missed: 0, long: false, lastSpeech: Date.now(), silent: false };
    const newTitle = defaultTitle(subject, locale, r.item);
    setTitle(newTitle);
    setDeviceName(selectedMic ? micLabel(selectedMic) : t("Standaardmicrofoon"));
    setPhase("starting");
    try {
      await liveApi.start({
        deviceId: selectedMic?.id ?? null,
        deviceName: selectedMic ? micLabel(selectedMic) : null,
        whisperId: prefs.whisperId,
        language: prefs.language,
        title: newTitle,
        hint: whisperHint(subject, prefs.glossary[glossaryKey(subject)] ?? ""),
        denoise: prefs.denoise,
        subject: subject.trim() || null,
        keepAudio: prefs.keepAudio,
        speakers: prefs.speakers,
      });
      setPhase("recording");
    } catch (e) {
      setError(errText(e));
      setPhase("idle");
    }
  }

  async function togglePause() {
    try {
      await liveApi.pause(!paused);
      setPaused(!paused);
    } catch (e) {
      setError(errText(e));
    }
  }

  async function addNote() {
    const text = draft.trim();
    if (!text) return;
    try {
      const n = await liveApi.addNote(text);
      setOwnNotes((x) => [...x, n]);
      setDraft("");
    } catch (e) {
      setError(errText(e));
    }
  }

  async function removeNote(i: number) {
    try {
      await liveApi.removeNote(i);
      setOwnNotes((x) => x.filter((_, j) => j !== i));
    } catch (e) {
      setError(errText(e));
    }
  }

  async function mark(auto = false) {
    if (!auto) {
      // Tien keer "Belangrijk" in één minuut.
      const now = Date.now();
      const recent = [...eggs.current.important.filter((x) => now - x < 60000), now];
      eggs.current.important = recent.length >= 10 ? [] : recent;
      if (recent.length >= 10) egg({ kind: "toast", text: t("Alles belangrijk? Dan is niets belangrijk.") });
    }
    try {
      const at = await liveApi.mark();
      setMarks((m) => (m.some((x) => Math.abs(x - at) <= 3000) ? m : [...m, at]));
      setMarkFlash(at);
      window.clearTimeout(flashTimer.current);
      flashTimer.current = window.setTimeout(() => setMarkFlash(null), 2500);
    } catch (e) {
      setError(errText(e));
    }
  }

  async function missed() {
    eggs.current.missed += 1;
    if (eggs.current.missed === 5) egg({ kind: "toast", text: t("Eerlijk? Alles.") });
    const at = elapsed;
    setCatchUp({ loading: true, text: null, error: null, at });
    try {
      const text = await liveApi.catchUp(prefs.llmId, promptLang(prefs.language, lang), prefs.role, 5);
      setCatchUp({ loading: false, text, error: null, at });
    } catch (e) {
      setCatchUp({ loading: false, text: null, error: errText(e), at });
    }
  }

  examRef.current = () => {
    const now = Date.now();
    if (now - eggs.current.examAt < 30000) return;
    eggs.current.examAt = now;
    mark(true);
    egg({ kind: "toast", text: t("Genoteerd. 📌") });
  };

  // Lang opnemen, of lang niets horen.
  useEffect(() => {
    if (phase === "recording" && elapsed >= 3 * 3600 * 1000 && !eggs.current.long) {
      eggs.current.long = true;
      egg({ kind: "toast", text: t("Respect. Of ben je in slaap gevallen?") });
    }
  }, [elapsed, phase]);
  useEffect(() => {
    if (phase !== "recording") return;
    const id = window.setInterval(() => {
      const g = eggs.current;
      if (paused) { g.lastSpeech = Date.now(); return; }
      if (!g.silent && Date.now() - g.lastSpeech > 10 * 60 * 1000) {
        g.silent = true;
        egg({ kind: "toast", text: t("Hallo? Is de les al gedaan?") });
      }
    }, 30000);
    return () => window.clearInterval(id);
  }, [phase, paused]);

  // Sneltoets B = belangrijk (niet als je in een tekstveld typt).
  const markRef = useRef(mark);
  markRef.current = mark;
  useEffect(() => {
    if (phase !== "recording") return;
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement | null;
      if (e.key.toLowerCase() !== "b" || e.ctrlKey || e.metaKey || e.altKey) return;
      if (el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.isContentEditable)) return;
      e.preventDefault();
      markRef.current();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [phase]);

  async function stop() {
    setPhase("stopping");
    setError(null);
    try {
      const item = await liveApi.stop();
      setSavedId(item.id);
      setSegments(item.transcript);
      if (prefs.liveAutoNotes && canNotes) {
        setPhase("notes");
        setStage(null);
        await api.generateNotes(item.id, prefs.llmId, subject || null, promptLang(prefs.language, lang), role, templateFor(prefs, subject));
      }
      setPhase("idle");
      onOpen(item.id);
    } catch (e) {
      setError(errText(e));
      setPhase("idle");
    }
  }

  const recording = phase === "recording";
  const active = phase !== "idle";

  return (
    <div>
      <PageHeader
        title={t("Live opnemen")}
        description={t("Observer luistert mee en schrijft de {item} uit terwijl ze bezig is.", { item: r.item })}
        actions={
          !active ? (
            <Button variant="primary" disabled={!canRecord || mics?.length === 0} onClick={start}><Mic /> {t("Start opname")}</Button>
          ) : recording ? (
            <>
              <Button onClick={() => mark()} title={t("Markeer wat net gezegd werd als belangrijk (sneltoets B)")}><Star className={cn(markFlash !== null && "fill-amber-400 text-amber-400")} /> {t("Belangrijk")}</Button>
              <Button onClick={missed} disabled={!canNotes || catchUp?.loading} title={canNotes ? t("Samenvatting van de laatste 5 minuten") : t("Ollama of het taalmodel is nog niet klaar.")}>
                {catchUp?.loading ? <LoaderCircle className="animate-spin" /> : <History />} {t("Wat heb ik gemist?")}
              </Button>
              <Button onClick={togglePause}>{paused ? <Play /> : <Pause />} {paused ? t("Hervatten") : t("Pauzeren")}</Button>
              <Button variant="primary" onClick={stop}><Square className="fill-current" /> {t("Stoppen")}</Button>
            </>
          ) : undefined
        }
      />

      {!canRecord && (
        <Alert tone="warning" icon={TriangleAlert} className="mb-4">
          {t("Het spraakmodel is nog niet geïnstalleerd.")}{" "}
          <button className="font-medium text-white underline underline-offset-2" onClick={() => go("setup")}>{t("Open de installatie")}</button>
        </Alert>
      )}
      {error && <Alert tone="danger" icon={TriangleAlert} className="mb-4">{error}</Alert>}
      {error && savedId === null && phase === "idle" && segments.length > 0 && (
        <p className="-mt-2 mb-4 text-xs text-muted">{t("Het transcript tot nu toe staat hieronder.")}</p>
      )}

      {!active && (
        <div className="grid gap-4 lg:grid-cols-3">
          <Card className="lg:col-span-2">
            <CardHeader title={t("Opname")} description={prefs.keepAudio ? t("De audio wordt versleuteld bewaard, zodat je hem later kunt terugspelen.") : t("De audio wordt niet bewaard. Alleen de tekst blijft over.")} />
            <div className="grid gap-4 p-4 sm:grid-cols-2">
              <div className="sm:col-span-2">
                <Label hint={<button className="inline-flex items-center gap-1 hover:text-white" onClick={loadMics}><RefreshCw className="size-3" /> {t("Vernieuwen")}</button>}>{t("Microfoon")}</Label>
                {mics === null ? (
                  <div className="flex h-8 items-center gap-2 text-xs text-muted"><LoaderCircle className="size-3.5 animate-spin" /> {t("Microfoons zoeken…")}</div>
                ) : mics.length === 0 ? (
                  <Alert tone="warning" icon={MicOff}>{micError ?? t("Geen microfoon gevonden. Sluit er een aan en klik op Vernieuwen.")}</Alert>
                ) : (
                  <Select value={selectedMic?.id ?? ""} onChange={(e) => setPrefs({ ...prefs, micId: e.target.value })}>
                    {mics.map((m) => <option key={m.id} value={m.id}>{micLabel(m)}{m.default ? ` (${t("standaard")})` : ""}</option>)}
                  </Select>
                )}
                <p className="mt-1.5 text-xs text-faint">
                  {hasSystemAudio
                    ? state.platform === "macos"
                      ? t("Teams, Zoom of een video opnemen? Kies ‘Microfoon + systeemgeluid’ of ‘Systeemgeluid’. Je Mac vraagt de eerste keer om toestemming.")
                      : t("Teams, Zoom of een video opnemen? Kies ‘Microfoon + systeemgeluid’ of ‘Systeemgeluid’.")
                    : state.platform === "macos"
                      ? t("Systeemgeluid opnemen kan vanaf macOS 14.6. Op een oudere Mac: installeer het gratis BlackHole en kies het hier als microfoon.")
                      : null}
                </p>
              </div>
              <div>
                <Label>{t("Gesproken taal")}</Label>
                <Select value={prefs.language} onChange={(e) => setPrefs({ ...prefs, language: e.target.value })}>
                  {LANGS.map((x) => <option key={x.code} value={x.code}>{t(x.label)}</option>)}
                </Select>
              </div>
              <SubjectFields subject={subject} setSubject={setSubject} prefs={prefs} setPrefs={setPrefs} subjects={subjectsOf(items)} />
              <RolePicker prefs={prefs} value={role} onChange={setRole} />
            </div>
            <label className="flex cursor-pointer items-center justify-between gap-3 border-t border-line px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Na het stoppen meteen {output} maken", { output: r.output.toLowerCase() })}</div>
                <div className="text-xs text-muted">{canNotes ? t("Gemaakt door het lokale taalmodel.") : t("Ollama of het taalmodel is nog niet klaar; je krijgt dan alleen het transcript.")}</div>
              </div>
              <input type="checkbox" className="size-4 accent-white" checked={prefs.liveAutoNotes} onChange={(e) => setPrefs({ ...prefs, liveAutoNotes: e.target.checked })} />
            </label>
          </Card>

          <Card>
            <CardHeader title={t("Zo werkt het")} />
            <ol className="space-y-3 p-4 text-xs text-muted">
              <li><span className="me-1.5 font-mono text-white">1.</span>{t("Leg je laptop dicht bij de spreker of gebruik een externe microfoon.")}</li>
              <li><span className="me-1.5 font-mono text-white">2.</span>{t("Elke paar seconden verschijnen er nieuwe zinnen. Observer knipt op natuurlijke pauzes.")}</li>
              <li><span className="me-1.5 font-mono text-white">3.</span>{t("Zegt de spreker iets belangrijks? Klik op ‘Belangrijk’ of druk op B. Het komt apart in je {output}.", { output: r.output.toLowerCase() })}</li>
              <li><span className="me-1.5 font-mono text-white">4.</span>{t("Even afgeleid? ‘Wat heb ik gemist?’ vat de laatste 5 minuten samen.")}</li>
              <li><span className="me-1.5 font-mono text-white">5.</span>{t("Pauzeer tijdens een break. Bij stoppen wordt alles bewaard in je bibliotheek.")}</li>
              <li className="pt-1 text-faint">{t("Vraag altijd toestemming voor je iemand opneemt.")}</li>
            </ol>
          </Card>
        </div>
      )}

      {active && quiet >= 2 && segments.length === 0 && (
        <Alert tone="warning" icon={MicOff} className="mb-4">
          {t("Je microfoon vangt bijna niets op. Kijk of de balkjes bewegen als je praat. Zet anders het volume hoger in Windows: Instellingen → Systeem → Geluid → Invoer → Invoervolume. Op een Mac: Systeeminstellingen → Geluid → Invoer.")}
        </Alert>
      )}
      {active && (
        <div className="space-y-4">
          <Card>
            <div className="flex flex-wrap items-center gap-4 px-4 py-3">
              <div className="flex items-center gap-2.5">
                <span className="relative flex size-2.5">
                  {recording && !paused && <span className="absolute inline-flex size-full animate-ping rounded-full bg-red-500 opacity-60" />}
                  <span className={cn("relative inline-flex size-2.5 rounded-full", recording && !paused ? "bg-red-500" : "bg-zinc-500")} />
                </span>
                <span className="text-[13px] font-medium">
                  {phase === "starting" ? t("Model laden…") : phase === "stopping" ? t("Laatste seconden verwerken…") : phase === "notes" ? `${r.makeOutput}…` : paused ? t("Gepauzeerd") : t("Aan het luisteren")}
                </span>
              </div>
              <span className="font-mono text-lg tabular-nums tracking-tight">{fmtClock(elapsed)}</span>
              <LevelMeter level={level} active={recording && !paused} />
              <div className="ms-auto flex items-center gap-2">
                {markFlash !== null && <Badge tone="warning"><Star className="size-3 fill-current" /> {t("Gemarkeerd op {time}", { time: fmtClock(markFlash) })}</Badge>}
                {marks.length > 0 && markFlash === null && <Badge><Star className="size-3" /> {t("{n} gemarkeerd", { n: marks.length })}</Badge>}
                {recording && <span className="hidden items-center gap-1 text-[11px] text-faint xl:flex"><Kbd>B</Kbd> {t("belangrijk")}</span>}
                {busy && <Badge><LoaderCircle className="size-3 animate-spin" /> {t("Verwerken")}</Badge>}
                <Badge>{deviceName}</Badge>
              </div>
            </div>
            {phase === "notes" && (
              <div className="space-y-2 border-t border-line px-4 py-3">
                <div className="flex items-center justify-between text-xs">
                  <span className="flex items-center gap-2"><Sparkles className="size-3.5 text-muted" /> {stage ? STAGE_LABEL[stage.stage] ?? stage.stage : t("Starten…")}</span>
                  {stage && stage.total > 1 && <span className="font-mono text-muted">{Math.min(stage.done + 1, stage.total)}/{stage.total}</span>}
                </div>
                <Progress value={stage && stage.total > 0 ? (stage.done / stage.total) * 100 : 0} />
              </div>
            )}
          </Card>

          {catchUp && (
            <Card>
              <CardHeader
                icon={History}
                title={t("Wat heb ik gemist?")}
                description={t("Laatste 5 minuten tot {time}, gemaakt door het lokale taalmodel.", { time: fmtClock(catchUp.at) })}
                action={<Button variant="ghost" size="icon" className="size-8" title={t("Sluiten")} onClick={() => setCatchUp(null)}><X /></Button>}
              />
              <div className="px-4 py-3 text-[13px]">
                {catchUp.loading ? (
                  <div className="flex items-center gap-2 text-muted"><LoaderCircle className="size-3.5 animate-spin" /> {t("Even samenvatten…")}</div>
                ) : catchUp.error ? (
                  <Alert tone="warning" icon={TriangleAlert}>{catchUp.error}</Alert>
                ) : (
                  <ul className="space-y-1.5">
                    {(catchUp.text ?? "").split("\n").map((l) => l.replace(/^\s*[-*•]\s*/, "").replace(/\*\*/g, "").trim()).filter(Boolean).map((l, i) => (
                      <li key={i} className="flex gap-2"><span className="text-faint">•</span><span className="text-zinc-200">{l}</span></li>
                    ))}
                  </ul>
                )}
              </div>
            </Card>
          )}

          {recording && (
            <Card>
              <CardHeader icon={NotebookPen} title={t("Mijn notities")} description={t("Typ wat je zelf wil onthouden en druk op Enter. Het taalmodel gebruikt je notities als leidraad.")} />
              <div className="space-y-2 p-4">
                <form className="flex gap-2" onSubmit={(e) => { e.preventDefault(); addNote(); }}>
                  <Input value={draft} placeholder={t("bv. dit komt op het examen, hoofdstuk 4 lezen…")} onChange={(e) => setDraft(e.target.value)} />
                  <Button type="submit" disabled={!draft.trim()}>{t("Toevoegen")}</Button>
                </form>
                {ownNotes.length > 0 && (
                  <ul className="divide-y divide-line rounded-md border border-line">
                    {ownNotes.map((n, i) => (
                      <li key={i} className="flex items-start gap-3 px-3 py-1.5 text-[13px]">
                        <span className="w-12 shrink-0 pt-px font-mono text-[11px] text-faint">{n.at_ms !== null ? fmtClock(n.at_ms) : "–"}</span>
                        <span className="flex-1 text-zinc-200">{n.text}</span>
                        <button className="text-faint hover:text-white" title={t("Verwijderen")} onClick={() => removeNote(i)}><X className="size-3.5" /></button>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            </Card>
          )}

          <Card>
            <CardHeader title={title || t("Transcript")} description={t("{n} zinnen", { n: segments.length })} />
            <div
              ref={scroller}
              onScroll={(e) => {
                const el = e.currentTarget;
                stick.current = el.scrollHeight - el.scrollTop - el.clientHeight < 40;
              }}
              className="max-h-[52vh] min-h-48 overflow-y-auto"
            >
              {segments.length === 0 ? (
                <EmptyState
                  icon={Mic}
                  title={phase === "starting" ? t("Even geduld…") : t("Begin maar te praten")}
                  description={t("De eerste zinnen verschijnen na zo'n 6 tot 10 seconden, bij de eerste korte pauze.")}
                />
              ) : (
                <div className="divide-y divide-line">
                  {segments.map((s, i) => {
                    const marked = isMarked(s, marks);
                    return (
                      <div key={i} className={cn("flex gap-4 px-4 py-2", marked && "border-s-2 border-amber-400 bg-amber-400/5 ps-[14px]")}>
                        <span className="w-12 shrink-0 pt-px font-mono text-[11px] text-faint">{fmtClock(s.start_ms)}</span>
                        <p className="text-[13px] text-zinc-200">{s.text}</p>
                      </div>
                    );
                  })}
                  {recording && !paused && (
                    <div className="flex items-center gap-2 px-4 py-2 text-xs text-faint">
                      <span className="inline-flex gap-0.5">
                        <span className="size-1 animate-bounce rounded-full bg-faint [animation-delay:-0.2s]" />
                        <span className="size-1 animate-bounce rounded-full bg-faint [animation-delay:-0.1s]" />
                        <span className="size-1 animate-bounce rounded-full bg-faint" />
                      </span>
                      {t("luistert")}
                    </div>
                  )}
                </div>
              )}
            </div>
          </Card>
        </div>
      )}
    </div>
  );
}
