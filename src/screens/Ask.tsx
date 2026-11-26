import { useEffect, useMemo, useRef, useState } from "react";
import { ArrowUp, FileText, LoaderCircle, MessagesSquare, NotebookPen, Sparkles, Trash2, TriangleAlert } from "lucide-react";
import { api, errText, fmtClock, promptLang, subjectsOf } from "../api";
import { useI18n } from "../i18n";
import type { ChatTurn, Passage, Prefs, Screen, SetupState, Summary } from "../types";
import { Alert, Button, Card, EmptyState, PageHeader, Select, Textarea } from "../components/ui";

interface Props {
  state: SetupState;
  prefs: Prefs;
  items: Summary[];
  onOpen: (id: string, at?: number | null) => void;
  go: (s: Screen) => void;
}

type Msg = { q: string; a?: string; sources?: Passage[]; error?: string };

/** Antwoord met [1], [2] als klikbare bronverwijzingen. */
function AnswerText({ text, sources, onSource }: { text: string; sources: Passage[]; onSource: (p: Passage) => void }) {
  const parts = text.split(/(\[\d+\])/g);
  return (
    <p className="whitespace-pre-wrap text-[13px] leading-6 text-zinc-200">
      {parts.map((p, i) => {
        const m = p.match(/^\[(\d+)\]$/);
        const src = m ? sources[Number(m[1]) - 1] : undefined;
        return src ? (
          <button key={i} onClick={() => onSource(src)} className="mx-0.5 rounded bg-elevated px-1 font-mono text-[11px] text-white hover:bg-hover" title={src.title}>{m![1]}</button>
        ) : (
          <span key={i}>{p.replace(/\*\*/g, "")}</span>
        );
      })}
    </p>
  );
}

