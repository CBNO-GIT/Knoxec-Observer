import { useEffect, useMemo, useRef, useState } from "react";
import { AArrowDown, AArrowUp, Pause, Play, Square, Volume2 } from "lucide-react";
import { useI18n } from "../i18n";
import { cn } from "../lib/cn";
import type { Notes, Prefs, ReadingFont, ReadingPrefs } from "../types";
import { Alert, Button, Card, Segmented, Select } from "./ui";

type Block = { kind: "h1" | "h2" | "p" | "li" | "term"; text: string; label?: string };

const FONT: Record<ReadingFont, string> = {
  default: "var(--font-sans)",
  atkinson: '"Atkinson Hyperlegible", var(--font-sans)',
  dyslexic: '"OpenDyslexic", var(--font-sans)',
};
const TINT: Record<ReadingPrefs["tint"], { bg: string; fg: string } | null> = {
  none: null,
  cream: { bg: "#f6efdc", fg: "#2b2620" },
  blue: { bg: "#dde8f3", fg: "#1d2733" },
  green: { bg: "#e2efdc", fg: "#1f2a1c" },
};

/** De leerstof als blokken tekst: één blok = één stuk dat voorgelezen wordt. */
export function blocksFrom(n: Notes, h: { summary: string; terms: string; questions: string; answer: string; own: string; decisions: string; actions: string; unclear: string }): Block[] {
  const out: Block[] = [];
  const push = (kind: Block["kind"], text: string, label?: string) => { if (text.trim()) out.push({ kind, text: text.trim(), label }); };
  push("h1", n.title);
  if (n.summary.trim()) { push("h2", h.summary); n.summary.split(/\n\s*\n/).forEach((p) => push("p", p.replace(/\s+/g, " "))); }
  if ((n.decisions ?? []).some((d) => d.trim())) { push("h2", h.decisions); n.decisions!.forEach((d) => push("li", d)); }
  if ((n.action_items ?? []).some((a) => a.task.trim())) {
    push("h2", h.actions);
    n.action_items!.forEach((a) => push("li", [a.task, a.owner, a.deadline].filter((x) => x.trim()).join(" · ")));
  }
  if (n.key_terms.length) { push("h2", h.terms); n.key_terms.forEach((k) => push("term", k.explanation, k.term)); }
  for (const s of n.sections) {
    push("h2", s.heading);
    let para: string[] = [];
    const flush = () => { if (para.length) push("p", para.join(" ")); para = []; };
    for (const line of s.content.split("\n")) {
      const l = line.trim();
      const m = l.match(/^[-*•]\s+(.*)$/);
      if (m) { flush(); push("li", m[1]); }
      else if (!l) flush();
      else para.push(l.replace(/\*\*/g, ""));
    }
    flush();
  }
  if ((n.own_notes ?? []).some((o) => o.text.trim())) { push("h2", h.own); n.own_notes!.forEach((o) => push("li", o.text)); }
  if (n.questions.length) { push("h2", h.questions); n.questions.forEach((q, i) => { push("p", `${i + 1}. ${q.question}`); push("p", q.answer, h.answer); }); }
  if (n.unclear.some((u) => u.trim())) { push("h2", h.unclear); n.unclear.forEach((u) => push("li", u)); }
  return out;
}

const synth = typeof window !== "undefined" && "speechSynthesis" in window ? window.speechSynthesis : null;

/** Alleen stemmen die op deze computer staan: online stemmen sturen je tekst naar een server. */
function useLocalVoices(): SpeechSynthesisVoice[] {
  const [voices, setVoices] = useState<SpeechSynthesisVoice[]>([]);
  useEffect(() => {
    if (!synth) return;
    const load = () => setVoices(synth.getVoices().filter((v) => v.localService));
    load();
    synth.addEventListener("voiceschanged", load);
    return () => synth.removeEventListener("voiceschanged", load);
  }, []);
  return voices;
}

