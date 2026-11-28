import { useEffect, useRef, useState } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { ArrowLeft, BookOpenText, ChevronDown, ExternalLink, FileText, Paperclip, Trash2, Volume2, CircleCheck, FileDown, GraduationCap, Info, LoaderCircle, NotebookPen, Plus, Save, Share2, Sparkles, Star, TriangleAlert, X } from "lucide-react";
import Practice, { deckFrom } from "../components/Practice";
import { ShareDialog } from "../components/Share";
import ReadingView from "../components/ReadingView";
import RolePicker from "../components/RolePicker";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { api, DOC_EXT, errText, fmtDateTime, onStage, promptLang, templateFor } from "../api";
import { useI18n } from "../i18n";
import { roleOf, type Role } from "../roles";
import type { ActionItem, ExportFormat, Item, Notes, NotesFormat, Prefs, Quote, RoleId, StageEvent, TranscriptFormat } from "../types";
import { Alert, Button, Card, CardHeader, EmptyState, Input, Label, Segmented, Textarea } from "../components/ui";
import { cn } from "../lib/cn";

interface Props { id: string; prefs: Prefs; setPrefs: (p: Prefs) => void; onBack: () => void; onChanged: () => void; subjects: string[]; jumpTo?: number | null }

type FieldId = Role["fields"][number];

