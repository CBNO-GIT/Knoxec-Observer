import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { ArrowLeft, ArrowRight, Sparkles, X } from "lucide-react";
import { useI18n } from "../i18n";
import { cap, low, practices } from "../roles";
import { cn } from "../lib/cn";
import { Button } from "./ui";

interface Step {
  /** Waarde van data-tour op het element dat oplicht. Zonder target staat de kaart in het midden. */
  target?: string;
  title: string;
  body: string;
}

interface Box { top: number; left: number; width: number; height: number }

const PAD = 6;
const CARD_W = 340;

/** Rondleiding voor nieuwe gebruikers: licht de belangrijkste plekken één voor één op. */
export default function Tour({ name, mac, onDone }: { name: string; mac: boolean; onDone: () => void }) {
  const { t, r, role, lang } = useI18n();
  const first = name.trim().split(/\s+/)[0] ?? "";
  const steps: Step[] = [
    {
      title: first ? t("Welkom, {name}!", { name: first }) : t("Welkom!"),
      body: t("Even rondkijken? In een halve minuut zie je waar alles staat. Je kunt altijd overslaan."),
    },
    { target: "nav-home", title: r.newItem, body: t("Hier begin je: sleep een opname of video in het venster of kies een bestand. Observer schrijft alles uit en maakt er {result} van.", { result: r.output.toLowerCase() }) },
    { target: "nav-live", title: t("Live opnemen"), body: t("Neem rechtstreeks op. De tekst verschijnt terwijl er gesproken wordt en je kunt belangrijke momenten markeren.") },
    { target: "nav-library", title: t("Bibliotheek"), body: practices(role) ? t("Al je {items} op één plek. Open er een om na te kijken, te oefenen met kaartjes en een quiz, te exporteren of te delen.", { items: r.items }) : t("Al je {items} op één plek. Open er een om na te kijken, te exporteren of te delen.", { items: r.items }) },
    { target: "nav-receive", title: t("Ontvangen"), body: t("Deelt iemand iets met je via Observer? Klik hier en typ de code die je krijgt.") },
    { target: "nav-ask", title: t("Vragen stellen"), body: t("Stel een vraag over al je {items} tegelijk. Het antwoord zegt uit welke {item} het komt en op welk moment.", { items: r.items, item: r.item }) },
    practices(role)
      ? { target: "nav-subjects", title: cap(r.groups), body: t("Alles per {group} gebundeld, met een {guide} en een proefexamen.", { group: r.group, guide: low(r.guide, lang) }) }
      : { target: "nav-subjects", title: cap(r.groups), body: t("Alles per {group} gebundeld in een dossier, met een overzicht en een begrippenlijst.", { group: r.group }) },
    ...(practices(role) ? [{ target: "nav-repeat", title: t("Herhalen"), body: t("Elke dag de kaartjes die je bijna vergeet. Zo onthoud je meer in minder tijd.") }] : []),
    { target: "search", title: t("Zoeken"), body: t("Zoek in titels, notities, transcripten en je eigen notities. Sneltoets: {key}.", { key: `${mac ? "⌘" : "Ctrl"} J` }) },
    { target: "nav-settings", title: t("Instellingen"), body: t("Taal, rol, {calendar}, koppelingen en toegankelijkheid. Hier start je deze rondleiding ook opnieuw.", { calendar: low(r.calendar, lang) }) },
    { title: t("Klaar!"), body: t("Alles wat je opneemt, blijft op je eigen computer. Veel succes!") },
  ];

  const [i, setI] = useState(0);
  const [box, setBox] = useState<Box | null>(null);
  const [vw, setVw] = useState({ w: window.innerWidth, h: window.innerHeight });
  const next = useRef<HTMLButtonElement>(null);
  const step = steps[i];
  const last = i === steps.length - 1;

  const measure = useCallback(() => {
    setVw({ w: window.innerWidth, h: window.innerHeight });
    const el = step.target ? document.querySelector<HTMLElement>(`[data-tour="${step.target}"]`) : null;
    if (!el) return setBox(null);
    const b = el.getBoundingClientRect();
    setBox({ top: b.top - PAD, left: b.left - PAD, width: b.width + PAD * 2, height: b.height + PAD * 2 });
  }, [step.target]);

  useLayoutEffect(() => { measure(); }, [measure]);
  useEffect(() => {
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, [measure]);
  useEffect(() => { next.current?.focus(); }, [i]);

  const go = (d: number) => {
    const n = i + d;
    if (n >= steps.length) onDone();
    else if (n >= 0) setI(n);
  };

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") { e.preventDefault(); onDone(); }
      else if (e.key === "ArrowRight") { e.preventDefault(); go(1); }
      else if (e.key === "ArrowLeft") { e.preventDefault(); go(-1); }
    };
    window.addEventListener("keydown", key, true);
    return () => window.removeEventListener("keydown", key, true);
  });

  // Kaart naast een item in de zijbalk (rechts ervan, of links bij Arabisch), onder de zoekbalk, of in het midden.
  let card: React.CSSProperties;
  const sideTop = box ? Math.min(Math.max(12, box.top + box.height / 2 - 70), vw.h - 230) : 0;
  if (!box) card = { left: (vw.w - CARD_W) / 2, top: vw.h / 2 - 110 };
  else if (step.target?.startsWith("nav-") && box.left < vw.w / 2) card = { left: box.left + box.width + 16, top: sideTop };
  else if (step.target?.startsWith("nav-")) card = { left: Math.max(12, box.left - 16 - CARD_W), top: sideTop };
  else card = { left: Math.min(Math.max(12, box.left + box.width - CARD_W), vw.w - CARD_W - 12), top: box.top + box.height + 14 };

  // Zonder element krimpt het licht naar het midden, zodat het vloeiend naar de volgende stap beweegt.
  const hole = box ?? { top: vw.h / 2, left: vw.w / 2, width: 0, height: 0 };

  return (
    <div className="fixed inset-0 z-[60]" role="dialog" aria-modal="true" aria-labelledby="tour-title" aria-describedby="tour-body">
      {/* Klikken naast de kaart doet niets: zo klik je niet per ongeluk iets aan tijdens de rondleiding. */}
      <div className="absolute inset-0" onMouseDown={(e) => e.preventDefault()} />
      <div
        aria-hidden="true"
        className="tour-hole pointer-events-none absolute rounded-lg ring-1 ring-white/40"
        style={{ ...hole, boxShadow: "0 0 0 9999px rgba(0, 0, 0, .68)" }}
      />
      <div
        className="tour-card absolute rounded-xl border border-line bg-panel p-4 shadow-2xl shadow-black/60"
        style={{ ...card, width: CARD_W }}
        key={i}
      >
        <div className="mb-3 flex h-5 items-center gap-2">
          <div className="flex gap-1" role="img" aria-label={t("Stap {n} van {total}", { n: i + 1, total: steps.length })}>
            {steps.map((_, k) => (
              <span key={k} className={cn("h-1.5 rounded-full transition-all", k === i ? "w-4 bg-white" : k < i ? "w-1.5 bg-muted" : "w-1.5 bg-line")} />
            ))}
          </div>
          {!last && (
            <button type="button" className="-me-1 ms-auto rounded p-1 text-faint hover:bg-hover hover:text-white" title={t("Overslaan")} aria-label={t("Overslaan")} onClick={onDone}>
              <X className="size-4" />
            </button>
          )}
        </div>
        <div className="mb-1.5 flex items-center gap-2">
          {(i === 0 || last) && <Sparkles className="size-4 shrink-0 text-white" />}
          <h2 id="tour-title" className="flex-1 text-[14px] font-semibold tracking-tight text-white">{step.title}</h2>
        </div>
        <p id="tour-body" className="text-[13px] leading-relaxed text-muted" aria-live="polite">{step.body}</p>
        <div className="mt-4 flex items-center gap-2">
          <div className="ms-auto flex gap-1.5">
            {i === 0 ? (
              <Button size="sm" variant="ghost" onClick={onDone}>{t("Overslaan")}</Button>
            ) : (
              <Button size="sm" variant="ghost" onClick={() => go(-1)}><ArrowLeft /> {t("Vorige")}</Button>
            )}
            <Button ref={next} size="sm" variant="primary" onClick={() => go(1)}>
              {i === 0 ? t("Rondleiding starten") : last ? t("Aan de slag") : t("Volgende")} {!last && <ArrowRight />}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
