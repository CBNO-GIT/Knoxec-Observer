//! Rollen: wat de gebruiker opneemt en welke output Observer daarvan maakt.
//! Eén plek voor de AI-opdracht per rol en voor de koppen in PDF/Markdown (NL/EN).
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    #[default]
    Student,
    Teacher,
    Employee,
    Researcher,
    Creator,
    Other,
}

/// Velden die het taalmodel kan invullen (naast title en summary, die er altijd zijn).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    KeyTerms,
    Sections,
    Questions,
    Decisions,
    ActionItems,
    Quotes,
    Unclear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Nl,
    En,
    Fr,
    De,
    Ar,
}

impl Lang {
    pub fn parse(s: &str) -> Self {
        let s = s.trim().to_lowercase();
        if s.starts_with("en") {
            Lang::En
        } else if s.starts_with("fr") {
            Lang::Fr
        } else if s.starts_with("de") {
            Lang::De
        } else if s.starts_with("ar") {
            Lang::Ar
        } else {
            Lang::Nl
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Lang::Nl => "nl",
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Ar => "ar",
        }
    }
    /// Taalcode voor Word (w:lang).
    pub fn locale(self) -> &'static str {
        match self {
            Lang::Nl => "nl-BE",
            Lang::En => "en-GB",
            Lang::Fr => "fr-BE",
            Lang::De => "de-DE",
            Lang::Ar => "ar-SA",
        }
    }
    /// Van rechts naar links (Arabisch).
    pub fn rtl(self) -> bool {
        self == Lang::Ar
    }
}

impl Profile {
    /// Onbekende of lege waarde → student (de oorspronkelijke werking).
    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "teacher" => Profile::Teacher,
            "employee" => Profile::Employee,
            "researcher" => Profile::Researcher,
            "creator" => Profile::Creator,
            "other" => Profile::Other,
            _ => Profile::Student,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Profile::Student => "student",
            Profile::Teacher => "teacher",
            Profile::Employee => "employee",
            Profile::Researcher => "researcher",
            Profile::Creator => "creator",
            Profile::Other => "other",
        }
    }

    pub fn fields(self) -> &'static [Field] {
        use Field::*;
        match self {
            Profile::Student => &[KeyTerms, Sections, Questions, Unclear],
            Profile::Teacher => &[Sections, KeyTerms, Questions, Unclear],
            Profile::Employee => &[Decisions, ActionItems, Sections, Unclear],
            Profile::Researcher => &[Sections, Quotes, Unclear],
            Profile::Creator => &[Sections, Quotes],
            Profile::Other => &[Sections, KeyTerms, Unclear],
        }
    }

    /// Rollen met oefenvragen (kaartjes, quiz, proefexamen). De andere rollen krijgen per vak of
    /// project een dossier zonder examen.
    pub fn practices(self) -> bool {
        self.fields().contains(&Field::Questions)
    }

    /// Wie de gebruiker is en wat er opgenomen werd (voor de systeemprompt, in het Nederlands).
    pub fn who(self) -> (&'static str, &'static str) {
        match self {
            Profile::Student => ("een student die een les wil leren", "een les"),
            Profile::Teacher => ("een docent die een les wil verwerken voor studenten", "een les"),
            Profile::Employee => ("een werknemer die verslag maakt van een vergadering", "een vergadering"),
            Profile::Researcher => ("een onderzoeker of journalist die een interview verwerkt", "een interview"),
            Profile::Creator => ("een maker van video's of podcasts", "een video of podcast"),
            Profile::Other => ("iemand die een opname wil samenvatten", "een opname"),
        }
    }

    /// Beschrijving per veld voor de AI-opdracht.
    pub fn field_instruction(self, f: Field) -> &'static str {
        use Field::*;
        match (self, f) {
            (_, KeyTerms) => "key_terms: de belangrijkste begrippen, elk met een uitleg van 1 à 2 zinnen",
            (Profile::Employee, Sections) => "sections: de besproken punten, elk met een heading en een korte uitleg (volledige zinnen; regels die met '- ' beginnen worden opsommingen)",
            (Profile::Researcher, Sections) => "sections: de belangrijkste thema's uit het interview, elk met een heading en uitleg",
            (Profile::Creator, Sections) => "sections: shownotes per onderwerp, elk met een heading en een korte beschrijving",
            (Profile::Teacher, Sections) => "sections: lesverslag per onderwerp voor studenten die afwezig waren, elk met een heading en duidelijke uitleg",
            (_, Sections) => "sections: logisch geordende onderwerpen, elk met een heading en uitleg (volledige zinnen; regels die met '- ' beginnen worden opsommingen)",
            (Profile::Teacher, Questions) => "questions: 5 tot 8 toetsvragen met het juiste antwoord, alleen over wat behandeld werd",
            (_, Questions) => "questions: 5 tot 8 oefenvragen met het juiste antwoord, alleen over wat in de notities staat",
            (_, Decisions) => "decisions: de genomen beslissingen, elk als één korte zin (mag leeg)",
            (_, ActionItems) => "action_items: concrete actiepunten met task (wat), owner (wie, leeg als niet genoemd) en deadline (leeg als niet genoemd); verzin geen namen of datums",
            (Profile::Creator, Quotes) => "quotes: 3 tot 6 sterke uitspraken die geschikt zijn als highlight, letterlijk uit het transcript, met korte context",
            (_, Quotes) => "quotes: de belangrijkste letterlijke citaten uit het transcript, met korte context (wie of waarover)",
            (Profile::Employee, Unclear) => "unclear: open vragen en punten waarover nog geen beslissing is (mag leeg)",
            (_, Unclear) => "unclear: punten die onduidelijk, tegenstrijdig of waarschijnlijk verkeerd herkend zijn (mag leeg)",
        }
    }
}

