import { invoke } from "@tauri-apps/api/core";
import { translate } from "./i18n";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Answer, CalendarInfo, IntegrationStatus, ChatTurn, DownloadEvent, ExportFormat, Grade, Hit, NotesFormat, OwnNote, ReviewQueue, StudyGuide, Template, TranscriptFormat, CardState, InputDevice, Item, LiveEvent, LiveState, LiveStatus, Prefs, Notes, SetupState, StageEvent, Summary } from "./types";

export const api = {
  setupState: () => invoke<SetupState>("get_setup_state"),
  downloadWhisper: (id: string) => invoke<void>("download_whisper", { id }),
  installOllama: () => invoke<void>("install_ollama"),
  startOllama: () => invoke<void>("start_ollama"),
  pullLlm: (id: string) => invoke<void>("pull_llm", { id }),
  transcribe: (path: string, whisperId: string, language: string, hint: string | null, denoise: boolean, subject: string | null, keepAudio: boolean, speakers: number | null) =>
    invoke<Item>("transcribe_file", { path, whisperId, language, hint, denoise, subject, keepAudio, speakers }),
  setSpeakerNames: (id: string, names: string[]) => invoke<void>("set_speaker_names", { id, names }),
  importWordTemplate: (path: string) => invoke<Template>("import_word_template", { path }),
  setCalendar: (source: string) => invoke<number>("set_calendar", { source, tzOffsetMin: -new Date().getTimezoneOffset() }),
  clearCalendar: () => invoke<void>("clear_calendar"),
  integrationsStatus: () => invoke<IntegrationStatus>("integrations_status"),
  setNotion: (token: string, page: string) => invoke<void>("set_notion", { token, page }),
  setTodoist: (token: string) => invoke<void>("set_todoist", { token }),
  clearIntegration: (kind: "notion" | "todoist") => invoke<void>("clear_integration", { kind }),
  exportNotion: (notes: Notes, lang: string) => invoke<string>("export_notion", { notes, lang }),
  exportTodoist: (notes: Notes, lang: string) => invoke<number>("export_todoist", { notes, lang }),
  openLink: (url: string) => invoke<void>("open_link", { url }),
  calendar: (days = 7) => invoke<CalendarInfo>("calendar_events", { days, tzOffsetMin: -new Date().getTimezoneOffset() }),
  audio: (id: string) => invoke<ArrayBuffer>("get_audio", { id }),
  deleteAudio: (id: string) => invoke<void>("delete_audio", { id }),
  attachDocument: (id: string, path: string) => invoke<Item>("attach_document", { id, path }),
  removeDocument: (id: string, index: number) => invoke<Item>("remove_document", { id, index }),
  documentKeywords: (paths: string[]) => invoke<string>("document_keywords", { paths }),
  ask: (question: string, llmId: string, language: string, history: ChatTurn[], subject: string | null) =>
    invoke<Answer>("ask_library", { question, llmId, language, history, subject }),
  mcpInfo: () => invoke<{ command: string; config: string }>("mcp_info"),
  generateNotes: (id: string, llmId: string, subject: string | null, language: string, profile: string, templateId: string | null = null) =>
    invoke<Notes>("generate_notes", { id, llmId, subject, language, profile, templateId: templateId || null }),
  setSubject: (id: string, subject: string) => invoke<void>("set_item_subject", { id, subject }),
  search: (query: string) => invoke<Hit[]>("search_library", { query }),
  templates: () => invoke<Template[]>("list_templates"),
  saveTemplate: (template: Template) => invoke<Template>("save_template", { template }),
  deleteTemplate: (id: string) => invoke<void>("delete_template", { id }),
  importTemplate: (path: string) => invoke<Template>("import_template", { path }),
  exportTemplate: (id: string, path: string) => invoke<void>("export_template", { id, path }),
  reviewQueue: (subject: string | null, newPerDay: number) =>
    invoke<ReviewQueue>("review_queue", { subject, newPerDay, tzOffsetMin: new Date().getTimezoneOffset() }),
  reviewAnswer: (cardId: string, grade: Grade) => invoke<CardState>("review_answer", { cardId, grade, tzOffsetMin: new Date().getTimezoneOffset() }),
  guide: (subject: string) => invoke<StudyGuide | null>("get_guide", { subject }),
  buildGuide: (subject: string, llmId: string, language: string, profile: string, examQuestions = 12) =>
    invoke<StudyGuide>("build_guide", { subject, llmId, language, profile, examQuestions }),
  exportGuide: (subject: string, path: string, format: ExportFormat, credit: string | null, lang: string, profile: string, templateId: string | null) =>
    invoke<void>("export_guide", { subject, path, format, credit, lang, profile, templateId: templateId || null }),
  list: () => invoke<Summary[]>("list_library"),
  item: (id: string) => invoke<Item>("get_item", { id }),
  saveNotes: (id: string, notes: Notes) => invoke<void>("save_notes", { id, notes }),
  remove: (id: string) => invoke<void>("delete_item", { id }),
  exportNotes: (notes: Notes, path: string, format: NotesFormat, credit: string | null, lang: string, templateId: string | null = null) =>
    invoke<void>("export_notes", { notes, path, format, credit, lang, templateId: templateId || null }),
  getPrefs: () => invoke<Partial<Prefs> | null>("get_prefs"),
  setPrefs: (prefs: Prefs) => invoke<void>("set_prefs", { prefs }),
  shareStart: (id: string, includeTranscript: boolean, includeOwnNotes: boolean, from: string | null) =>
    invoke<{ code: string; addresses: string[] }>("share_start", { id, includeTranscript, includeOwnNotes, from }),
  shareStop: () => invoke<void>("share_stop"),
  shareReceive: (code: string, address: string | null) => invoke<Item>("share_receive", { code, address }),
  /** Gedeelde les naar de taal van deze gebruiker zetten (doet niets als ze al in die taal is). */
  translateItem: (id: string, llmId: string, language: string, langCode: string) =>
    invoke<{ item: Item; translated: boolean; complete: boolean }>("translate_item", { id, llmId, language, langCode }),
  exportTranscript: (id: string, path: string, format: TranscriptFormat) => invoke<void>("export_transcript", { id, path, format }),
  about: () => invoke<{ name: string; author: string; copyright: string; license: string; version: string }>("about"),
  /** Examenmodus stap 1: opname bewaren, delen stoppen, Ollama en andere Observer-processen afsluiten. */
  examPrepare: () => invoke<ExamReport>("exam_prepare"),
  /** Examenmodus stap 2: Observer zelf sluiten. */
  examQuit: () => invoke<void>("exam_quit"),
};
export type ExamKind = "ollama" | "observer";
export interface ExamReport { recording: string | null; recording_lost: boolean; sharing: boolean; stopped: ExamKind[]; still_running: ExamKind[] }