export default function ReadingView({ notes, prefs, setPrefs, headings, langCode }: {
  notes: Notes;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  headings: Parameters<typeof blocksFrom>[1];
  /** Taal van de tekst, bv. "nl" (voor de stemkeuze). */
  langCode: string;
}) {
  const { t } = useI18n();
  const rp = prefs.reading;
  const set = (p: Partial<ReadingPrefs>) => setPrefs({ ...prefs, reading: { ...rp, ...p } });
  const hkey = JSON.stringify(headings);
  const blocks = useMemo(() => blocksFrom(notes, headings), [notes, hkey]);
  const voices = useLocalVoices();
  const [current, setCurrent] = useState<number | null>(null);
  const [paused, setPaused] = useState(false);
  const refs = useRef<(HTMLElement | null)[]>([]);
  const run = useRef(0);

  const matching = voices.filter((v) => v.lang.toLowerCase().startsWith(langCode));
  const voice = voices.find((v) => v.voiceURI === rp.voice) ?? matching[0] ?? voices[0];

  useEffect(() => () => { run.current++; synth?.cancel(); }, []);
  useEffect(() => { if (current !== null) refs.current[current]?.scrollIntoView({ block: "center", behavior: "smooth" }); }, [current]);

  const speakFrom = (i: number) => {
    if (!synth || !voice) return;
    const id = ++run.current;
    synth.cancel();
    setPaused(false);
    const next = (k: number) => {
      if (id !== run.current) return;
      if (k >= blocks.length) { setCurrent(null); return; }
      setCurrent(k);
      const b = blocks[k];
      const u = new SpeechSynthesisUtterance(b.kind === "term" && b.label ? `${b.label}. ${b.text}` : b.text);
      u.voice = voice;
      u.lang = voice.lang;
      u.rate = rp.rate;
      u.onend = () => next(k + 1);
      u.onerror = () => { if (id === run.current) setCurrent(null); };
      synth.speak(u);
    };
    next(i);
  };
  const stop = () => { run.current++; synth?.cancel(); setCurrent(null); setPaused(false); };
  const togglePause = () => {
    if (!synth) return;
    if (paused) { synth.resume(); setPaused(false); } else { synth.pause(); setPaused(true); }
  };

  const tint = TINT[rp.tint];
  const style: React.CSSProperties = {
    fontFamily: FONT[rp.font],
    fontSize: rp.size,
    lineHeight: rp.wide ? 1.9 : 1.6,
    letterSpacing: rp.wide ? "0.025em" : undefined,
    wordSpacing: rp.wide ? "0.16em" : undefined,
    background: tint?.bg,
    color: tint?.fg,
  };

  return (
    <div className="space-y-3">
      <Card className="flex flex-wrap items-center gap-2 px-3 py-2">
        <Select className="h-7 w-44 text-xs" value={rp.font} onChange={(e) => set({ font: e.target.value as ReadingFont })}>
          <option value="default">{t("Standaard lettertype")}</option>
          <option value="atkinson">Atkinson Hyperlegible</option>
          <option value="dyslexic">OpenDyslexic</option>
        </Select>
        <Button size="icon" variant="ghost" className="size-7" title={t("Kleiner")} onClick={() => set({ size: Math.max(13, rp.size - 1) })}><AArrowDown /></Button>
        <span className="w-8 text-center font-mono text-xs text-muted">{rp.size}</span>
        <Button size="icon" variant="ghost" className="size-7" title={t("Groter")} onClick={() => set({ size: Math.min(30, rp.size + 1) })}><AArrowUp /></Button>
        <label className="flex items-center gap-1.5 text-xs text-muted"><input type="checkbox" className="size-3.5 accent-white" checked={rp.wide} onChange={(e) => set({ wide: e.target.checked })} /> {t("Ruime spatiëring")}</label>
        <Segmented<ReadingPrefs["tint"]>
          size="sm"
          value={rp.tint}
          onChange={(v) => set({ tint: v })}
          options={[
            { value: "none", label: t("Donker") },
            { value: "cream", label: t("Crème") },
            { value: "blue", label: t("Blauw") },
            { value: "green", label: t("Groen") },
          ]}
        />
        <div className="ms-auto flex items-center gap-1.5">
          {synth && voices.length > 0 && (
            <>
              <Select className="h-7 w-40 text-xs" value={voice?.voiceURI ?? ""} onChange={(e) => set({ voice: e.target.value })} title={t("Stem")}>
                {[...matching, ...voices.filter((v) => !matching.includes(v))].map((v) => <option key={v.voiceURI} value={v.voiceURI}>{v.name}</option>)}
              </Select>
              <Select className="h-7 w-20 text-xs" value={String(rp.rate)} onChange={(e) => set({ rate: Number(e.target.value) })} title={t("Snelheid")}>
                {[0.7, 0.85, 1, 1.15, 1.3, 1.5].map((r) => <option key={r} value={r}>{r}×</option>)}
              </Select>
              {current === null ? (
                <Button size="sm" variant="primary" onClick={() => speakFrom(0)}><Volume2 /> {t("Voorlezen")}</Button>
              ) : (
                <>
                  <Button size="sm" onClick={togglePause}>{paused ? <Play /> : <Pause />} {paused ? t("Verder") : t("Pauze")}</Button>
                  <Button size="sm" onClick={stop}><Square className="fill-current" /> {t("Stop")}</Button>
                </>
              )}
            </>
          )}
        </div>
      </Card>
      {(!synth || voices.length === 0) && (
        <Alert>
          {!synth
            ? t("Voorlezen wordt op dit systeem niet ondersteund.")
            : t("Geen stem gevonden op deze computer. Windows: Instellingen → Tijd en taal → Spraak → Stemmen toevoegen. Mac: Systeeminstellingen → Toegankelijkheid → Gesproken materiaal → Systeemstem.")}
        </Alert>
      )}
      <article className={cn("mx-auto max-w-[68ch] rounded-lg border border-line px-8 py-7", !tint && "bg-panel text-zinc-100")} style={style}>
        {blocks.map((b, i) => {
          const active = current === i;
          const cls = cn("rounded transition-colors", active && (tint ? "bg-yellow-300/70" : "bg-amber-400/20 outline outline-1 outline-amber-400/40"), synth && voice && "cursor-pointer");
          const onClick = synth && voice ? () => speakFrom(i) : undefined;
          const ref = (el: HTMLElement | null) => { refs.current[i] = el; };
          if (b.kind === "h1") return <h1 key={i} ref={ref} onClick={onClick} className={cn(cls, "mb-4 text-[1.6em] font-bold leading-tight")}>{b.text}</h1>;
          if (b.kind === "h2") return <h2 key={i} ref={ref} onClick={onClick} className={cn(cls, "mb-2 mt-6 text-[1.2em] font-bold")}>{b.text}</h2>;
          if (b.kind === "li") return <p key={i} ref={ref} onClick={onClick} className={cn(cls, "mb-1.5 ps-5 -indent-4")}>•&nbsp; {b.text}</p>;
          if (b.kind === "term") return <p key={i} ref={ref} onClick={onClick} className={cn(cls, "mb-2")}><strong>{b.label}</strong>: {b.text}</p>;
          return <p key={i} ref={ref} onClick={onClick} className={cn(cls, "mb-3")}>{b.label && <span className="me-1 font-semibold opacity-70">{b.label}:</span>}{b.text}</p>;
        })}
      </article>
      <p className="text-center text-xs text-faint">{t("Klik op een zin om vanaf daar voor te lezen. Alleen stemmen op je computer worden gebruikt: de tekst verlaat je computer niet.")}</p>
    </div>
  );
}