/// Koppen en vaste teksten in de export, per rol en taal.
pub struct Labels {
    pub fallback_title: &'static str,
    pub summary: &'static str,
    pub key_terms: &'static str,
    pub questions: &'static str,
    pub answers: &'static str,
    pub decisions: &'static str,
    pub action_items: &'static str,
    pub col_task: &'static str,
    pub col_owner: &'static str,
    pub col_deadline: &'static str,
    pub quotes: &'static str,
    pub highlights: &'static str,
    pub own_notes: &'static str,
    pub exam: &'static str,
    pub glossary: &'static str,
    pub unclear: &'static str,
    pub unclear_intro: Option<&'static str>,
    pub disclaimer: &'static str,
    pub made_with: &'static str,
}

pub fn labels(p: Profile, lang: Lang) -> Labels {
    // Per taal: Nederlands, Engels, Frans, Duits, Arabisch.
    let t = |nl: &'static str, en: &'static str, fr: &'static str, de: &'static str, ar: &'static str| match lang {
        Lang::Nl => nl,
        Lang::En => en,
        Lang::Fr => fr,
        Lang::De => de,
        Lang::Ar => ar,
    };
    Labels {
        fallback_title: match p {
            Profile::Student => t("Leerstof", "Study notes", "Notes de cours", "Lernstoff", "ملخص الدرس"),
            Profile::Teacher => t("Lesverslag", "Lesson report", "Compte rendu de cours", "Unterrichtsbericht", "تقرير الدرس"),
            Profile::Employee => t("Notulen", "Meeting notes", "Compte rendu de réunion", "Protokoll", "محضر الاجتماع"),
            Profile::Researcher => t("Interviewnotities", "Interview notes", "Notes d'entretien", "Interviewnotizen", "ملاحظات المقابلة"),
            Profile::Creator => t("Shownotes", "Show notes", "Notes d'épisode", "Shownotes", "ملاحظات الحلقة"),
            Profile::Other => t("Samenvatting", "Summary", "Résumé", "Zusammenfassung", "ملخص"),
        },
        summary: t("Samenvatting", "Summary", "Résumé", "Zusammenfassung", "ملخص"),
        key_terms: t("Kernbegrippen", "Key terms", "Notions clés", "Schlüsselbegriffe", "المفاهيم الأساسية"),
        questions: if p == Profile::Teacher {
            t("Toetsvragen", "Test questions", "Questions d'évaluation", "Prüfungsfragen", "أسئلة التقييم")
        } else {
            t("Oefenvragen", "Practice questions", "Questions d'entraînement", "Übungsfragen", "أسئلة تدريبية")
        },
        answers: t("Antwoorden", "Answers", "Réponses", "Antworten", "الإجابات"),
        decisions: t("Beslissingen", "Decisions", "Décisions", "Entscheidungen", "القرارات"),
        action_items: t("Actiepunten", "Action items", "Actions à mener", "Aufgaben", "المهام"),
        col_task: t("Wat", "Task", "Tâche", "Aufgabe", "المهمة"),
        col_owner: t("Wie", "Owner", "Responsable", "Wer", "المسؤول"),
        col_deadline: t("Deadline", "Deadline", "Échéance", "Frist", "الموعد النهائي"),
        quotes: if p == Profile::Creator {
            t("Highlights", "Highlights", "Moments forts", "Highlights", "أبرز اللحظات")
        } else {
            t("Belangrijkste citaten", "Key quotes", "Citations clés", "Wichtigste Zitate", "أهم الاقتباسات")
        },
        highlights: t("Gemarkeerd tijdens de opname", "Marked during the recording", "Marqué pendant l'enregistrement", "Während der Aufnahme markiert", "تم تمييزه أثناء التسجيل"),
        own_notes: t("Eigen notities", "My notes", "Mes notes", "Eigene Notizen", "ملاحظاتي"),
        exam: t("Proefexamen", "Practice exam", "Examen blanc", "Probeprüfung", "امتحان تجريبي"),
        glossary: t("Begrippenlijst", "Glossary", "Glossaire", "Glossar", "قائمة المصطلحات"),
        unclear: if p == Profile::Employee {
            t("Open vragen", "Open questions", "Questions ouvertes", "Offene Fragen", "أسئلة مفتوحة")
        } else {
            t("Controleer dit nog", "Check this", "À vérifier", "Bitte prüfen", "يُرجى التحقق")
        },
        unclear_intro: if p == Profile::Employee {
            None
        } else {
            Some(t(
                "Deze punten waren onduidelijk in de opname:",
                "These points were unclear in the recording:",
                "Ces points n'étaient pas clairs dans l'enregistrement :",
                "Diese Punkte waren in der Aufnahme unklar:",
                "كانت هذه النقاط غير واضحة في التسجيل:",
            ))
        },
        disclaimer: t(
            "Automatisch gemaakt uit een transcript. Controleer de inhoud.",
            "Generated automatically from a transcript. Please check the content.",
            "Généré automatiquement à partir d'une transcription. Vérifiez le contenu.",
            "Automatisch aus einem Transkript erstellt. Bitte den Inhalt prüfen.",
            "أُنشئ تلقائيًا من نص مكتوب. يُرجى التحقق من المحتوى.",
        ),
        made_with: t(
            "Gemaakt met Observer van Ilias Belkhou",
            "Made with Observer by Ilias Belkhou",
            "Créé avec Observer d'Ilias Belkhou",
            "Erstellt mit Observer von Ilias Belkhou",
            "أُنشئ باستخدام Observer من Ilias Belkhou",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_roundtrip() {
        for p in [Profile::Student, Profile::Teacher, Profile::Employee, Profile::Researcher, Profile::Creator, Profile::Other] {
            assert_eq!(Profile::parse(p.id()), p);
        }
        assert_eq!(Profile::parse(""), Profile::Student);
        assert_eq!(Profile::parse("onzin"), Profile::Student);
        assert_eq!(Lang::parse("en-GB"), Lang::En);
        assert_eq!(Lang::parse("nl"), Lang::Nl);
        assert_eq!(Lang::parse("fr-BE"), Lang::Fr);
        assert_eq!(Lang::parse("de"), Lang::De);
        assert_eq!(Lang::parse("ar"), Lang::Ar);
        assert!(Lang::Ar.rtl() && !Lang::Fr.rtl());
    }

    #[test]
    fn every_field_has_an_instruction() {
        for p in [Profile::Student, Profile::Teacher, Profile::Employee, Profile::Researcher, Profile::Creator, Profile::Other] {
            for f in p.fields() {
                assert!(!p.field_instruction(*f).is_empty());
            }
        }
        assert!(Profile::Employee.fields().contains(&Field::ActionItems));
        assert!(!Profile::Employee.fields().contains(&Field::Questions));
    }

    #[test]
    fn labels_differ_per_role_and_language() {
        assert_eq!(labels(Profile::Teacher, Lang::Nl).questions, "Toetsvragen");
        assert_eq!(labels(Profile::Student, Lang::En).questions, "Practice questions");
        assert_eq!(labels(Profile::Employee, Lang::Nl).unclear, "Open vragen");
        assert!(labels(Profile::Employee, Lang::Nl).unclear_intro.is_none());
        for l in [Lang::Nl, Lang::En, Lang::Fr, Lang::De, Lang::Ar] {
            assert!(labels(Profile::Other, l).made_with.contains("Ilias Belkhou"));
        }
        assert_eq!(labels(Profile::Student, Lang::De).questions, "Übungsfragen");
    }
}