export const liveApi = {
  microphones: () => invoke<InputDevice[]>("list_microphones"),
  start: (a: { deviceId: string | null; deviceName: string | null; whisperId: string; language: string; title: string; hint: string | null; denoise: boolean; subject: string | null; keepAudio: boolean; speakers: number | null }) =>
    invoke<void>("start_live", a),
  addNote: (text: string) => invoke<OwnNote>("add_live_note", { text }),
  removeNote: (index: number) => invoke<void>("remove_live_note", { index }),
  mark: () => invoke<number>("mark_live"),
  catchUp: (llmId: string, language: string, profile: string, minutes = 5) => invoke<string>("catch_up", { llmId, language, profile, minutes }),
  pause: (paused: boolean) => invoke<void>("pause_live", { paused }),
  status: () => invoke<LiveStatus>("live_status"),
  stop: () => invoke<Item>("stop_live"),
};
export type ShareEvent = { state: "sent" | "wrong_code" | "failed" | "stopped"; left: number; message: string };
export const onShare = (fn: (e: ShareEvent) => void): Promise<UnlistenFn> => listen<ShareEvent>("share", (e) => fn(e.payload));
export const onLive = (fn: (e: LiveEvent) => void): Promise<UnlistenFn> => listen<LiveEvent>("live", (e) => fn(e.payload));
export const onLiveState = (fn: (e: LiveState) => void): Promise<UnlistenFn> => listen<LiveState>("live_state", (e) => fn(e.payload));

export const fmtClock = (ms: number): string => {
  const s = Math.floor(ms / 1000);
  const h = Math.floor(s / 3600);
  const mm = String(Math.floor((s % 3600) / 60)).padStart(2, "0");
  const ss = String(s % 60).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
};

