import { glossaryKey } from "../api";
import { useI18n } from "../i18n";
import type { Prefs } from "../types";
import { Input, Label } from "./ui";

/** Vak/onderwerp plus vaktermen. De termen worden per vak onthouden en gaan als hint naar Whisper. */
export default function SubjectFields({ subject, setSubject, prefs, setPrefs, disabled, subjects = [] }: {
  subjects?: string[];
  subject: string;
  setSubject: (s: string) => void;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  disabled?: boolean;
}) {
  const { t, r } = useI18n();
  const key = glossaryKey(subject);
  const terms = prefs.glossary[key] ?? "";
  const setTerms = (v: string) => {
    const glossary = { ...prefs.glossary };
    if (v.trim()) glossary[key] = v.slice(0, 300);
    else delete glossary[key];
    setPrefs({ ...prefs, glossary });
  };
  return (
    <>
      <div>
        <Label hint={t("optioneel")}>{r.subject}</Label>
        <Input value={subject} disabled={disabled} placeholder={r.subjectPlaceholder} list="observer-subjects" onChange={(e) => setSubject(e.target.value)} />
        <datalist id="observer-subjects">{subjects.map((s) => <option key={s} value={s} />)}</datalist>
      </div>
      <div className="sm:col-span-2">
        <Label hint={subject.trim() ? t("onthouden voor {subject}", { subject: subject.trim() }) : t("optioneel")}>{t("Vaktermen")}</Label>
        <Input value={terms} disabled={disabled} placeholder={t("bv. SIEM, firewall, VLAN")} onChange={(e) => setTerms(e.target.value)} />
      </div>
      <p className="-mt-2 text-xs text-faint sm:col-span-2">{t("Namen en vaktermen helpen Whisper ze juist te schrijven. Per {group} onthouden.", { group: r.group })}</p>
    </>
  );
}
