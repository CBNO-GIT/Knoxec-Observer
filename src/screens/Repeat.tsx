import { useEffect, useMemo, useState } from "react";
import { CalendarClock, LoaderCircle, Moon, Repeat as RepeatIcon, Sparkles, Trophy } from "lucide-react";
import { api, errText, fmtDateTime, fmtInterval, subjectsOf } from "../api";
import { useI18n } from "../i18n";
import { cn } from "../lib/cn";
import type { Grade, Prefs, QueueCard, ReviewQueue, Screen, Summary } from "../types";
import { Alert, Badge, Button, Card, EmptyState, Kbd, PageHeader, Select } from "../components/ui";

interface Props {
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  items: Summary[];
  go: (s: Screen) => void;
  onChanged: () => void;
}

/** Herhalen over meerdere dagen: elke dag de kaartjes die aan de beurt zijn. */
export default function Repeat({ prefs, items, go, onChanged }: Props) {
  const { t, r, lang, locale } = useI18n();
  const subjects = useMemo(() => subjectsOf(items), [items]);
  const [subject, setSubject] = useState("");
  const [queue, setQueue] = useState<ReviewQueue | null>(null);
  const [cards, setCards] = useState<QueueCard[]>([]);
  const [flipped, setFlipped] = useState(false);
  const [done, setDone] = useState(0);
  const [newDone, setNewDone] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const load = () => {
    setError(null);
    api.reviewQueue(subject || null, prefs.newPerDay).then((q) => { setQueue(q); setCards(q.cards); setFlipped(false); setNewDone(0); }).catch((e) => setError(errText(e)));
  };
  useEffect(load, [subject, prefs.newPerDay]);

  const card = cards[0];

  async function answer(g: Grade) {
    if (!card || busy) return;
    setBusy(true);
    try {
      const next = await api.reviewAnswer(card.id, g);
      setDone((d) => d + 1);
      if (card.is_new) setNewDone((n) => n + 1);
      setFlipped(false);
      setCards((cs) => {
        const rest = cs.slice(1);
        // Vergeten: komt in deze sessie terug, na een paar andere kaartjes.
        if (g === "again") {
          const again: QueueCard = { ...card, is_new: false, state: next, next: card.next };
          const at = Math.min(rest.length, 4);
          return [...rest.slice(0, at), again, ...rest.slice(at)];
        }
        return rest;
      });
      onChanged();
    } catch (e) {
      setError(errText(e));
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement | null;
      if (el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.tagName === "SELECT")) return;
      if (e.key === " ") { e.preventDefault(); setFlipped((f) => !f); return; }
      if (!flipped) return;
      const map: Record<string, Grade> = { "1": "again", "2": "hard", "3": "good", "4": "easy" };
      if (map[e.key]) answer(map[e.key]);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const grades: { g: Grade; label: string; tone: string }[] = [
    { g: "again", label: t("Opnieuw"), tone: "border-red-900/70 text-red-300 hover:bg-red-950/40" },
    { g: "hard", label: t("Moeilijk"), tone: "border-amber-900/70 text-amber-300 hover:bg-amber-950/40" },
    { g: "good", label: t("Goed"), tone: "border-emerald-900/70 text-emerald-300 hover:bg-emerald-950/40" },
    { g: "easy", label: t("Makkelijk"), tone: "border-sky-900/70 text-sky-300 hover:bg-sky-950/40" },
  ];

  return (
    <div>
      <PageHeader
        title={t("Herhalen")}
        description={t("Elke dag een paar minuten. Wat je goed kent, komt steeds later terug; wat je vergeet, komt snel terug.")}
        actions={
          subjects.length > 0 ? (
            <Select className="w-52" value={subject} onChange={(e) => setSubject(e.target.value)}>
              <option value="">{t("Alles tonen")}</option>
              {subjects.map((s) => <option key={s} value={s}>{s}</option>)}
            </Select>
          ) : undefined
        }
      />
      {error && <Alert tone="danger" className="mb-4">{error}</Alert>}
      {/* Tussen 1 en 5 uur 's nachts. */}
      {new Date().getHours() >= 1 && new Date().getHours() < 5 && (
        <Alert icon={Moon} className="mb-4">{t("Het is {time}. Je kaartjes lopen niet weg. Ga slapen.", { time: new Date().toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" }) })}</Alert>
      )}

      {queue && (
        <div className="mb-4 grid grid-cols-2 gap-3 sm:grid-cols-4">
          {[
            { label: t("Nog te doen vandaag"), value: cards.length },
            { label: t("Gedaan"), value: done },
            { label: t("Nieuwe kaartjes over"), value: `${Math.max(0, Math.min(queue.new_left_today, queue.new_available) - newDone)}` },
            { label: t("Goed gekend"), value: `${queue.learned}/${queue.total}` },
          ].map((s) => (
            <Card key={s.label} className="px-4 py-3">
              <div className="text-xs text-muted">{s.label}</div>
              <div className="mt-0.5 font-mono text-lg tabular-nums">{s.value}</div>
            </Card>
          ))}
        </div>
      )}

      {!queue ? (
        <div className="flex items-center gap-2 py-10 text-muted"><LoaderCircle className="size-4 animate-spin" /> {t("Laden…")}</div>
      ) : queue.total === 0 ? (
        <Card>
          <EmptyState
            icon={RepeatIcon}
            title={t("Nog geen kaartjes")}
            description={t("Kaartjes komen uit de kernbegrippen en oefenvragen van je {output}. Maak eerst {output} van een {item}.", { output: r.output.toLowerCase(), item: r.item })}
            action={<Button size="sm" onClick={() => go("home")}>{r.newItem}</Button>}
          />
        </Card>
      ) : !card ? (
        <Card>
          <EmptyState
            icon={Trophy}
            title={done > 0 ? t("Klaar voor vandaag") : t("Niets aan de beurt")}
            description={
              queue.next_due_ms
                ? t("Het volgende kaartje is aan de beurt op {date}.", { date: fmtDateTime(queue.next_due_ms, locale) })
                : t("Alle kaartjes zijn ingepland. Kom morgen terug.")
            }
            action={<Button size="sm" onClick={load}><RepeatIcon /> {t("Opnieuw kijken")}</Button>}
          />
        </Card>
      ) : (
        <div className="space-y-3">
          <button
            type="button"
            onClick={() => setFlipped((f) => !f)}
            className={cn(
              "flex min-h-64 w-full flex-col items-center justify-center gap-3 rounded-lg border px-8 py-10 text-center transition-colors",
              flipped ? "border-zinc-500 bg-elevated" : "border-line bg-panel hover:bg-hover",
            )}
          >
            <div className="flex items-center gap-2">
              {card.is_new ? <Badge tone="solid"><Sparkles className="size-3" /> {t("Nieuw")}</Badge> : <Badge><CalendarClock className="size-3" /> {t("Herhaling")}</Badge>}
              <Badge>{card.kind === "term" ? t("Begrip") : t("Vraag")}</Badge>
            </div>
            <div className={cn("max-w-2xl", flipped ? "text-[15px] leading-6 text-zinc-200" : "text-xl font-semibold tracking-tight")}>{flipped ? card.back : card.front}</div>
            {flipped ? <div className="text-xs text-faint">{card.front}</div> : <div className="text-xs text-faint">{t("Klik of druk op spatie om om te draaien")}</div>}
            <div className="text-[11px] text-faint">{card.subject ? `${card.subject} · ` : ""}{card.item_title}</div>
          </button>
          <div className="grid grid-cols-4 gap-2">
            {grades.map(({ g, label, tone }, i) => (
              <button
                key={g}
                disabled={!flipped || busy}
                onClick={() => answer(g)}
                className={cn("flex flex-col items-center gap-0.5 rounded-md border bg-panel px-3 py-2 text-[13px] font-medium transition-colors disabled:opacity-40", tone)}
              >
                <span className="flex items-center gap-1.5">{label} <Kbd>{i + 1}</Kbd></span>
                <span className="text-[11px] font-normal text-faint">{fmtInterval(card.next[g], lang)}</span>
              </button>
            ))}
          </div>
          <p className="text-center text-xs text-faint">{t("Wees eerlijk: zo plant Observer elk kaartje op het juiste moment in.")}</p>
        </div>
      )}
    </div>
  );
}
