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
  /** Waarin items gebundeld worden (vak, project, onderwerp, reeks), zoals midden in een zin. */
  group: string;
  groups: string;
  /** Wat Observer per vak of project maakt: studiegids of dossier. */
  guide: string;
  makeGuide: string;
  /** Kopje in de zijbalk boven Vragen stellen en de bundels. */
  tools: string;
  /** Lessenrooster of agenda. */
  calendar: string;
  /** Voorbeeld bij een eigen notitie tijdens live opnemen. */
  notePlaceholder: string;
  /** Voorbeeldvraag bij Vragen stellen. */
  askExample: string;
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
      nl: { label: "Student", description: "Lessen opnemen en er leerstof met oefenvragen van maken.", item: "les", items: "lessen", newItem: "Nieuwe les", output: "Leerstof", makeOutput: "Leerstof maken", subject: "Vak of onderwerp", subjectPlaceholder: "bv. Cybersecurity, netwerken", group: "vak", groups: "vakken", guide: "Studiegids", makeGuide: "Studiegids maken", tools: "Studeren", calendar: "Lessenrooster", notePlaceholder: "bv. dit komt op het examen, hoofdstuk 4 lezen…", askExample: "Wat moet ik kennen voor het examen?" },
      en: { label: "Student", description: "Record lessons and turn them into study notes with practice questions.", item: "lesson", items: "lessons", newItem: "New lesson", output: "Study notes", makeOutput: "Create study notes", subject: "Subject or topic", subjectPlaceholder: "e.g. Cybersecurity, networking", group: "subject", groups: "subjects", guide: "Study guide", makeGuide: "Create study guide", tools: "Study", calendar: "Timetable", notePlaceholder: "e.g. this is on the exam, read chapter 4…", askExample: "What do I need to know for the exam?" },
      fr: { label: "Étudiant", description: "Enregistrer des cours et en faire des notes de cours avec des questions d'entraînement.", item: "cours", items: "cours", newItem: "Nouveau cours", output: "Notes de cours", makeOutput: "Créer les notes de cours", subject: "Matière ou sujet", subjectPlaceholder: "p. ex. cybersécurité, réseaux", group: "matière", groups: "matières", guide: "Guide d'étude", makeGuide: "Créer le guide d'étude", tools: "Étudier", calendar: "Horaire des cours", notePlaceholder: "p. ex. ce sera à l'examen, lire le chapitre 4…", askExample: "Que dois-je savoir pour l'examen ?" },
      de: { label: "Student", description: "Vorlesungen aufnehmen und daraus Lernstoff mit Übungsfragen machen.", item: "Vorlesung", items: "Vorlesungen", newItem: "Neue Vorlesung", output: "Lernstoff", makeOutput: "Lernstoff erstellen", subject: "Fach oder Thema", subjectPlaceholder: "z. B. Cybersicherheit, Netzwerke", group: "Fach", groups: "Fächer", guide: "Lernleitfaden", makeGuide: "Lernleitfaden erstellen", tools: "Lernen", calendar: "Stundenplan", notePlaceholder: "z. B. kommt in der Prüfung, Kapitel 4 lesen…", askExample: "Was muss ich für die Prüfung können?" },
      ar: { label: "طالب", description: "سجّل دروسك وحوّلها إلى ملخصات مع أسئلة تدريبية.", item: "درس", items: "دروس", newItem: "درس جديد", output: "ملخص الدرس", makeOutput: "إنشاء ملخص الدرس", subject: "المادة أو الموضوع", subjectPlaceholder: "مثلًا: الأمن السيبراني، الشبكات", group: "مادة", groups: "مواد", guide: "دليل الدراسة", makeGuide: "إنشاء دليل الدراسة", tools: "الدراسة", calendar: "جدول الدروس", notePlaceholder: "مثلًا: هذا سيأتي في الامتحان، اقرأ الفصل 4…", askExample: "ماذا يجب أن أعرف للامتحان؟" },
    },
  },
  {
    id: "teacher",
    icon: Presentation,
    fields: ["sections", "key_terms", "questions", "unclear"],
    words: {
      nl: { label: "Docent", description: "Eigen lessen verwerken tot een lesverslag en toetsvragen.", item: "les", items: "lessen", newItem: "Nieuwe les", output: "Lesverslag", makeOutput: "Lesverslag maken", subject: "Vak of onderwerp", subjectPlaceholder: "bv. Wiskunde, hoofdstuk 3", group: "vak", groups: "vakken", guide: "Studiegids", makeGuide: "Studiegids maken", tools: "Lesgeven", calendar: "Lessenrooster", notePlaceholder: "bv. volgende keer herhalen, oefening 3 uitleggen…", askExample: "Welke vragen stelden de leerlingen?" },
      en: { label: "Teacher", description: "Turn your own lessons into a lesson report and test questions.", item: "lesson", items: "lessons", newItem: "New lesson", output: "Lesson report", makeOutput: "Create lesson report", subject: "Subject or topic", subjectPlaceholder: "e.g. Maths, chapter 3", group: "subject", groups: "subjects", guide: "Study guide", makeGuide: "Create study guide", tools: "Teaching", calendar: "Timetable", notePlaceholder: "e.g. repeat next time, explain exercise 3…", askExample: "What questions did the students ask?" },
      fr: { label: "Enseignant", description: "Transformer vos propres cours en compte rendu et en questions d'évaluation.", item: "cours", items: "cours", newItem: "Nouveau cours", output: "Compte rendu de cours", makeOutput: "Créer le compte rendu", subject: "Matière ou sujet", subjectPlaceholder: "p. ex. mathématiques, chapitre 3", group: "matière", groups: "matières", guide: "Guide d'étude", makeGuide: "Créer le guide d'étude", tools: "Enseigner", calendar: "Horaire des cours", notePlaceholder: "p. ex. à revoir la prochaine fois, expliquer l'exercice 3…", askExample: "Quelles questions les élèves ont-ils posées ?" },
      de: { label: "Lehrkraft", description: "Eigenen Unterricht in einen Unterrichtsbericht und Prüfungsfragen verwandeln.", item: "Unterrichtsstunde", items: "Unterrichtsstunden", newItem: "Neue Unterrichtsstunde", output: "Unterrichtsbericht", makeOutput: "Unterrichtsbericht erstellen", subject: "Fach oder Thema", subjectPlaceholder: "z. B. Mathematik, Kapitel 3", group: "Fach", groups: "Fächer", guide: "Lernleitfaden", makeGuide: "Lernleitfaden erstellen", tools: "Unterrichten", calendar: "Stundenplan", notePlaceholder: "z. B. nächstes Mal wiederholen, Übung 3 erklären…", askExample: "Welche Fragen haben die Schüler gestellt?" },
      ar: { label: "معلّم", description: "حوّل دروسك إلى تقرير درس وأسئلة تقييم.", item: "درس", items: "دروس", newItem: "درس جديد", output: "تقرير الدرس", makeOutput: "إنشاء تقرير الدرس", subject: "المادة أو الموضوع", subjectPlaceholder: "مثلًا: الرياضيات، الفصل 3", group: "مادة", groups: "مواد", guide: "دليل الدراسة", makeGuide: "إنشاء دليل الدراسة", tools: "التدريس", calendar: "جدول الدروس", notePlaceholder: "مثلًا: نعيده في المرة القادمة، نشرح التمرين 3…", askExample: "ما الأسئلة التي طرحها الطلاب؟" },
    },
  },
  {
    id: "employee",
    icon: Briefcase,
    fields: ["decisions", "action_items", "sections", "unclear"],
    words: {
      nl: { label: "Werknemer", description: "Vergaderingen omzetten in notulen, beslissingen en actiepunten.", item: "vergadering", items: "vergaderingen", newItem: "Nieuwe vergadering", output: "Notulen", makeOutput: "Notulen maken", subject: "Onderwerp of project", subjectPlaceholder: "bv. Sprintreview, project X", group: "project", groups: "projecten", guide: "Dossier", makeGuide: "Dossier maken", tools: "Opvolgen", calendar: "Agenda", notePlaceholder: "bv. actie voor Sarah, deadline vrijdag…", askExample: "Welke beslissingen werden genomen?" },
      en: { label: "Employee", description: "Turn meetings into minutes, decisions and action items.", item: "meeting", items: "meetings", newItem: "New meeting", output: "Meeting notes", makeOutput: "Create meeting notes", subject: "Topic or project", subjectPlaceholder: "e.g. Sprint review, project X", group: "project", groups: "projects", guide: "Dossier", makeGuide: "Create dossier", tools: "Follow-up", calendar: "Calendar", notePlaceholder: "e.g. action for Sarah, deadline Friday…", askExample: "What decisions were made?" },
      fr: { label: "Employé", description: "Transformer les réunions en compte rendu, décisions et actions à mener.", item: "réunion", items: "réunions", newItem: "Nouvelle réunion", output: "Notes de réunion", makeOutput: "Créer les notes de réunion", subject: "Sujet ou projet", subjectPlaceholder: "p. ex. revue de sprint, projet X", group: "projet", groups: "projets", guide: "Dossier", makeGuide: "Créer le dossier", tools: "Suivi", calendar: "Agenda", notePlaceholder: "p. ex. action pour Sarah, échéance vendredi…", askExample: "Quelles décisions ont été prises ?" },
      de: { label: "Mitarbeiter", description: "Besprechungen in Protokoll, Entscheidungen und Aufgaben verwandeln.", item: "Besprechung", items: "Besprechungen", newItem: "Neue Besprechung", output: "Protokoll", makeOutput: "Protokoll erstellen", subject: "Thema oder Projekt", subjectPlaceholder: "z. B. Sprint-Review, Projekt X", group: "Projekt", groups: "Projekte", guide: "Dossier", makeGuide: "Dossier erstellen", tools: "Nachverfolgen", calendar: "Kalender", notePlaceholder: "z. B. Aufgabe für Sarah, Frist Freitag…", askExample: "Welche Entscheidungen wurden getroffen?" },
      ar: { label: "موظف", description: "حوّل الاجتماعات إلى محضر وقرارات ومهام.", item: "اجتماع", items: "اجتماعات", newItem: "اجتماع جديد", output: "محضر الاجتماع", makeOutput: "إنشاء محضر الاجتماع", subject: "الموضوع أو المشروع", subjectPlaceholder: "مثلًا: مراجعة السبرنت، المشروع X", group: "مشروع", groups: "مشاريع", guide: "ملف", makeGuide: "إنشاء الملف", tools: "المتابعة", calendar: "التقويم", notePlaceholder: "مثلًا: مهمة لسارة، الموعد النهائي الجمعة…", askExample: "ما القرارات التي اتُّخذت؟" },
    },
  },
  {
    id: "researcher",
    icon: Mic,
    fields: ["sections", "quotes", "unclear"],
    words: {
      nl: { label: "Onderzoeker of journalist", description: "Interviews uitschrijven met thema's en belangrijke citaten.", item: "interview", items: "interviews", newItem: "Nieuw interview", output: "Interviewnotities", makeOutput: "Interviewnotities maken", subject: "Onderwerp", subjectPlaceholder: "bv. naam van de gast, thema", group: "onderwerp", groups: "onderwerpen", guide: "Dossier", makeGuide: "Dossier maken", tools: "Analyseren", calendar: "Agenda", notePlaceholder: "bv. sterk citaat, later nachecken…", askExample: "Welke citaten gaan over het hoofdthema?" },
      en: { label: "Researcher or journalist", description: "Transcribe interviews with themes and key quotes.", item: "interview", items: "interviews", newItem: "New interview", output: "Interview notes", makeOutput: "Create interview notes", subject: "Topic", subjectPlaceholder: "e.g. guest name, theme", group: "topic", groups: "topics", guide: "Dossier", makeGuide: "Create dossier", tools: "Analysis", calendar: "Calendar", notePlaceholder: "e.g. strong quote, check later…", askExample: "Which quotes are about the main theme?" },
      fr: { label: "Chercheur ou journaliste", description: "Retranscrire des entretiens avec les thèmes et les citations clés.", item: "entretien", items: "entretiens", newItem: "Nouvel entretien", output: "Notes d'entretien", makeOutput: "Créer les notes d'entretien", subject: "Sujet", subjectPlaceholder: "p. ex. nom de l'invité, thème", group: "sujet", groups: "sujets", guide: "Dossier", makeGuide: "Créer le dossier", tools: "Analyser", calendar: "Agenda", notePlaceholder: "p. ex. citation forte, à vérifier…", askExample: "Quelles citations portent sur le thème principal ?" },
      de: { label: "Forscher oder Journalist", description: "Interviews transkribieren, mit Themen und wichtigen Zitaten.", item: "Interview", items: "Interviews", newItem: "Neues Interview", output: "Interviewnotizen", makeOutput: "Interviewnotizen erstellen", subject: "Thema", subjectPlaceholder: "z. B. Name des Gasts, Thema", group: "Thema", groups: "Themen", guide: "Dossier", makeGuide: "Dossier erstellen", tools: "Auswerten", calendar: "Kalender", notePlaceholder: "z. B. starkes Zitat, später prüfen…", askExample: "Welche Zitate betreffen das Hauptthema?" },
      ar: { label: "باحث أو صحفي", description: "فرّغ المقابلات مع المحاور والاقتباسات المهمة.", item: "مقابلة", items: "مقابلات", newItem: "مقابلة جديدة", output: "ملاحظات المقابلة", makeOutput: "إنشاء ملاحظات المقابلة", subject: "الموضوع", subjectPlaceholder: "مثلًا: اسم الضيف، المحور", group: "موضوع", groups: "مواضيع", guide: "ملف", makeGuide: "إنشاء الملف", tools: "التحليل", calendar: "التقويم", notePlaceholder: "مثلًا: اقتباس قوي، نتحقق منه لاحقًا…", askExample: "ما الاقتباسات المتعلقة بالمحور الرئيسي؟" },
    },
  },
  {
    id: "creator",
    icon: Clapperboard,
    fields: ["sections", "quotes"],
    words: {
      nl: { label: "Content creator", description: "Video's en podcasts omzetten in shownotes en highlights.", item: "opname", items: "opnames", newItem: "Nieuwe opname", output: "Shownotes", makeOutput: "Shownotes maken", subject: "Onderwerp", subjectPlaceholder: "bv. podcastaflevering 12", group: "reeks", groups: "reeksen", guide: "Dossier", makeGuide: "Dossier maken", tools: "Publiceren", calendar: "Agenda", notePlaceholder: "bv. goede clip, intro inkorten…", askExample: "Welke momenten zijn geschikt als clip?" },
      en: { label: "Content creator", description: "Turn videos and podcasts into show notes and highlights.", item: "recording", items: "recordings", newItem: "New recording", output: "Show notes", makeOutput: "Create show notes", subject: "Topic", subjectPlaceholder: "e.g. podcast episode 12", group: "series", groups: "series", guide: "Dossier", makeGuide: "Create dossier", tools: "Publishing", calendar: "Calendar", notePlaceholder: "e.g. good clip, shorten the intro…", askExample: "Which moments would make a good clip?" },
      fr: { label: "Créateur de contenu", description: "Transformer vidéos et podcasts en notes d'épisode et moments forts.", item: "enregistrement", items: "enregistrements", newItem: "Nouvel enregistrement", output: "Notes d'épisode", makeOutput: "Créer les notes d'épisode", subject: "Sujet", subjectPlaceholder: "p. ex. épisode de podcast 12", group: "série", groups: "séries", guide: "Dossier", makeGuide: "Créer le dossier", tools: "Publier", calendar: "Agenda", notePlaceholder: "p. ex. bon extrait, raccourcir l'intro…", askExample: "Quels moments feraient un bon extrait ?" },
      de: { label: "Content Creator", description: "Videos und Podcasts in Shownotes und Highlights verwandeln.", item: "Aufnahme", items: "Aufnahmen", newItem: "Neue Aufnahme", output: "Shownotes", makeOutput: "Shownotes erstellen", subject: "Thema", subjectPlaceholder: "z. B. Podcast-Folge 12", group: "Serie", groups: "Serien", guide: "Dossier", makeGuide: "Dossier erstellen", tools: "Veröffentlichen", calendar: "Kalender", notePlaceholder: "z. B. guter Clip, Intro kürzen…", askExample: "Welche Momente eignen sich als Clip?" },
      ar: { label: "صانع محتوى", description: "حوّل الفيديوهات والبودكاست إلى ملاحظات حلقة وأبرز اللحظات.", item: "تسجيل", items: "تسجيلات", newItem: "تسجيل جديد", output: "ملاحظات الحلقة", makeOutput: "إنشاء ملاحظات الحلقة", subject: "الموضوع", subjectPlaceholder: "مثلًا: الحلقة 12 من البودكاست", group: "سلسلة", groups: "سلاسل", guide: "ملف", makeGuide: "إنشاء الملف", tools: "النشر", calendar: "التقويم", notePlaceholder: "مثلًا: مقطع جيد، اختصر المقدمة…", askExample: "ما اللحظات المناسبة لمقطع قصير؟" },
    },
  },
  {
    id: "other",
    icon: Sparkles,
    fields: ["sections", "key_terms", "unclear"],
    words: {
      nl: { label: "Anders", description: "Elke opname samenvatten in kernpunten.", item: "opname", items: "opnames", newItem: "Nieuwe opname", output: "Samenvatting", makeOutput: "Samenvatting maken", subject: "Onderwerp", subjectPlaceholder: "bv. onderwerp", group: "onderwerp", groups: "onderwerpen", guide: "Dossier", makeGuide: "Dossier maken", tools: "Verwerken", calendar: "Agenda", notePlaceholder: "bv. belangrijk, later nakijken…", askExample: "Wat werd er afgesproken?" },
      en: { label: "Other", description: "Summarise any recording into key points.", item: "recording", items: "recordings", newItem: "New recording", output: "Summary", makeOutput: "Create summary", subject: "Topic", subjectPlaceholder: "e.g. topic", group: "topic", groups: "topics", guide: "Dossier", makeGuide: "Create dossier", tools: "Processing", calendar: "Calendar", notePlaceholder: "e.g. important, check later…", askExample: "What was agreed?" },
      fr: { label: "Autre", description: "Résumer n'importe quel enregistrement en points clés.", item: "enregistrement", items: "enregistrements", newItem: "Nouvel enregistrement", output: "Résumé", makeOutput: "Créer le résumé", subject: "Sujet", subjectPlaceholder: "p. ex. sujet", group: "sujet", groups: "sujets", guide: "Dossier", makeGuide: "Créer le dossier", tools: "Traitement", calendar: "Agenda", notePlaceholder: "p. ex. important, à revoir…", askExample: "Qu'est-ce qui a été convenu ?" },
      de: { label: "Andere", description: "Jede Aufnahme in Kernpunkten zusammenfassen.", item: "Aufnahme", items: "Aufnahmen", newItem: "Neue Aufnahme", output: "Zusammenfassung", makeOutput: "Zusammenfassung erstellen", subject: "Thema", subjectPlaceholder: "z. B. Thema", group: "Thema", groups: "Themen", guide: "Dossier", makeGuide: "Dossier erstellen", tools: "Verarbeiten", calendar: "Kalender", notePlaceholder: "z. B. wichtig, später prüfen…", askExample: "Was wurde vereinbart?" },
      ar: { label: "أخرى", description: "لخّص أي تسجيل في نقاط أساسية.", item: "تسجيل", items: "تسجيلات", newItem: "تسجيل جديد", output: "ملخص", makeOutput: "إنشاء الملخص", subject: "الموضوع", subjectPlaceholder: "مثلًا: الموضوع", group: "موضوع", groups: "مواضيع", guide: "ملف", makeGuide: "إنشاء الملف", tools: "المعالجة", calendar: "التقويم", notePlaceholder: "مثلًا: مهم، نراجعه لاحقًا…", askExample: "ما الذي تم الاتفاق عليه؟" },
    },
  },
];

export const roleOf = (id: string | undefined): Role => ROLES.find((r) => r.id === id) ?? ROLES[0];

/** Eerste letter groot, voor titels (Vakken, Projecten). Duits heeft al hoofdletters, Arabisch geen. */
export const cap = (s: string) => s.charAt(0).toLocaleUpperCase() + s.slice(1);

/** Rollen met oefenvragen: kaartjes, quiz, herhalen en proefexamen. De andere rollen zien die niet. */
export const practices = (role: Role) => role.fields.includes("questions");

/** Kleine letter midden in een zin (de studiegids), behalve in het Duits, waar zelfstandige naamwoorden groot blijven. */
export const low = (s: string, lang: string) => (lang === "de" ? s : s.toLocaleLowerCase());
