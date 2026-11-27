export interface Segment { start_ms: number; end_ms: number; text: string }
export interface KeyTerm { term: string; explanation: string }
export interface Section { heading: string; content: string }
export interface Question { question: string; answer: string }
export interface ActionItem { task: string; owner: string; deadline: string }
export interface Quote { quote: string; context: string }
export interface Highlight { at_ms: number; text: string }
export interface OwnNote { at_ms: number | null; text: string }
export interface SectionSpec { heading: string; instruction: string }
export interface Notes {
  profile?: string;
  title: string;
  summary: string;
  key_terms: KeyTerm[];
  sections: Section[];
  questions: Question[];
  unclear: string[];
  decisions?: string[];
  action_items?: ActionItem[];
  quotes?: Quote[];
  highlights?: Highlight[];
  own_notes?: OwnNote[];
}
export interface Item {
  id: string;
  title: string;
  source_name: string;
  created_ms: number;
  transcript: Segment[];
  notes: Notes | null;
  marks?: number[];
  subject?: string;
  own_notes?: OwnNote[];
  documents?: DocumentText[];
  has_audio?: boolean;
  speakers?: number[];
  speaker_names?: string[];
}
export interface CalEvent { start: string; end: string; summary: string; location: string }
export interface IntegrationStatus { notion: boolean; todoist: boolean }
export interface CalendarInfo { linked: boolean; source: string; fetched_ms: number; events: CalEvent[] }
export interface DocumentText { name: string; text: string }
export interface Passage { item_id: string; title: string; kind: "notes" | "transcript" | "own" | "doc"; at_ms: number | null; text: string }
export interface Answer { text: string; sources: Passage[] }
export interface ChatTurn { question: string; answer: string }
export interface Summary {
  id: string;
  title: string;
  source_name: string;
  created_ms: number;
  has_notes: boolean;
  segments: number;
  subject: string;
}
export interface Hit {
  id: string; title: string; subject: string; created_ms: number;
  field: "title" | "notes" | "transcript" | "own" | "doc";
  snippet: string; start: number; len: number; at_ms: number | null;
}
export interface Template {
  id: string; name: string; description: string; accent: string; sans: boolean;
  header: string; footer: string; logo: string; hide_logo: boolean; sections: SectionSpec[]; builtin: boolean;
}
export interface CardState { due_ms: number; interval_days: number; ease: number; reps: number; lapses: number; last_ms: number }
export type Grade = "again" | "hard" | "good" | "easy";
export interface QueueCard {
  id: string; item_id: string; item_title: string; subject: string; kind: "term" | "question"; front: string; back: string;
  is_new: boolean; state: CardState; next: Record<Grade, number>;
}
export interface ReviewQueue {
  cards: QueueCard[]; due: number; new_available: number; new_left_today: number; total: number; learned: number; next_due_ms: number | null;
}
export interface GlossaryEntry { term: string; explanation: string; lessons: string[] }
export interface StudyGuide {
  subject: string; created_ms: number; overview: string;
  lessons: { title: string; created_ms: number; summary: string }[];
  glossary: GlossaryEntry[]; exam: Question[]; skipped: string[];
}
export interface WhisperModel {
  id: string; label: string; description: string; file: string; bytes: number; min_ram_gb: number; installed: boolean;
}
export interface LlmModel {
  id: string; label: string; ollama_tag: string; approx_gb: number; min_ram_gb: number; num_ctx: number; installed: boolean;
}
export interface SetupState {
  platform: string;
  system: { os: string; arch: string; total_ram_gb: number; free_disk_gb: number; cpu_cores: number; cpu_brand: string; apple_silicon: boolean };
  recommendation: { whisper_id: string; llm_id: string };
  whisper: WhisperModel[];
  llm: LlmModel[];
  ollama: { running: boolean; version: string | null; models: string[] };
  ollama_installer: { file: string; approx_gb: number } | null;
  library_encrypted: boolean;
  app_name: string;
}
export interface DownloadEvent { kind: "whisper" | "ollama" | "llm"; id: string; downloaded: number; total: number; status: string }
export interface StageEvent { stage: string; done: number; total: number }

export type ExportFormat = "pdf" | "md" | "docx";
/** Alles wat uit de leerstof kan: ook Anki-kaartjes. */
export type NotesFormat = ExportFormat | "anki";
export type TranscriptFormat = "srt" | "txt";

export interface Prefs {
  whisperId: string;
  llmId: string;
  language: string;
  credit: string;
  exportFormat: ExportFormat;
  liveAutoNotes: boolean;
  micId: string | null;
  /** Taal van de interface. */
  appLang: AppLang;
  role: RoleId;
  /** Welkomstflow afgerond (allereerste keer openen). */
  onboarded: boolean;
  /** Rondleiding gezien (of overgeslagen). */
  toured: boolean;
  /** Easter egg. */
  cutie: boolean;
  /** Easter egg: groen hackerthema (typ "knoxec" in de zoekbalk). */
  hacker: boolean;
  /** Ruisonderdrukking vóór Whisper. */
  denoise: boolean;
  /** Vaktermen per vak (sleutel: vak in kleine letters). */
  glossary: Record<string, string>;
  /** Actief sjabloon ("" = standaard). */
  templateId: string;
  /** Nieuwe kaartjes per dag bij Herhalen. */
  newPerDay: number;
  /** Toegankelijkheid: leesweergave en voorlezen. */
  reading: ReadingPrefs;
  /** Audio versleuteld bewaren om terug te spelen. */
  keepAudio: boolean;
  /** Andere apps (Claude Desktop …) mogen via MCP je lessen lezen. */
  mcpEnabled: boolean;
  /** Extra rollen naast de hoofdrol. */
  roles: RoleId[];
  /** Sprekerherkenning: null = uit, 0 = automatisch, n = aantal sprekers. */
  speakers: number | null;
  /** Sjabloon per vak (sleutel: vak in kleine letters). */
  subjectTemplates: Record<string, string>;
  /** Melding als een les uit het rooster begint. */
  calendarReminders: boolean;
}

export type AppLang = "nl" | "en" | "fr" | "de" | "ar";
export type RoleId = "student" | "teacher" | "employee" | "researcher" | "creator" | "other";

export type Screen = "home" | "live" | "library" | "review" | "subjects" | "repeat" | "ask" | "setup" | "settings" | "licenses";

export interface InputDevice { id: string; name: string; default: boolean }
export type LiveEvent =
  | { type: "level"; level: number; elapsed_ms: number }
  | { type: "segments"; segments: Segment[] }
  | { type: "busy"; busy: boolean }
  | { type: "quiet"; level: number }
  | { type: "error"; message: string };
export interface LiveState { running: boolean; paused: boolean }
export interface LiveStatus extends LiveState { elapsed_ms: number; title: string; device_name: string; segments: Segment[]; marks: number[]; own_notes: OwnNote[] }

export type ReadingFont = "default" | "atkinson" | "dyslexic";
export interface ReadingPrefs {
  font: ReadingFont;
  /** Lettergrootte in de leesweergave (px). */
  size: number;
  wide: boolean;
  tint: "none" | "cream" | "blue" | "green";
  /** Lettertype en spatiëring ook in de rest van de app. */
  appWide: boolean;
  voice: string;
  rate: number;
}
