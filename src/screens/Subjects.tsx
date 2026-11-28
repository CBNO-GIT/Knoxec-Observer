import { useEffect, useMemo, useState } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { BookOpen, CircleCheck, FileDown, FolderOpen, GraduationCap, LoaderCircle, Sparkles, TriangleAlert } from "lucide-react";
import { api, errText, fmtDate, promptLang, subjectsOf, templateFor } from "../api";
import { useI18n } from "../i18n";
import { cap, low, practices } from "../roles";
import { cn } from "../lib/cn";
import Practice from "../components/Practice";
import type { ExportFormat, Notes, Prefs, Screen, SetupState, StudyGuide, Summary, Template } from "../types";
import { Alert, Badge, Button, Card, CardHeader, EmptyState, PageHeader, Segmented, Select } from "../components/ui";

interface Props {
  state: SetupState;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  items: Summary[];
  onOpen: (id: string) => void;
  go: (s: Screen) => void;
  reload: () => void;
}

const safeName = (s: string) => s.replace(/[\\/:*?"<>|]/g, "").trim().slice(0, 80) || "Studiegids";

export default function Subjects({ state, prefs, setPrefs, items, onOpen, go }: Props) {
  const { t, r, role, locale, lang } = useI18n();
  // Studenten en docenten krijgen een studiegids met proefexamen; de andere rollen een dossier zonder examen.
  const exam = practices(role);
  const intro = exam
    ? t("Alle {items} per {group} samen, met een {guide}, begrippenlijst en proefexamen.", { items: r.items, group: r.group, guide: low(r.guide, lang) })
    : t("Alle {items} per {group} samen in een dossier, met een overzicht en een begrippenlijst.", { items: r.items, group: r.group });
  const subjects = useMemo(() => subjectsOf(items), [items]);
  const [current, setCurrent] = useState<string | null>(subjects[0] ?? null);
  const [guide, setGuide] = useState<StudyGuide | null>(null);
  const [loading, setLoading] = useState(false);
  const [building, setBuilding] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [tab, setTab] = useState<"overview" | "glossary" | "exam">("overview");
  const [templates, setTemplates] = useState<Template[]>([]);
  useEffect(() => { api.templates().then(setTemplates).catch(() => {}); }, []);

  const llm = state.llm.find((l) => l.id === prefs.llmId);
  const canBuild = state.ollama.running && !!llm?.installed;

  useEffect(() => {
    if (current && !subjects.some((s) => s.toLowerCase() === current.toLowerCase())) setCurrent(subjects[0] ?? null);
    if (!current && subjects.length) setCurrent(subjects[0]);
  }, [subjects]);

  useEffect(() => {
    setGuide(null);
    setError(null);
    setMsg(null);
    setTab("overview");
    if (!current) return;
    setLoading(true);
    api.guide(current).then(setGuide).catch(() => setGuide(null)).finally(() => setLoading(false));
  }, [current]);

  const lessons = items.filter((i) => current && i.subject.toLowerCase() === current.toLowerCase()).sort((a, b) => a.created_ms - b.created_ms);
  const withNotes = lessons.filter((l) => l.has_notes).length;

  async function build() {
    if (!current) return;
    setBuilding(true);
    setError(null);
    setMsg(null);
    try {
      const g = await api.buildGuide(current, prefs.llmId, promptLang(prefs.language, lang), prefs.role, 12);
      setGuide(g);
      setTab("overview");
    } catch (e) {
      setError(errText(e));
    } finally {
      setBuilding(false);
    }
  }

  async function exportAs(fmt: ExportFormat) {
    if (!current || !guide) return;
    setError(null);
    setMsg(null);
    const ext = fmt;
    try {
      const path = await save({
        defaultPath: `${safeName(`${r.guide} ${current}`)}.${ext}`,
        filters: [{ name: fmt === "pdf" ? "PDF" : fmt === "docx" ? "Word" : "Markdown", extensions: [ext] }],
      });
      if (!path) return;
      await api.exportGuide(current, path, fmt, prefs.credit || null, lang, prefs.role, templateFor(prefs, current));
      setMsg(t("Opgeslagen als {path}", { path }));
    } catch (e) {
      setError(errText(e));
    }
  }

  const practiceNotes: Notes | null = guide
    ? { title: guide.subject, summary: guide.overview, key_terms: guide.glossary.map((g) => ({ term: g.term, explanation: g.explanation })), sections: [], questions: guide.exam, unclear: [] }
    : null;

  if (subjects.length === 0) {
    return (
      <div>
        <PageHeader title={cap(r.groups)} description={intro} />
        <Card>
          <EmptyState
            icon={BookOpen}
            title={t("Nog geen {groups}", { groups: r.groups })}
            description={t("Vul bij een nieuwe opname het veld ‘{field}’ in, of geef een bestaande {item} een {group} bovenaan bij Nakijken.", { field: r.subject, item: r.item, group: r.group })}
            action={<Button size="sm" onClick={() => go("library")}>{t("Naar de bibliotheek")}</Button>}
          />
        </Card>
      </div>
    );
  }

  return (
    <div>
      <PageHeader title={cap(r.groups)} description={intro} />
      <div className="grid gap-4 lg:grid-cols-[220px_1fr]">
        <Card className="h-fit overflow-hidden">
          <ul className="divide-y divide-line">
            {subjects.map((s) => {
              const n = items.filter((i) => i.subject.toLowerCase() === s.toLowerCase()).length;
              return (
                <li key={s}>
                  <button
                    onClick={() => setCurrent(s)}
                    className={cn("flex w-full items-center gap-2 px-3 py-2.5 text-start text-[13px] transition-colors", current === s ? "bg-elevated text-white" : "text-muted hover:bg-hover hover:text-white")}
                  >
                    <BookOpen className="size-3.5 shrink-0" />
                    <span className="truncate">{s}</span>
                    <span className="ms-auto font-mono text-[11px] text-faint">{n}</span>
                  </button>
                </li>
              );
            })}
          </ul>
        </Card>

        {current && (
          <div className="space-y-4">
            <Card>
              <CardHeader
                action={
                  <Select
                    className="h-7 w-52 text-xs"
                    value={prefs.subjectTemplates[current.toLowerCase()] ?? ""}
                    title={t("Sjabloon voor alle {items} hier", { items: r.items })}
                    onChange={(e) => {
                      const m = { ...prefs.subjectTemplates };
                      if (e.target.value) m[current.toLowerCase()] = e.target.value; else delete m[current.toLowerCase()];
                      setPrefs({ ...prefs, subjectTemplates: m });
                    }}
                  >
                    <option value="">{t("Sjabloon: zoals in Instellingen")}</option>
                    {templates.map((tp) => <option key={tp.id} value={tp.id}>{t("Sjabloon: {name}", { name: tp.builtin ? t(tp.name) : tp.name })}</option>)}
                  </Select>
                }
                title={current} description={t("{n} {items} · {m} uitgewerkt", { n: lessons.length, items: lessons.length === 1 ? r.item : r.items, m: withNotes })} />
              <ul className="divide-y divide-line">
                {lessons.map((l) => (
                  <li key={l.id}>
                    <button onClick={() => onOpen(l.id)} className="flex w-full items-center gap-3 px-4 py-2 text-start text-[13px] hover:bg-elevated">
                      <span className="w-24 shrink-0 text-xs text-faint">{fmtDate(l.created_ms, locale)}</span>
                      <span className="truncate">{l.title}</span>
                      <span className="ms-auto">{l.has_notes ? <Badge tone="success">{t("Uitgewerkt")}</Badge> : <Badge tone="warning">{t("Transcript")}</Badge>}</span>
                    </button>
                  </li>
                ))}
              </ul>
            </Card>

            {msg && <Alert tone="success" icon={CircleCheck}>{msg}</Alert>}
            {error && <Alert tone="danger" icon={TriangleAlert}>{error}</Alert>}

            <Card>
              <CardHeader
                icon={exam ? GraduationCap : FolderOpen}
                title={r.guide}
                description={guide ? t("Gemaakt op {date} uit {n} {items}.", { date: fmtDate(guide.created_ms, locale), n: guide.lessons.length, items: guide.lessons.length === 1 ? r.item : r.items }) : exam ? t("Overzicht, begrippenlijst en een proefexamen van 12 vragen.") : t("Overzicht en begrippenlijst.")}
                action={
                  <div className="flex gap-2">
                    {guide && (["pdf", "docx", "md"] as ExportFormat[]).map((f) => (
                      <Button key={f} size="sm" onClick={() => exportAs(f)}><FileDown /> {f === "pdf" ? "PDF" : f === "docx" ? "Word" : "Markdown"}</Button>
                    ))}
                    <Button size="sm" variant={guide ? "outline" : "primary"} disabled={building || withNotes === 0 || !canBuild} onClick={build} title={!canBuild ? t("Ollama of het taalmodel is nog niet klaar.") : undefined}>
                      {building ? <LoaderCircle className="animate-spin" /> : <Sparkles />} {building ? t("Bezig…") : guide ? t("Opnieuw maken") : r.makeGuide}
                    </Button>
                  </div>
                }
              />
              <div className="p-4">
                {loading ? (
                  <div className="flex items-center gap-2 text-xs text-muted"><LoaderCircle className="size-3.5 animate-spin" /> {t("Laden…")}</div>
                ) : building ? (
                  <div className="flex items-center gap-2 text-[13px] text-muted"><LoaderCircle className="size-4 animate-spin" /> {exam ? t("Het taalmodel leest alle {items} en stelt een proefexamen op. Dit kan een paar minuten duren.", { items: r.items }) : t("Het taalmodel leest alle {items} en schrijft een overzicht. Dit kan een paar minuten duren.", { items: r.items })}</div>
                ) : !guide ? (
                  <p className="text-[13px] text-muted">
                    {withNotes === 0
                      ? t("Maak eerst {output} van minstens één {item} hier.", { output: r.output.toLowerCase(), item: r.item })
                      : exam
                        ? t("Klik op ‘{button}’. De begrippen worden letterlijk overgenomen uit je {output}; het overzicht en het proefexamen maakt het lokale taalmodel.", { button: r.makeGuide, output: r.output.toLowerCase() })
                        : t("Klik op ‘{button}’. De begrippen worden letterlijk overgenomen uit je {output}; het overzicht maakt het lokale taalmodel.", { button: r.makeGuide, output: r.output.toLowerCase() })}
                  </p>
                ) : (
                  <div className="space-y-4">
                    {guide.skipped.length > 0 && (
                      <Alert tone="warning" icon={TriangleAlert}>{t("Niet meegenomen (nog geen {output}): {list}", { output: r.output.toLowerCase(), list: guide.skipped.join(", ") })}</Alert>
                    )}
                    <Segmented
                      size="sm"
                      value={tab}
                      onChange={setTab}
                      options={[
                        { value: "overview", label: t("Overzicht") },
                        { value: "glossary", label: t("Begrippenlijst"), count: guide.glossary.length },
                        ...(exam ? [{ value: "exam" as const, label: t("Proefexamen"), count: guide.exam.length }] : []),
                      ]}
                    />
                    {tab === "overview" && (
                      <div className="space-y-4">
                        <p className="text-[13px] leading-6 text-zinc-200">{guide.overview}</p>
                        <div className="space-y-3">
                          {guide.lessons.map((l, i) => (
                            <div key={i} className="rounded-md border border-line px-3 py-2.5">
                              <div className="mb-1 flex items-center gap-2 text-[13px] font-medium">{l.title}<span className="ms-auto text-xs font-normal text-faint">{fmtDate(l.created_ms, locale)}</span></div>
                              <p className="text-xs leading-5 text-muted">{l.summary}</p>
                            </div>
                          ))}
                        </div>
                      </div>
                    )}
                    {tab === "glossary" && (
                      <div className="divide-y divide-line rounded-md border border-line">
                        {guide.glossary.map((g) => (
                          <div key={g.term} className="grid grid-cols-[180px_1fr] gap-3 px-3 py-2 text-[13px]">
                            <span className="font-medium">{g.term}</span>
                            <span className="text-zinc-200">{g.explanation}<span className="mt-0.5 block text-[11px] text-faint">{g.lessons.join(" · ")}</span></span>
                          </div>
                        ))}
                      </div>
                    )}
                    {tab === "exam" && practiceNotes && <Practice notes={practiceNotes} />}
                  </div>
                )}
              </div>
            </Card>
          </div>
        )}
      </div>
    </div>
  );
}
