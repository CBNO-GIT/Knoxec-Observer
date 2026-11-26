import { Briefcase, Clapperboard, GraduationCap, Mic, Presentation, Sparkles } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import type { AppLang, RoleId } from "./types";

interface Words {
  label: string;
  description: string;
  item: string;
  items: string;
  newItem: string;
  output: string;
  makeOutput: string;
  subject: string;
  subjectPlaceholder: string;
}

export interface Role {
  id: RoleId;
  icon: LucideIcon;
  /** Welke secties de editor toont (de rest alleen als er al inhoud is). */
  fields: ("key_terms" | "sections" | "questions" | "decisions" | "action_items" | "quotes" | "unclear")[];
  words: Record<AppLang, Words>;
}

export const ROLES: Role[] = [
  {
    id: "student",
    icon: GraduationCap,
    fields: ["key_terms", "sections", "questions", "unclear"],
    words: {
      nl: { label: "Student", description: "Lessen opnemen en er leerstof met oefenvragen van maken.", item: "les", items: "lessen", newItem: "Nieuwe les", output: "Leerstof", makeOutput: "Leerstof maken", subject: "Vak of onderwerp", subjectPlaceholder: "bv. Cybersecurity, netwerken" },
      en: { label: "Student", description: "Record lessons and turn them into study notes with practice questions.", item: "lesson", items: "lessons", newItem: "New lesson", output: "Study notes", makeOutput: "Create study notes", subject: "Subject or topic", subjectPlaceholder: "e.g. Cybersecurity, networking" },
      fr: { label: "Étudiant", description: "Enregistrer des cours et en faire des notes de cours avec des questions d'entraînement.", item: "cours", items: "cours", newItem: "Nouveau cours", output: "Notes de cours", makeOutput: "Créer les notes de cours", subject: "Matière ou sujet", subjectPlaceholder: "p. ex. cybersécurité, réseaux" },
      de: { label: "Student", description: "Vorlesungen aufnehmen und daraus Lernstoff mit Übungsfragen machen.", item: "Vorlesung", items: "Vorlesungen", newItem: "Neue Vorlesung", output: "Lernstoff", makeOutput: "Lernstoff erstellen", subject: "Fach oder Thema", subjectPlaceholder: "z. B. Cybersicherheit, Netzwerke" },
      ar: { label: "طالب", description: "سجّل دروسك وحوّلها إلى ملخصات مع أسئلة تدريبية.", item: "درس", items: "دروس", newItem: "درس جديد", output: "ملخص الدرس", makeOutput: "إنشاء ملخص الدرس", subject: "المادة أو الموضوع", subjectPlaceholder: "مثلًا: الأمن السيبراني، الشبكات" },
    },
  },
  {
    id: "teacher",
    icon: Presentation,
    fields: ["sections", "key_terms", "questions", "unclear"],
    words: {
      nl: { label: "Docent", description: "Eigen lessen verwerken tot een lesverslag en toetsvragen.", item: "les", items: "lessen", newItem: "Nieuwe les", output: "Lesverslag", makeOutput: "Lesverslag maken", subject: "Vak of onderwerp", subjectPlaceholder: "bv. Wiskunde, hoofdstuk 3" },
      en: { label: "Teacher", description: "Turn your own lessons into a lesson report and test questions.", item: "lesson", items: "lessons", newItem: "New lesson", output: "Lesson report", makeOutput: "Create lesson report", subject: "Subject or topic", subjectPlaceholder: "e.g. Maths, chapter 3" },
      fr: { label: "Enseignant", description: "Transformer vos propres cours en compte rendu et en questions d'évaluation.", item: "cours", items: "cours", newItem: "Nouveau cours", output: "Compte rendu de cours", makeOutput: "Créer le compte rendu", subject: "Matière ou sujet", subjectPlaceholder: "p. ex. mathématiques, chapitre 3" },
      de: { label: "Lehrkraft", description: "Eigenen Unterricht in einen Unterrichtsbericht und Prüfungsfragen verwandeln.", item: "Unterrichtsstunde", items: "Unterrichtsstunden", newItem: "Neue Unterrichtsstunde", output: "Unterrichtsbericht", makeOutput: "Unterrichtsbericht erstellen", subject: "Fach oder Thema", subjectPlaceholder: "z. B. Mathematik, Kapitel 3" },
      ar: { label: "معلّم", description: "حوّل دروسك إلى تقرير درس وأسئلة تقييم.", item: "درس", items: "دروس", newItem: "درس جديد", output: "تقرير الدرس", makeOutput: "إنشاء تقرير الدرس", subject: "المادة أو الموضوع", subjectPlaceholder: "مثلًا: الرياضيات، الفصل 3" },
    },
  },
  {
    id: "employee",
    icon: Briefcase,
    fields: ["decisions", "action_items", "sections", "unclear"],
    words: {
      nl: { label: "Werknemer", description: "Vergaderingen omzetten in notulen, beslissingen en actiepunten.", item: "vergadering", items: "vergaderingen", newItem: "Nieuwe vergadering", output: "Notulen", makeOutput: "Notulen maken", subject: "Onderwerp of project", subjectPlaceholder: "bv. Sprintreview, project X" },
      en: { label: "Employee", description: "Turn meetings into minutes, decisions and action items.", item: "meeting", items: "meetings", newItem: "New meeting", output: "Meeting notes", makeOutput: "Create meeting notes", subject: "Topic or project", subjectPlaceholder: "e.g. Sprint review, project X" },
      fr: { label: "Employé", description: "Transformer les réunions en compte rendu, décisions et actions à mener.", item: "réunion", items: "réunions", newItem: "Nouvelle réunion", output: "Notes de réunion", makeOutput: "Créer les notes de réunion", subject: "Sujet ou projet", subjectPlaceholder: "p. ex. revue de sprint, projet X" },
      de: { label: "Mitarbeiter", description: "Besprechungen in Protokoll, Entscheidungen und Aufgaben verwandeln.", item: "Besprechung", items: "Besprechungen", newItem: "Neue Besprechung", output: "Protokoll", makeOutput: "Protokoll erstellen", subject: "Thema oder Projekt", subjectPlaceholder: "z. B. Sprint-Review, Projekt X" },
      ar: { label: "موظف", description: "حوّل الاجتماعات إلى محضر وقرارات ومهام.", item: "اجتماع", items: "اجتماعات", newItem: "اجتماع جديد", output: "محضر الاجتماع", makeOutput: "إنشاء محضر الاجتماع", subject: "الموضوع أو المشروع", subjectPlaceholder: "مثلًا: مراجعة السبرنت، المشروع X" },
    },
  },
  {
    id: "researcher",
    icon: Mic,
    fields: ["sections", "quotes", "unclear"],
    words: {
      nl: { label: "Onderzoeker of journalist", description: "Interviews uitschrijven met thema's en belangrijke citaten.", item: "interview", items: "interviews", newItem: "Nieuw interview", output: "Interviewnotities", makeOutput: "Interviewnotities maken", subject: "Onderwerp", subjectPlaceholder: "bv. naam van de gast, thema" },
      en: { label: "Researcher or journalist", description: "Transcribe interviews with themes and key quotes.", item: "interview", items: "interviews", newItem: "New interview", output: "Interview notes", makeOutput: "Create interview notes", subject: "Topic", subjectPlaceholder: "e.g. guest name, theme" },
      fr: { label: "Chercheur ou journaliste", description: "Retranscrire des entretiens avec les thèmes et les citations clés.", item: "entretien", items: "entretiens", newItem: "Nouvel entretien", output: "Notes d'entretien", makeOutput: "Créer les notes d'entretien", subject: "Sujet", subjectPlaceholder: "p. ex. nom de l'invité, thème" },
      de: { label: "Forscher oder Journalist", description: "Interviews transkribieren, mit Themen und wichtigen Zitaten.", item: "Interview", items: "Interviews", newItem: "Neues Interview", output: "Interviewnotizen", makeOutput: "Interviewnotizen erstellen", subject: "Thema", subjectPlaceholder: "z. B. Name des Gasts, Thema" },
      ar: { label: "باحث أو صحفي", description: "فرّغ المقابلات مع المحاور والاقتباسات المهمة.", item: "مقابلة", items: "مقابلات", newItem: "مقابلة جديدة", output: "ملاحظات المقابلة", makeOutput: "إنشاء ملاحظات المقابلة", subject: "الموضوع", subjectPlaceholder: "مثلًا: اسم الضيف، المحور" },
    },
  },
  {
    id: "creator",
    icon: Clapperboard,
    fields: ["sections", "quotes"],
    words: {
      nl: { label: "Content creator", description: "Video's en podcasts omzetten in shownotes en highlights.", item: "opname", items: "opnames", newItem: "Nieuwe opname", output: "Shownotes", makeOutput: "Shownotes maken", subject: "Onderwerp", subjectPlaceholder: "bv. podcastaflevering 12" },
      en: { label: "Content creator", description: "Turn videos and podcasts into show notes and highlights.", item: "recording", items: "recordings", newItem: "New recording", output: "Show notes", makeOutput: "Create show notes", subject: "Topic", subjectPlaceholder: "e.g. podcast episode 12" },
      fr: { label: "Créateur de contenu", description: "Transformer vidéos et podcasts en notes d'épisode et moments forts.", item: "enregistrement", items: "enregistrements", newItem: "Nouvel enregistrement", output: "Notes d'épisode", makeOutput: "Créer les notes d'épisode", subject: "Sujet", subjectPlaceholder: "p. ex. épisode de podcast 12" },
      de: { label: "Content Creator", description: "Videos und Podcasts in Shownotes und Highlights verwandeln.", item: "Aufnahme", items: "Aufnahmen", newItem: "Neue Aufnahme", output: "Shownotes", makeOutput: "Shownotes erstellen", subject: "Thema", subjectPlaceholder: "z. B. Podcast-Folge 12" },
      ar: { label: "صانع محتوى", description: "حوّل الفيديوهات والبودكاست إلى ملاحظات حلقة وأبرز اللحظات.", item: "تسجيل", items: "تسجيلات", newItem: "تسجيل جديد", output: "ملاحظات الحلقة", makeOutput: "إنشاء ملاحظات الحلقة", subject: "الموضوع", subjectPlaceholder: "مثلًا: الحلقة 12 من البودكاست" },
    },
  },
  {
    id: "other",
    icon: Sparkles,
    fields: ["sections", "key_terms", "unclear"],
    words: {
      nl: { label: "Anders", description: "Elke opname samenvatten in kernpunten.", item: "opname", items: "opnames", newItem: "Nieuwe opname", output: "Samenvatting", makeOutput: "Samenvatting maken", subject: "Onderwerp", subjectPlaceholder: "bv. onderwerp" },
      en: { label: "Other", description: "Summarise any recording into key points.", item: "recording", items: "recordings", newItem: "New recording", output: "Summary", makeOutput: "Create summary", subject: "Topic", subjectPlaceholder: "e.g. topic" },
      fr: { label: "Autre", description: "Résumer n'importe quel enregistrement en points clés.", item: "enregistrement", items: "enregistrements", newItem: "Nouvel enregistrement", output: "Résumé", makeOutput: "Créer le résumé", subject: "Sujet", subjectPlaceholder: "p. ex. sujet" },
      de: { label: "Andere", description: "Jede Aufnahme in Kernpunkten zusammenfassen.", item: "Aufnahme", items: "Aufnahmen", newItem: "Neue Aufnahme", output: "Zusammenfassung", makeOutput: "Zusammenfassung erstellen", subject: "Thema", subjectPlaceholder: "z. B. Thema" },
      ar: { label: "أخرى", description: "لخّص أي تسجيل في نقاط أساسية.", item: "تسجيل", items: "تسجيلات", newItem: "تسجيل جديد", output: "ملخص", makeOutput: "إنشاء الملخص", subject: "الموضوع", subjectPlaceholder: "مثلًا: الموضوع" },
    },
  },
];

export const roleOf = (id: string | undefined): Role => ROLES.find((r) => r.id === id) ?? ROLES[0];
