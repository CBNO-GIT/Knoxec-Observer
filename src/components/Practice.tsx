import { useEffect, useMemo, useState } from "react";
import { Check, CircleCheck, Layers, ListChecks, RotateCcw, Shuffle, Trophy, X } from "lucide-react";
import { cn } from "../lib/cn";
import { useI18n } from "../i18n";
import { egg } from "../eggs";
import type { Notes } from "../types";
import { Badge, Button, Card, EmptyState, Kbd, Segmented, Textarea } from "./ui";

type Card_ = { id: string; kind: "term" | "question"; front: string; back: string };
type QuizItem =
  | { id: string; kind: "choice"; prompt: string; options: string[]; answer: number }
  | { id: string; kind: "open"; prompt: string; answer: string };

function shuffle<T>(arr: T[]): T[] {
  const a = [...arr];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

/** Kaartjes uit de leerstof: begrippen en oefenvragen. */
export function deckFrom(notes: Notes): Card_[] {
  const terms = notes.key_terms
    .filter((k) => k.term.trim() && k.explanation.trim())
    .map((k, i) => ({ id: `t${i}`, kind: "term" as const, front: k.term.trim(), back: k.explanation.trim() }));
  const qs = notes.questions
    .filter((q) => q.question.trim() && q.answer.trim())
    .map((q, i) => ({ id: `q${i}`, kind: "question" as const, front: q.question.trim(), back: q.answer.trim() }));
  return [...terms, ...qs];
}

/** Quiz: meerkeuze bij begrippen (welk begrip hoort bij deze uitleg?), open vragen met zelfcontrole. */
export function quizFrom(notes: Notes): QuizItem[] {
  const terms = notes.key_terms.filter((k) => k.term.trim() && k.explanation.trim());
  const items: QuizItem[] = [];
  if (terms.length >= 3) {
    terms.forEach((k, i) => {
      const others = shuffle(terms.filter((_, j) => j !== i)).slice(0, 3).map((x) => x.term.trim());
      const options = shuffle([k.term.trim(), ...others]);
      items.push({ id: `c${i}`, kind: "choice", prompt: k.explanation.trim(), options, answer: options.indexOf(k.term.trim()) });
    });
  }
  notes.questions
    .filter((q) => q.question.trim() && q.answer.trim())
    .forEach((q, i) => items.push({ id: `o${i}`, kind: "open", prompt: q.question.trim(), answer: q.answer.trim() }));
  return shuffle(items);
}

export default function Practice({ notes }: { notes: Notes }) {
  const { t } = useI18n();
  const [mode, setMode] = useState<"cards" | "quiz">("cards");
  const deck = useMemo(() => deckFrom(notes), [notes]);
  const quizCount = useMemo(() => quizFrom(notes).length, [notes]);

  if (deck.length === 0) {
    return (
      <Card>
        <EmptyState icon={Layers} title={t("Nog niets om te oefenen")} description={t("Oefenen werkt met de kernbegrippen en oefenvragen. Voeg er een paar toe of laat ze opnieuw genereren.")} />
      </Card>
    );
  }
  return (
    <div className="space-y-4">
      <Segmented
        size="sm"
        value={mode}
        onChange={setMode}
        options={[
          { value: "cards", label: <span className="inline-flex items-center gap-1.5"><Layers className="size-3.5" /> {t("Flashcards")}</span>, count: deck.length },
          { value: "quiz", label: <span className="inline-flex items-center gap-1.5"><ListChecks className="size-3.5" /> {t("Quiz")}</span>, count: quizCount },
        ]}
      />
      {mode === "cards" ? <Flashcards deck={deck} /> : <Quiz notes={notes} />}
    </div>
  );
}

function Flashcards({ deck }: { deck: Card_[] }) {
  const { t } = useI18n();
  const [filter, setFilter] = useState<"all" | "term" | "question">("all");
  const source = useMemo(() => deck.filter((c) => filter === "all" || c.kind === filter), [deck, filter]);
  const [queue, setQueue] = useState<Card_[]>(source);
  const [known, setKnown] = useState(0);
  const [flipped, setFlipped] = useState(false);
  const [rounds, setRounds] = useState<Record<string, number>>({});

  const restart = (cards = source, mix = false) => {
    setQueue(mix ? shuffle(cards) : cards);
    setKnown(0);
    setFlipped(false);
    setRounds({});
  };
  useEffect(() => restart(source), [source]);

  const card = queue[0];
  const answer = (ok: boolean) => {
    if (!card) return;
    setFlipped(false);
    if (ok) {
      setKnown((k) => k + 1);
      setQueue((q) => q.slice(1));
    } else {
      // Niet gekend: komt een paar kaartjes later terug.
      setRounds((r) => ({ ...r, [card.id]: (r[card.id] ?? 0) + 1 }));
      setQueue((q) => {
        const rest = q.slice(1);
        const at = Math.min(rest.length, 3);
        return [...rest.slice(0, at), card, ...rest.slice(at)];
      });
    }
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement | null;
      if (el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.tagName === "SELECT")) return;
      if (e.key === " ") { e.preventDefault(); setFlipped((f) => !f); }
      else if (flipped && e.key === "ArrowRight") answer(true);
      else if (flipped && e.key === "ArrowLeft") answer(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const total = source.length;
  const hard = Object.values(rounds).filter((n) => n > 0).length;

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <Segmented
          size="sm"
          value={filter}
          onChange={setFilter}
          options={[
            { value: "all", label: t("Alles") },
            { value: "term", label: t("Begrippen"), count: deck.filter((c) => c.kind === "term").length },
            { value: "question", label: t("Vragen"), count: deck.filter((c) => c.kind === "question").length },
          ]}
        />
        <div className="flex items-center gap-2">
          <span className="text-xs text-muted">{t("{known} van {total} gekend", { known, total })}</span>
          <Button size="sm" variant="ghost" onClick={() => restart(source, true)}><Shuffle /> {t("Schudden")}</Button>
        </div>
      </div>
      <div className="h-1 overflow-hidden rounded-full bg-elevated">
        <div className="h-full bg-white transition-all" style={{ width: `${total ? (known / total) * 100 : 0}%` }} />
      </div>

      {card ? (
        <>
          <button
            type="button"
            onClick={() => setFlipped((f) => !f)}
            className={cn(
              "flex min-h-56 w-full flex-col items-center justify-center gap-3 rounded-lg border px-8 py-10 text-center transition-colors",
              flipped ? "border-zinc-500 bg-elevated" : "border-line bg-panel hover:bg-hover",
            )}
          >
            <Badge>{card.kind === "term" ? t("Begrip") : t("Vraag")}{(rounds[card.id] ?? 0) > 0 ? ` · ${t("nog eens")}` : ""}</Badge>
            <div className={cn("max-w-2xl", flipped ? "text-[15px] leading-6 text-zinc-200" : "text-xl font-semibold tracking-tight")}>
              {flipped ? card.back : card.front}
            </div>
            {!flipped && <div className="text-xs text-faint">{t("Klik of druk op spatie om om te draaien")}</div>}
            {flipped && <div className="text-xs text-faint">{card.front}</div>}
          </button>
          <div className="flex items-center justify-center gap-2">
            <Button disabled={!flipped} onClick={() => answer(false)}><X /> {t("Nog niet")} <Kbd>←</Kbd></Button>
            <Button variant="primary" disabled={!flipped} onClick={() => answer(true)}><Check /> {t("Gekend")} <Kbd>→</Kbd></Button>
          </div>
        </>
      ) : (
        <Card>
          <EmptyState
            icon={Trophy}
            title={t("Alle kaartjes gekend")}
            description={hard > 0 ? t("{n} kaartjes had je meer dan één keer nodig. Nog een ronde?", { n: hard }) : t("Alles in één keer juist. Sterk!")}
            action={<Button variant="primary" onClick={() => restart(source, true)}><RotateCcw /> {t("Opnieuw")}</Button>}
          />
        </Card>
      )}
    </div>
  );
}

function Quiz({ notes }: { notes: Notes }) {
  const { t } = useI18n();
  const [items, setItems] = useState<QuizItem[]>(() => quizFrom(notes));
  const [i, setI] = useState(0);
  const [picked, setPicked] = useState<number | null>(null);
  const [typed, setTyped] = useState("");
  const [revealed, setRevealed] = useState(false);
  const [results, setResults] = useState<Record<string, boolean>>({});
  const [full, setFull] = useState(true);

  const restart = (only?: QuizItem[]) => {
    setFull(!only);
    setItems(only ?? quizFrom(notes));
    setI(0);
    setPicked(null);
    setTyped("");
    setRevealed(false);
    setResults({});
  };
  useEffect(() => restart(), [notes]);
  // Alles juist bij de eerste poging (een volledige quiz): even feest.
  useEffect(() => {
    if (full && items.length > 0 && i >= items.length && items.every((q) => results[q.id] === true)) egg({ kind: "confetti" });
  }, [i]);

  if (items.length === 0) {
    return <Card><EmptyState icon={ListChecks} title={t("Te weinig voor een quiz")} description={t("Een quiz heeft minstens 3 begrippen of 1 oefenvraag nodig.")} /></Card>;
  }

  const done = i >= items.length;
  const score = Object.values(results).filter(Boolean).length;
  if (done) {
    const wrong = items.filter((q) => results[q.id] === false);
    return (
      <Card>
        <EmptyState
          icon={Trophy}
          title={t("Score: {score} van {total}", { score, total: items.length })}
          description={wrong.length ? t("{n} fout. Herhaal alleen die, of begin opnieuw.", { n: wrong.length }) : t("Alles juist. Sterk!")}
          action={
            <div className="flex gap-2">
              {wrong.length > 0 && <Button onClick={() => restart(wrong)}><RotateCcw /> {t("Fouten herhalen")}</Button>}
              <Button variant="primary" onClick={() => restart()}><Shuffle /> {t("Nieuwe quiz")}</Button>
            </div>
          }
        />
      </Card>
    );
  }

  const q = items[i];
  const next = (ok: boolean) => {
    setResults((r) => ({ ...r, [q.id]: ok }));
    setI((x) => x + 1);
    setPicked(null);
    setTyped("");
    setRevealed(false);
  };

  return (
    <Card>
      <div className="flex items-center justify-between border-b border-line px-4 py-2.5 text-xs text-muted">
        <span>{t("Vraag {n} van {total}", { n: i + 1, total: items.length })}</span>
        <span className="inline-flex items-center gap-1"><CircleCheck className="size-3.5" /> {score}</span>
      </div>
      <div className="space-y-4 p-5">
        {q.kind === "choice" ? (
          <>
            <div>
              <div className="mb-1 text-xs text-faint">{t("Welk begrip hoort bij deze uitleg?")}</div>
              <div className="text-[15px] leading-6">{q.prompt}</div>
            </div>
            <div className="grid gap-2 sm:grid-cols-2">
              {q.options.map((o, k) => {
                const state = picked === null ? "idle" : k === q.answer ? "right" : k === picked ? "wrong" : "idle";
                return (
                  <button
                    key={k}
                    type="button"
                    disabled={picked !== null}
                    onClick={() => setPicked(k)}
                    className={cn(
                      "rounded-md border px-3 py-2.5 text-start text-[13px] transition-colors",
                      state === "right" ? "border-emerald-700 bg-emerald-950/40 text-emerald-300"
                        : state === "wrong" ? "border-red-800 bg-red-950/40 text-red-300"
                        : "border-line hover:bg-hover disabled:opacity-60",
                    )}
                  >
                    <span className="me-2 font-mono text-[11px] text-faint">{String.fromCharCode(65 + k)}</span>{o}
                  </button>
                );
              })}
            </div>
            {picked !== null && (
              <div className="flex items-center justify-between">
                <span className={cn("text-[13px] font-medium", picked === q.answer ? "text-emerald-400" : "text-red-400")}>
                  {picked === q.answer ? t("Juist!") : t("Fout. Het juiste antwoord is {answer}.", { answer: q.options[q.answer] })}
                </span>
                <Button variant="primary" onClick={() => next(picked === q.answer)}>{t("Volgende")}</Button>
              </div>
            )}
          </>
        ) : (
          <>
            <div className="text-[15px] font-medium leading-6">{q.prompt}</div>
            <Textarea rows={3} value={typed} disabled={revealed} placeholder={t("Typ je antwoord (optioneel) en bekijk dan het juiste antwoord.")} onChange={(e) => setTyped(e.target.value)} />
            {!revealed ? (
              <div className="flex justify-end"><Button variant="primary" onClick={() => setRevealed(true)}>{t("Toon antwoord")}</Button></div>
            ) : (
              <>
                <div className="rounded-md border border-line bg-elevated px-3 py-2.5 text-[13px] leading-6 text-zinc-200">
                  <div className="mb-0.5 text-xs text-faint">{t("Antwoord")}</div>
                  {q.answer}
                </div>
                <div className="flex items-center justify-between gap-2">
                  <span className="text-xs text-muted">{t("Had je het juist?")}</span>
                  <div className="flex gap-2">
                    <Button onClick={() => next(false)}><X /> {t("Fout")}</Button>
                    <Button variant="primary" onClick={() => next(true)}><Check /> {t("Juist")}</Button>
                  </div>
                </div>
              </>
            )}
          </>
        )}
      </div>
    </Card>
  );
}