const empty: Notes = { title: "", summary: "", key_terms: [], sections: [], questions: [], unclear: [], decisions: [], action_items: [], quotes: [], highlights: [] };
const mmss = (ms: number) => `${String(Math.floor(ms / 60000)).padStart(2, "0")}:${String(Math.floor((ms % 60000) / 1000)).padStart(2, "0")}`;
const safeName = (s: string, fallback: string) => (s.replace(/[\\/:*?"<>|]/g, "").trim() || fallback).slice(0, 80);
const patch = <T,>(arr: T[], i: number, p: Partial<T>): T[] => arr.map((x, j) => (j === i ? { ...x, ...p } : x));
const without = <T,>(arr: T[], i: number): T[] => arr.filter((_, j) => j !== i);
const isMarked = (start: number, end: number, marks: number[]) => marks.some((m) => end > m - 30_000 && start < m + 5_000);

const FORMAT_INFO: Record<NotesFormat | TranscriptFormat, { ext: string; filter: string }> = {
  pdf: { ext: "pdf", filter: "PDF" },
  docx: { ext: "docx", filter: "Word" },
  md: { ext: "md", filter: "Markdown" },
  anki: { ext: "txt", filter: "Anki" },
  srt: { ext: "srt", filter: "SubRip" },
  txt: { ext: "txt", filter: "Text" },
};

export default function Review({ id, prefs, setPrefs, onBack, onChanged, subjects, jumpTo }: Props) {
  const { t, r, locale, lang } = useI18n();
  const [item, setItem] = useState<Item | null>(null);
  const [notes, setNotesState] = useState<Notes>(empty);
  const [dirty, setDirty] = useState(false);
  const [tab, setTab] = useState<"notes" | "read" | "practice" | "transcript">("notes");
  const [menu, setMenu] = useState(false);
  const [subject, setSubject] = useState("");
  const [sharing, setSharing] = useState(false);
  const [genRole, setGenRole] = useState<RoleId>(prefs.role);
  const [audioUrl, setAudioUrl] = useState<string | null>(null);
  const [audioState, setAudioState] = useState<"idle" | "loading" | "error">("idle");
  const [playMs, setPlayMs] = useState<number | null>(null);
  const audioRef = useRef<HTMLAudioElement>(null);

  // Audio pas laden als je het transcript opent (kan groot zijn).
  useEffect(() => {
    if (tab !== "transcript" || !item?.has_audio || audioUrl || audioState !== "idle") return;
    setAudioState("loading");
    api.audio(id)
      .then((buf) => { setAudioUrl(URL.createObjectURL(new Blob([buf], { type: "audio/wav" }))); setAudioState("idle"); })
      .catch(() => setAudioState("error"));
  }, [tab, item?.has_audio]);
  useEffect(() => () => { if (audioUrl) URL.revokeObjectURL(audioUrl); }, [audioUrl]);
  const menuRef = useRef<HTMLDivElement>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [notionUrl, setNotionUrl] = useState<string | null>(null);
  const [linked, setLinked] = useState({ notion: false, todoist: false });
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [stage, setStage] = useState<StageEvent | null>(null);

  useEffect(() => { api.integrationsStatus().then(setLinked).catch(() => {}); }, []);
  const setNotes = (n: Notes) => { setNotesState(n); setDirty(true); setMsg(null); };

  useEffect(() => {
    api.item(id).then((it) => {
      setItem(it);
      setSubject(it.subject ?? "");
      setNotesState(it.notes ? { ...empty, ...it.notes, own_notes: it.notes.own_notes ?? it.own_notes ?? [] } : empty);
      if (!it.notes || (jumpTo !== null && jumpTo !== undefined)) setTab("transcript");
    }).catch((e) => setError(errText(e)));
    const un = onStage(setStage);
    return () => { un.then((f) => f()); };
  }, [id]);

  useEffect(() => {
    if (!menu) return;
    const close = (e: MouseEvent) => { if (!menuRef.current?.contains(e.target as Node)) setMenu(false); };
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") setMenu(false); };
    window.addEventListener("mousedown", close);
    window.addEventListener("keydown", esc);
    return () => { window.removeEventListener("mousedown", close); window.removeEventListener("keydown", esc); };
  }, [menu]);

  if (!item) return <div className="py-20 text-center text-muted">{error ? <Alert tone="danger">{error}</Alert> : t("Laden…")}</div>;
  const hasNotes = item.notes !== null;

  // Rol van deze notities (bij oude lessen: de huidige rol).
  const noteRole = roleOf(notes.profile || prefs.role);
  const w = noteRole.words[lang];
  const decisions = notes.decisions ?? [];
  const actions = notes.action_items ?? [];
  const quotes = notes.quotes ?? [];
  const highlights = notes.highlights ?? [];
  const ownNotes = notes.own_notes ?? [];
  const documents = item.documents ?? [];
  async function addDocument() {
    const r = await openDialog({ multiple: true, filters: [{ name: t("Dia's en documenten"), extensions: DOC_EXT }] });
    const list = Array.isArray(r) ? r : typeof r === "string" ? [r] : [];
    setError(null);
    for (const p of list) {
      try { const it = await api.attachDocument(id, p); setItem((x) => (x ? { ...x, documents: it.documents } : x)); } catch (e) { setError(errText(e)); }
    }
  }
  async function removeDocument(i: number) {
    try { const it = await api.removeDocument(id, i); setItem({ ...item!, documents: it.documents }); } catch (e) { setError(errText(e)); }
  }
  const spk = item.speakers ?? [];
  const hasSpeakers = spk.length === item.transcript.length && new Set(spk).size > 1;
  const speakerCount = hasSpeakers ? Math.max(...spk) + 1 : 0;
  const speakerName = (n: number) => (item.speaker_names?.[n]?.trim() || t("Spreker {n}", { n: n + 1 }));
  const SPK_COLORS = ["text-sky-300", "text-amber-300", "text-emerald-300", "text-fuchsia-300", "text-rose-300", "text-lime-300"];
  async function renameSpeaker(n: number, name: string) {
    const names = Array.from({ length: speakerCount }, (_, i) => (i === n ? name : item!.speaker_names?.[i] ?? ""));
    setItem({ ...item!, speaker_names: names });
    try { await api.setSpeakerNames(id, names); } catch (e) { setError(errText(e)); }
  }
  const seek = (ms: number) => {
    const a = audioRef.current;
    if (!a) return;
    a.currentTime = ms / 1000;
    a.play().catch(() => {});
  };
  async function removeAudio() {
    try {
      await api.deleteAudio(id);
      if (audioUrl) URL.revokeObjectURL(audioUrl);
      setAudioUrl(null);
      setItem({ ...item!, has_audio: false });
    } catch (e) { setError(errText(e)); }
  }
  const saveSubject = async () => {
    const v = subject.trim();
    if (v === (item.subject ?? "")) return;
    try {
      await api.setSubject(id, v);
      setItem({ ...item, subject: v });
      onChanged();
    } catch (e) {
      setError(errText(e));
    }
  };
  const marks = item.marks ?? [];
  const cardCount = deckFrom(notes).length;
  const shown = (f: FieldId) =>
    noteRole.fields.includes(f) ||
    (f === "key_terms" && notes.key_terms.length > 0) ||
    (f === "questions" && notes.questions.length > 0) ||
    (f === "decisions" && decisions.length > 0) ||
    (f === "action_items" && actions.length > 0) ||
    (f === "quotes" && quotes.length > 0) ||
    (f === "unclear" && notes.unclear.length > 0);

  const heading: Record<FieldId, string> = {
    key_terms: t("Kernbegrippen"),
    sections:
      noteRole.id === "employee" ? t("Besproken punten")
      : noteRole.id === "researcher" ? t("Thema's")
      : noteRole.id === "creator" ? t("Shownotes")
      : t("Uitleg per onderwerp"),
    questions: noteRole.id === "teacher" ? t("Toetsvragen") : t("Oefenvragen"),
    decisions: t("Beslissingen"),
    action_items: t("Actiepunten"),
    quotes: noteRole.id === "creator" ? t("Highlights") : t("Belangrijkste citaten"),
    unclear: noteRole.id === "employee" ? t("Open vragen") : t("Controleer dit nog"),
  };

  const RemoveBtn = ({ onClick }: { onClick: () => void }) => (
    <Button variant="ghost" size="icon" className="size-8" title={t("Verwijderen")} onClick={onClick}><X /></Button>
  );

  async function persist() {
    await api.saveNotes(id, notes);
    setItem({ ...item!, notes, title: notes.title || item!.title });
    setDirty(false);
    onChanged();
  }

  async function onSave() {
    setError(null);
    try { await persist(); setMsg(t("Wijzigingen opgeslagen.")); } catch (e) { setError(errText(e)); }
  }

  async function onExport(fmt: NotesFormat | TranscriptFormat = prefs.exportFormat) {
    setMenu(false);
    setError(null);
    setMsg(null);
    const info = FORMAT_INFO[fmt];
    const base = safeName(notes.title || item!.title, w.output);
    const suffix = fmt === "anki" ? ` (Anki)` : "";
    try {
      const path = await save({ defaultPath: `${base}${suffix}.${info.ext}`, filters: [{ name: info.filter, extensions: [info.ext] }] });
      if (!path) return;
      setBusy(true);
      if (fmt === "srt" || fmt === "txt") {
        await api.exportTranscript(id, path, fmt);
      } else {
        if (dirty) await persist();
        await api.exportNotes(notes, path, fmt, prefs.credit || null, lang, templateFor(prefs, item!.subject));
      }
      setMsg(fmt === "anki" ? t("Opgeslagen als {path}. In Anki: Bestand → Importeren.", { path }) : t("Opgeslagen als {path}", { path }));
    } catch (e) {
      setError(errText(e));
    } finally {
      setBusy(false);
    }
  }

  /** Naar Notion of Todoist. Alleen zichtbaar als die gekoppeld zijn in Instellingen. */
  async function onSend(kind: "notion" | "todoist") {
    setMenu(false);
    setError(null);
    setMsg(null);
    setNotionUrl(null);
    setBusy(true);
    try {
      if (dirty) await persist();
      if (kind === "notion") {
        const url = await api.exportNotion(notes, lang);
        setNotionUrl(url || null);
        setMsg(t("Toegevoegd aan Notion."));
      } else {
        const n = await api.exportTodoist(notes, lang);
        setMsg(t("{n} taken toegevoegd aan Todoist.", { n }));
      }
    } catch (e) {
      setError(errText(e));
    } finally {
      setBusy(false);
    }
  }

  const fmtLabel: Record<ExportFormat, string> = { pdf: "PDF", docx: "Word", md: "Markdown" };
  const MenuItem = ({ label, hint, onClick, disabled }: { label: string; hint: string; onClick: () => void; disabled?: boolean }) => (
    <button type="button" disabled={disabled} onClick={onClick} className="flex w-full items-center justify-between gap-6 rounded px-2.5 py-1.5 text-start text-[13px] hover:bg-hover disabled:opacity-40 disabled:hover:bg-transparent">
      <span>{label}</span><span className="font-mono text-[11px] text-faint">{hint}</span>
    </button>
  );

  async function onGenerate() {
    setBusy(true);
    setError(null);
    setStage(null);
    try {
      const n = await api.generateNotes(id, prefs.llmId, null, promptLang(prefs.language, lang), genRole, templateFor(prefs, item!.subject));
      const full = { ...empty, ...n };
      setNotesState(full);
      setDirty(false);
      setItem({ ...item!, notes: full, title: n.title || item!.title });
      setTab("notes");
      onChanged();
    } catch (e) {
      setError(errText(e));
    } finally {
      setBusy(false);
    }
  }

  const stageName: Record<string, string> = {
    samenvatten: t("Samenvatten"),
    samenvoegen: t("Samenvoegen"),
    structureren: t("Opstellen"),
  };
  const genLabel = busy && stage
    ? `${stageName[stage.stage] ?? stage.stage} ${stage.total > 1 ? `${Math.min(stage.done + 1, stage.total)}/${stage.total}` : ""}`
    : r.makeOutput;

  return (
    <div>
      <Button variant="ghost" size="sm" className="-ms-2 mb-3" onClick={onBack}><ArrowLeft /> {t("Bibliotheek")}</Button>
      <div className="mb-5 flex flex-wrap items-end justify-between gap-3">
        <div className="min-w-0">
          <h1 className="truncate text-lg font-semibold tracking-tight">{notes.title || item.title}</h1>
          <p className="text-[13px] text-muted">{item.source_name} · {fmtDateTime(item.created_ms, locale)} · {t("{n} segmenten", { n: item.transcript.length })}</p>
          <div className="mt-2 flex items-center gap-2">
            <span className="text-xs text-faint">{w.subject}</span>
            <Input
              className="h-7 w-56 text-xs"
              value={subject}
              list="observer-subjects-review"
              placeholder={t("geen {group}", { group: r.group })}
              onChange={(e) => setSubject(e.target.value)}
              onBlur={saveSubject}
              onKeyDown={(e) => { if (e.key === "Enter") (e.target as HTMLInputElement).blur(); }}
            />
            <datalist id="observer-subjects-review">{subjects.map((x) => <option key={x} value={x} />)}</datalist>
          </div>
        </div>
        <div className="flex items-center gap-2">
          <Button disabled={busy} onClick={async () => { if (dirty) await persist(); setSharing(true); }} title={t("Delen op hetzelfde netwerk")}><Share2 /> {t("Delen")}</Button>
          <Button disabled={busy || !hasNotes || !dirty} onClick={onSave}><Save /> {t("Opslaan")}</Button>
          <div ref={menuRef} className="relative flex">
            <Button variant="primary" className="rounded-e-none" disabled={busy || !hasNotes} onClick={() => onExport()}>
              <FileDown /> {t("Exporteren")} <span className="text-black/60">{fmtLabel[prefs.exportFormat]}</span>
            </Button>
            <Button variant="primary" className="rounded-s-none border-s border-black/20 px-1.5" disabled={busy} title={t("Andere formaten")} onClick={() => setMenu((m) => !m)}><ChevronDown /></Button>
            {menu && (
              <div className="absolute end-0 top-full z-30 mt-1 w-64 rounded-lg border border-line bg-panel p-1 shadow-xl">
                <div className="px-2.5 pb-1 pt-1.5 text-[11px] font-medium text-faint">{w.output}</div>
                {(["pdf", "docx", "md"] as ExportFormat[]).map((f) => (
                  <MenuItem key={f} label={fmtLabel[f]} hint={`.${FORMAT_INFO[f].ext}`} disabled={!hasNotes} onClick={() => { setPrefs({ ...prefs, exportFormat: f }); onExport(f); }} />
                ))}
                <MenuItem label={t("Anki-kaartjes")} hint={t("{n} kaartjes", { n: cardCount })} disabled={!hasNotes || cardCount === 0} onClick={() => onExport("anki")} />
                {(linked.notion || linked.todoist) && (
                  <>
                    <div className="my-1 border-t border-line" />
                    <div className="px-2.5 pb-1 pt-1 text-[11px] font-medium text-faint">{t("Koppelingen")}</div>
                    {linked.notion && <MenuItem label={t("Naar Notion")} hint={t("subpagina")} disabled={!hasNotes} onClick={() => onSend("notion")} />}
                    {linked.todoist && <MenuItem label={t("Naar Todoist")} hint={t("{n} taken", { n: Math.max(1, Math.min(50, (notes.action_items ?? []).filter((a) => a.task.trim()).length)) })} disabled={!hasNotes} onClick={() => onSend("todoist")} />}
                  </>
                )}
                <div className="my-1 border-t border-line" />
                <div className="px-2.5 pb-1 pt-1 text-[11px] font-medium text-faint">{t("Transcript")}</div>
                <MenuItem label={t("Ondertitels")} hint=".srt" onClick={() => onExport("srt")} />
                <MenuItem label={t("Tekst met tijden")} hint=".txt" onClick={() => onExport("txt")} />
              </div>
            )}
          </div>
        </div>
      </div>

      {sharing && (
        <ShareDialog id={id} title={notes.title || item.title} hasOwnNotes={(notes.own_notes ?? []).some((n) => n.text.trim())} defaultFrom={prefs.credit} onClose={() => setSharing(false)} />
      )}
      <div className="mb-4 space-y-2">
        {msg && (
          <Alert tone="success" icon={CircleCheck}>
            {msg}
            {notionUrl && <button type="button" className="ms-2 inline-flex items-center gap-1 underline underline-offset-2" onClick={() => api.openLink(notionUrl).catch(() => {})}>{t("Openen in Notion")} <ExternalLink className="size-3" /></button>}
          </Alert>
        )}
        {error && <Alert tone="danger" icon={TriangleAlert}>{error}</Alert>}
        <Alert icon={Info}>{t("Gemaakt door een taalmodel uit een automatisch transcript. Lees het na en pas aan waar nodig.")}</Alert>
      </div>

      <div className="mb-4 flex items-center justify-between">
        <Segmented
          value={tab}
          onChange={setTab}
          options={[
            { value: "notes", label: w.output },
            ...(hasNotes ? [{ value: "read" as const, label: <span className="inline-flex items-center gap-1.5"><BookOpenText className="size-3.5" /> {t("Lezen")}</span> }] : []),
            ...(hasNotes ? [{ value: "practice" as const, label: <span className="inline-flex items-center gap-1.5"><GraduationCap className="size-3.5" /> {t("Oefenen")}</span>, count: cardCount }] : []),
            { value: "transcript", label: t("Transcript"), count: item.transcript.length },
          ]}
        />
        {hasNotes && tab === "notes" && (
          <div className="flex items-center gap-2">
          <div className="w-52"><RolePicker prefs={prefs} value={genRole} onChange={setGenRole} disabled={busy} /></div>
          <Button variant="ghost" size="sm" disabled={busy} onClick={onGenerate} title={t("Overschrijft je aanpassingen")}>
            {busy ? <LoaderCircle className="animate-spin" /> : <Sparkles />} {busy ? genLabel : t("Opnieuw genereren")}
          </Button>
          </div>
        )}
      </div>

      {tab === "practice" && hasNotes && <Practice notes={notes} />}
      {tab === "read" && hasNotes && (
        <ReadingView
          notes={notes}
          prefs={prefs}
          setPrefs={setPrefs}
          langCode={prefs.language === "auto" ? lang : prefs.language}
          headings={{
            summary: t("Samenvatting"),
            terms: heading.key_terms,
            questions: heading.questions,
            answer: t("Antwoord"),
            own: t("Eigen notities"),
            decisions: heading.decisions,
            actions: heading.action_items,
            unclear: heading.unclear,
          }}
        />
      )}

      {tab === "transcript" && item.has_audio && (
        <Card className="mb-3 flex items-center gap-3 px-3 py-2">
          <Volume2 className="size-4 shrink-0 text-muted" />
          {audioUrl ? (
            <audio ref={audioRef} src={audioUrl} controls className="h-8 flex-1" onTimeUpdate={(e) => setPlayMs(e.currentTarget.currentTime * 1000)} />
          ) : (
            <span className="flex-1 text-xs text-muted">{audioState === "error" ? t("De audio kon niet geladen worden.") : t("Audio laden…")}</span>
          )}
          <Button size="sm" variant="ghost" title={t("Audio verwijderen (transcript blijft)")} onClick={removeAudio}><Trash2 /></Button>
        </Card>
      )}
      {tab === "transcript" && hasSpeakers && (
        <Card className="mb-3 px-4 py-3">
          <div className="mb-2 flex items-center gap-2 text-xs text-muted">{t("Sprekers (herkend door Observer, experimenteel). Geef ze een naam:")}</div>
          <div className="flex flex-wrap gap-2">
            {Array.from({ length: speakerCount }, (_, n) => (
              <div key={n} className="flex items-center gap-1.5">
                <span className={cn("text-xs font-medium", SPK_COLORS[n % SPK_COLORS.length])}>●</span>
                <Input
                  className="h-7 w-36 text-xs"
                  defaultValue={item.speaker_names?.[n] ?? ""}
                  placeholder={t("Spreker {n}", { n: n + 1 })}
                  onBlur={(e) => { if (e.target.value !== (item.speaker_names?.[n] ?? "")) renameSpeaker(n, e.target.value); }}
                />
              </div>
            ))}
          </div>
        </Card>
      )}
      {tab === "transcript" && (
        <Card>
          {marks.length > 0 && (
            <div className="flex items-center gap-2 border-b border-line px-4 py-2 text-xs text-muted">
              <Star className="size-3.5 fill-amber-400 text-amber-400" /> {t("{n} momenten gemarkeerd tijdens de opname", { n: marks.length })}
            </div>
          )}
          <div className="max-h-[60vh] divide-y divide-line overflow-y-auto">
            {item.transcript.map((s, i) => (
              <div
                key={i}
                ref={jumpTo !== null && jumpTo !== undefined && s.start_ms === jumpTo ? (el) => { el?.scrollIntoView({ block: "center" }); } : undefined}
                onClick={audioUrl ? () => seek(s.start_ms) : undefined}
                className={cn(
                  "flex gap-4 px-4 py-2",
                  audioUrl && "cursor-pointer hover:bg-hover",
                  isMarked(s.start_ms, s.end_ms, marks) && "border-s-2 border-amber-400 bg-amber-400/5 ps-[14px]",
                  (jumpTo === s.start_ms || (playMs !== null && playMs >= s.start_ms && playMs < s.end_ms)) && "bg-white/10",
                )}
              >
                <span className="w-12 shrink-0 pt-px font-mono text-[11px] text-faint">{mmss(s.start_ms)}</span>
                {hasSpeakers && <span className={cn("w-20 shrink-0 truncate pt-px text-[11px] font-medium", SPK_COLORS[spk[i] % SPK_COLORS.length])}>{speakerName(spk[i])}</span>}
                <p className="text-[13px] text-zinc-200">{s.text}</p>
              </div>
            ))}
          </div>
        </Card>
      )}

      {tab === "notes" && !hasNotes && (
        <Card>
          <EmptyState
            icon={Sparkles}
            title={t("Nog geen {output}", { output: r.output.toLowerCase() })}
            description={t("Het transcript is klaar. Laat het lokale taalmodel er nu {output} van maken.", { output: r.output.toLowerCase() })}
            action={<Button variant="primary" disabled={busy} onClick={onGenerate}>{busy ? <LoaderCircle className="animate-spin" /> : <Sparkles />} {genLabel}</Button>}
          />
        </Card>
      )}

      {tab === "notes" && hasNotes && (
        <div className="space-y-4">
          <Card>
            <CardHeader title={t("Algemeen")} />
            <div className="space-y-4 p-4">
              <div><Label>{t("Titel")}</Label><Input value={notes.title} onChange={(e) => setNotes({ ...notes, title: e.target.value })} /></div>
              <div><Label>{t("Samenvatting")}</Label><Textarea rows={4} value={notes.summary} onChange={(e) => setNotes({ ...notes, summary: e.target.value })} /></div>
            </div>
          </Card>

          {shown("decisions") && (
            <Card>
              <CardHeader title={heading.decisions} description={t("Eén beslissing per regel.")} />
              <div className="p-4">
                <Textarea rows={4} value={decisions.join("\n")} placeholder={t("Nog geen beslissingen")} onChange={(e) => setNotes({ ...notes, decisions: e.target.value.split("\n") })} />
              </div>
            </Card>
          )}

          {shown("action_items") && (
            <Card>
              <CardHeader
                title={heading.action_items}
                description={t("{n} actiepunten", { n: actions.length })}
                action={<Button size="sm" onClick={() => setNotes({ ...notes, action_items: [...actions, { task: "", owner: "", deadline: "" }] })}><Plus /> {t("Actiepunt")}</Button>}
              />
              <div className="divide-y divide-line">
                {actions.map((a, i) => (
                  <div key={i} className="grid grid-cols-[1fr_160px_140px_auto] items-start gap-2 px-4 py-2.5">
                    <Input value={a.task} placeholder={t("Wat")} onChange={(e) => setNotes({ ...notes, action_items: patch<ActionItem>(actions, i, { task: e.target.value }) })} />
                    <Input value={a.owner} placeholder={t("Wie")} onChange={(e) => setNotes({ ...notes, action_items: patch<ActionItem>(actions, i, { owner: e.target.value }) })} />
                    <Input value={a.deadline} placeholder={t("Deadline")} onChange={(e) => setNotes({ ...notes, action_items: patch<ActionItem>(actions, i, { deadline: e.target.value }) })} />
                    <RemoveBtn onClick={() => setNotes({ ...notes, action_items: without(actions, i) })} />
                  </div>
                ))}
              </div>
            </Card>
          )}

          {shown("key_terms") && (
            <Card>
              <CardHeader title={heading.key_terms} description={t("{n} begrippen", { n: notes.key_terms.length })} action={<Button size="sm" onClick={() => setNotes({ ...notes, key_terms: [...notes.key_terms, { term: "", explanation: "" }] })}><Plus /> {t("Begrip")}</Button>} />
              <div className="divide-y divide-line">
                {notes.key_terms.map((kt, i) => (
                  <div key={i} className="grid grid-cols-[200px_1fr_auto] items-start gap-2 px-4 py-2.5">
                    <Input value={kt.term} placeholder={t("Begrip")} onChange={(e) => setNotes({ ...notes, key_terms: patch(notes.key_terms, i, { term: e.target.value }) })} />
                    <Textarea rows={2} className="min-h-8" value={kt.explanation} placeholder={t("Uitleg")} onChange={(e) => setNotes({ ...notes, key_terms: patch(notes.key_terms, i, { explanation: e.target.value }) })} />
                    <RemoveBtn onClick={() => setNotes({ ...notes, key_terms: without(notes.key_terms, i) })} />
                  </div>
                ))}
              </div>
            </Card>
          )}

          <Card>
            <CardHeader title={heading.sections} description={t("Regels die met ‘- ’ beginnen worden opsommingen.")} action={<Button size="sm" onClick={() => setNotes({ ...notes, sections: [...notes.sections, { heading: "", content: "" }] })}><Plus /> {t("Onderwerp")}</Button>} />
            <div className="divide-y divide-line">
              {notes.sections.map((s, i) => (
                <div key={i} className="space-y-2 px-4 py-3">
                  <div className="flex gap-2">
                    <Input className="font-medium" value={s.heading} placeholder={t("Kopje")} onChange={(e) => setNotes({ ...notes, sections: patch(notes.sections, i, { heading: e.target.value }) })} />
                    <RemoveBtn onClick={() => setNotes({ ...notes, sections: without(notes.sections, i) })} />
                  </div>
                  <Textarea rows={6} value={s.content} onChange={(e) => setNotes({ ...notes, sections: patch(notes.sections, i, { content: e.target.value }) })} />
                </div>
              ))}
            </div>
          </Card>

          <Card>
            <CardHeader
              icon={Paperclip}
              title={t("Dia's en documenten")}
              description={documents.length ? t("Het taalmodel gebruikt deze tekst bij ‘Opnieuw genereren’, en je kunt erin zoeken.") : t("Voeg dia's of een PDF toe voor betere {output}.", { output: r.output.toLowerCase() })}
              action={<Button size="sm" onClick={addDocument}><Plus /> {t("Toevoegen")}</Button>}
            />
            {documents.length > 0 && (
              <div className="divide-y divide-line">
                {documents.map((d, i) => (
                  <div key={i} className="flex items-center gap-3 px-4 py-2 text-[13px]">
                    <FileText className="size-3.5 shrink-0 text-muted" />
                    <span className="truncate">{d.name}</span>
                    <span className="ms-auto shrink-0 text-xs text-faint">{t("{n} tekens", { n: d.text.length.toLocaleString(locale) })}</span>
                    <RemoveBtn onClick={() => removeDocument(i)} />
                  </div>
                ))}
              </div>
            )}
          </Card>

          <Card>
            <CardHeader
              icon={NotebookPen}
              title={t("Eigen notities")}
              description={ownNotes.length ? t("Door jou geschreven. Komen apart in de export.") : t("Voeg toe wat je zelf wil onthouden.")}
              action={<Button size="sm" onClick={() => setNotes({ ...notes, own_notes: [...ownNotes, { at_ms: null, text: "" }] })}><Plus /> {t("Notitie")}</Button>}
            />
            {ownNotes.length > 0 && (
              <div className="divide-y divide-line">
                {ownNotes.map((n, i) => (
                  <div key={i} className="grid grid-cols-[48px_1fr_auto] items-start gap-2 px-4 py-2.5">
                    <span className="pt-1.5 font-mono text-[11px] text-faint">{n.at_ms !== null ? mmss(n.at_ms) : "–"}</span>
                    <Textarea rows={2} className="min-h-8" value={n.text} onChange={(e) => setNotes({ ...notes, own_notes: patch(ownNotes, i, { text: e.target.value }) })} />
                    <RemoveBtn onClick={() => setNotes({ ...notes, own_notes: without(ownNotes, i) })} />
                  </div>
                ))}
              </div>
            )}
          </Card>

          {highlights.length > 0 && (
            <Card>
              <CardHeader icon={Star} title={t("Gemarkeerd tijdens de opname")} description={t("Letterlijk uit het transcript. Komt apart in de export.")} />
              <div className="divide-y divide-line">
                {highlights.map((h, i) => (
                  <div key={i} className="grid grid-cols-[48px_1fr_auto] items-start gap-2 px-4 py-2.5">
                    <span className="pt-1.5 font-mono text-[11px] text-amber-400">{mmss(h.at_ms)}</span>
                    <Textarea rows={3} value={h.text} onChange={(e) => setNotes({ ...notes, highlights: patch(highlights, i, { text: e.target.value }) })} />
                    <RemoveBtn onClick={() => setNotes({ ...notes, highlights: without(highlights, i) })} />
                  </div>
                ))}
              </div>
            </Card>
          )}

          {shown("quotes") && (
            <Card>
              <CardHeader title={heading.quotes} description={t("{n} citaten", { n: quotes.length })} action={<Button size="sm" onClick={() => setNotes({ ...notes, quotes: [...quotes, { quote: "", context: "" }] })}><Plus /> {t("Citaat")}</Button>} />
              <div className="divide-y divide-line">
                {quotes.map((q, i) => (
                  <div key={i} className="grid grid-cols-[1fr_200px_auto] items-start gap-2 px-4 py-2.5">
                    <Textarea rows={2} className="min-h-8" value={q.quote} placeholder={t("Citaat")} onChange={(e) => setNotes({ ...notes, quotes: patch<Quote>(quotes, i, { quote: e.target.value }) })} />
                    <Input value={q.context} placeholder={t("Wie of context")} onChange={(e) => setNotes({ ...notes, quotes: patch<Quote>(quotes, i, { context: e.target.value }) })} />
                    <RemoveBtn onClick={() => setNotes({ ...notes, quotes: without(quotes, i) })} />
                  </div>
                ))}
              </div>
            </Card>
          )}

          {shown("questions") && (
            <Card>
              <CardHeader title={heading.questions} description={t("{n} vragen · antwoorden komen achteraan in de export", { n: notes.questions.length })} action={<Button size="sm" onClick={() => setNotes({ ...notes, questions: [...notes.questions, { question: "", answer: "" }] })}><Plus /> {t("Vraag")}</Button>} />
              <div className="divide-y divide-line">
                {notes.questions.map((q, i) => (
                  <div key={i} className="grid grid-cols-[24px_1fr_1fr_auto] items-start gap-2 px-4 py-2.5">
                    <span className="pt-1.5 font-mono text-[11px] text-faint">{i + 1}.</span>
                    <Textarea rows={2} className="min-h-8" value={q.question} placeholder={t("Vraag")} onChange={(e) => setNotes({ ...notes, questions: patch(notes.questions, i, { question: e.target.value }) })} />
                    <Textarea rows={2} className="min-h-8" value={q.answer} placeholder={t("Antwoord")} onChange={(e) => setNotes({ ...notes, questions: patch(notes.questions, i, { answer: e.target.value }) })} />
                    <RemoveBtn onClick={() => setNotes({ ...notes, questions: without(notes.questions, i) })} />
                  </div>
                ))}
              </div>
            </Card>
          )}

          {shown("unclear") && (
            <Card>
              <CardHeader title={heading.unclear} description={t("Eén punt per regel. Wordt apart vermeld in de export.")} />
              <div className="p-4">
                <Textarea rows={3} value={notes.unclear.join("\n")} placeholder={t("Niets")} onChange={(e) => setNotes({ ...notes, unclear: e.target.value.split("\n") })} />
              </div>
            </Card>
          )}
        </div>
      )}
    </div>
  );
}