export const onDownload = (fn: (e: DownloadEvent) => void): Promise<UnlistenFn> =>
  listen<DownloadEvent>("download", (e) => fn(e.payload));
export const onStage = (fn: (e: StageEvent) => void): Promise<UnlistenFn> =>
  listen<StageEvent>("stage", (e) => fn(e.payload));

/** Foutmelding als tekst, vertaald als de melding (uit Rust) een vaste tekst is. */
export const errText = (e: unknown): string => translate(typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e));

export const fmtBytes = (n: number): string => {
  const gb = n / 1024 ** 3;
  return gb >= 1 ? `${gb.toFixed(1)} GB` : `${Math.round(n / 1024 ** 2)} MB`;
};

export const fmtDate = (ms: number, locale = "nl-BE"): string =>
  new Date(ms).toLocaleDateString(locale, { day: "numeric", month: "short", year: "numeric" });

export const fmtDateTime = (ms: number, locale = "nl-BE"): string =>
  new Date(ms).toLocaleString(locale, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });

export const isReady = (s: SetupState, whisperId: string, llmId: string): boolean =>
  s.whisper.some((w) => w.id === whisperId && w.installed) && s.ollama.running && s.llm.some((l) => l.id === llmId && l.installed);

export const LANGS: { code: string; label: string; prompt: string }[] = [
  { code: "nl", label: "Nederlands", prompt: "Nederlands" },
  { code: "en", label: "Engels", prompt: "English" },
  { code: "fr", label: "Frans", prompt: "français" },
  { code: "de", label: "Duits", prompt: "Deutsch" },
  { code: "ar", label: "Arabisch", prompt: "العربية (Modern Standard Arabic)" },
  { code: "auto", label: "Automatisch herkennen", prompt: "Nederlands" },
];
/** Taal waarin het taalmodel schrijft: die van de les, of bij "automatisch" die van de app. */
export const promptLang = (code: string, appLang: string = "nl") =>
  LANGS.find((l) => l.code === (code === "auto" ? appLang : code) && l.code !== "auto")?.prompt ?? "Nederlands";

/** Vaktermen voor Whisper: "Vak: Cybersecurity. Termen: SIEM, VLAN." (kort houden). */
export const whisperHint = (subject: string, terms: string, extra = ""): string | null => {
  const parts = [subject.trim(), terms.trim(), extra.trim()].filter(Boolean);
  if (parts.length === 0) return null;
  return parts.join(". ").slice(0, 200);
};
export const glossaryKey = (subject: string) => subject.trim().toLowerCase();

/** "over 10 min", "morgen", "over 3 dagen" voor de herhaalknoppen. */
export const fmtInterval = (ms: number, lang: string): string => {
  const W: Record<string, [string, string, string]> = {
    nl: ["dag", "dagen", "mnd"],
    en: ["day", "days", "mo"],
    fr: ["jour", "jours", "mois"],
    de: ["Tag", "Tage", "Mon."],
    ar: ["يوم", "أيام", "شهر"],
  };
  const [day, days, mo] = W[lang] ?? W.en;
  const min = Math.round(ms / 60000);
  if (min < 60) return lang === "ar" ? `${min} د` : `${min} min`;
  const d = Math.round(ms / 86400000);
  if (d <= 1) return `1 ${day}`;
  if (d < 31) return `${d} ${days}`;
  return `${Math.round(d / 30)} ${mo}`;
};
/** Unieke vakken uit de bibliotheek, op naam. */
export const subjectsOf = (items: { subject: string }[]): string[] => {
  const seen = new Map<string, string>();
  for (const i of items) {
    const s = (i.subject ?? "").trim();
    if (s && !seen.has(s.toLowerCase())) seen.set(s.toLowerCase(), s);
  }
  return [...seen.values()].sort((a, b) => a.localeCompare(b));
};

export const DOC_EXT = ["pdf", "pptx", "docx", "txt", "md"];

/** Sjabloon voor een vak: eigen keuze per vak, anders het algemene sjabloon. */
export const templateFor = (prefs: { templateId: string; subjectTemplates: Record<string, string> }, subject?: string | null): string =>
  (subject && prefs.subjectTemplates[subject.trim().toLowerCase()]) || prefs.templateId;
/** "2026-11-26T08:30:00" (lokale tijd) → Date. */
export const localDate = (s: string) => new Date(s);