export default function Ask({ state, prefs, items, onOpen, go }: Props) {
  const { t, r, lang } = useI18n();
  const [msgs, setMsgs] = useState<Msg[]>([]);
  const [q, setQ] = useState("");
  const [subject, setSubject] = useState("");
  const [busy, setBusy] = useState(false);
  const end = useRef<HTMLDivElement>(null);
  const subjects = useMemo(() => subjectsOf(items), [items]);
  const llm = state.llm.find((l) => l.id === prefs.llmId);
  const ready = state.ollama.running && !!llm?.installed;

  useEffect(() => { end.current?.scrollIntoView({ behavior: "smooth" }); }, [msgs]);

  async function send(question = q) {
    const text = question.trim();
    if (!text || busy) return;
    setQ("");
    setBusy(true);
    const history: ChatTurn[] = msgs.filter((m) => m.a).map((m) => ({ question: m.q, answer: m.a! }));
    setMsgs((m) => [...m, { q: text }]);
    try {
      const ans = await api.ask(text, prefs.llmId, promptLang(prefs.language, lang), history, subject || null);
      setMsgs((m) => m.map((x, i) => (i === m.length - 1 ? { ...x, a: ans.text, sources: ans.sources } : x)));
    } catch (e) {
      setMsgs((m) => m.map((x, i) => (i === m.length - 1 ? { ...x, error: errText(e) } : x)));
    } finally {
      setBusy(false);
    }
  }

  const kindLabel = (p: Passage) => (p.kind === "transcript" ? t("Transcript") : p.kind === "own" ? t("Eigen notities") : p.kind === "doc" ? t("Document") : r.output);
  const examples = [t("Wat is het verschil tussen een subnet en een VLAN?"), t("Welke opdrachten of deadlines werden genoemd?"), t("Wat moet ik kennen voor het examen?")];

  return (
    <div className="flex min-h-[calc(100vh-9rem)] flex-col">
      <PageHeader
        title={t("Vragen stellen")}
        description={t("Stel een vraag over al je {items}. Het lokale taalmodel antwoordt alleen met wat erin staat, met bronnen.", { items: r.items })}
        actions={
          <>
            {subjects.length > 0 && (
              <Select className="w-48" value={subject} onChange={(e) => setSubject(e.target.value)}>
                <option value="">{t("Alle vakken")}</option>
                {subjects.map((s) => <option key={s} value={s}>{s}</option>)}
              </Select>
            )}
            {msgs.length > 0 && <Button onClick={() => setMsgs([])} title={t("Gesprek wissen")}><Trash2 /></Button>}
          </>
        }
      />
      {!ready && <Alert tone="warning" icon={TriangleAlert} className="mb-4">{t("Ollama of het taalmodel is nog niet klaar.")} <button className="underline" onClick={() => go("setup")}>{t("Open de installatie")}</button></Alert>}

      <div className="flex-1 space-y-4">
        {msgs.length === 0 ? (
          <Card>
            <EmptyState
              icon={MessagesSquare}
              title={t("Vraag het aan je {items}", { items: r.items })}
              description={t("Bv. “wat zei de docent over VLAN's?” Klik op een bron om naar dat moment te springen.")}
              action={
                <div className="flex flex-wrap justify-center gap-2">
                  {examples.map((e) => <Button key={e} size="sm" disabled={!ready} onClick={() => send(e)}><Sparkles /> {e}</Button>)}
                </div>
              }
            />
          </Card>
        ) : (
          msgs.map((m, i) => (
            <div key={i} className="space-y-2">
              <div className="ms-auto w-fit max-w-[80%] rounded-lg bg-white px-3 py-2 text-[13px] text-black">{m.q}</div>
              <Card className="px-4 py-3">
                {m.error ? (
                  <Alert tone="danger" icon={TriangleAlert}>{m.error}</Alert>
                ) : m.a === undefined ? (
                  <div className="flex items-center gap-2 text-[13px] text-muted"><LoaderCircle className="size-4 animate-spin" /> {t("Zoeken in je {items} en antwoord schrijven…", { items: r.items })}</div>
                ) : (
                  <div className="space-y-3">
                    <AnswerText text={m.a} sources={m.sources ?? []} onSource={(p) => onOpen(p.item_id, p.kind === "transcript" ? p.at_ms : null)} />
                    {(m.sources ?? []).length > 0 && (
                      <div className="space-y-1 border-t border-line pt-2">
                        {m.sources!.map((s, k) => (
                          <button key={k} onClick={() => onOpen(s.item_id, s.kind === "transcript" ? s.at_ms : null)} className="flex w-full items-start gap-2 rounded px-1.5 py-1 text-start text-xs hover:bg-hover">
                            <span className="mt-px font-mono text-[11px] text-faint">[{k + 1}]</span>
                            {s.kind === "own" ? <NotebookPen className="mt-0.5 size-3 shrink-0 text-faint" /> : <FileText className="mt-0.5 size-3 shrink-0 text-faint" />}
                            <span className="min-w-0 flex-1">
                              <span className="font-medium text-white">{s.title}</span>
                              <span className="text-faint"> · {kindLabel(s)}{s.at_ms !== null ? ` · ${fmtClock(s.at_ms)}` : ""}</span>
                              <span className="line-clamp-1 text-muted">{s.text}</span>
                            </span>
                          </button>
                        ))}
                      </div>
                    )}
                  </div>
                )}
              </Card>
            </div>
          ))
        )}
        <div ref={end} />
      </div>

      <form className="sticky bottom-0 mt-4 flex items-end gap-2 bg-canvas pb-1 pt-2" onSubmit={(e) => { e.preventDefault(); send(); }}>
        <Textarea
          rows={2}
          value={q}
          disabled={!ready}
          placeholder={t("Stel een vraag over je {items}…", { items: r.items })}
          onChange={(e) => setQ(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); send(); } }}
          className="min-h-11 flex-1 resize-none"
        />
        <Button type="submit" variant="primary" className="h-11 w-11 p-0" disabled={!q.trim() || busy || !ready} title={t("Versturen")}>
          {busy ? <LoaderCircle className="animate-spin" /> : <ArrowUp />}
        </Button>
      </form>
    </div>
  );
}
