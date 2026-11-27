// Easter eggs: kleine verrassingen. Bewust nergens vermeld in de app of de readme.
import { useEffect, useRef, useState } from "react";
import { BRAND } from "./brand";
import { useI18n } from "./i18n";

export type Egg =
  | { kind: "toast"; text: string }
  | { kind: "fruit" }
  | { kind: "confetti" }
  | { kind: "wink" }
  | { kind: "credits" }
  | { kind: "hacker" };

const EVENT = "observer:egg";
export const egg = (e: Egg) => window.dispatchEvent(new CustomEvent<Egg>(EVENT, { detail: e }));
export const onEgg = (fn: (e: Egg) => void) => {
  const h = (ev: Event) => fn((ev as CustomEvent<Egg>).detail);
  window.addEventListener(EVENT, h);
  return () => window.removeEventListener(EVENT, h);
};

const reduceMotion = () => window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;

/**
 * Woorden in de zoekbalk die met Enter iets verrassends doen. "only": alleen de verrassing.
 * "also": de verrassing én gewoon zoeken (het kan ook een echte zoekvraag zijn, bv. "wachtwoord" in een les
 * cybersecurity). false: geen easter egg. (cutiepromax werkt al tijdens het typen, zie Topbar.)
 */
export function searchEgg(query: string, t: (s: string) => string): "only" | "also" | false {
  const q = query.trim().toLowerCase().replace(/\s+/g, " ").replace(/[?!.]+$/, "");
  const say = (text: string) => egg({ kind: "toast", text });
  if (["fruitboom", "fruit tree"].includes(q)) egg({ kind: "fruit" });
  else if (["hoeveel kost dit", "hoeveel kost observer", "how much does this cost", "how much is this"].includes(q)) say(t("€0,00. Zei ik toch."));
  else if (q === "abdullah") say(t("Abdullah zei dat zo'n app geld zou kosten. Prijs: €0,00."));
  else if (["knoxec", "hackerman"].includes(q)) egg({ kind: "hacker" });
  else if (q === "sudo" || q.startsWith("sudo ")) say(t("Je bent geen root. Maar oké, omdat jij het bent."));
  else if (q.startsWith("rm -rf") || q.startsWith("rm -fr")) say(t("Netjes geprobeerd. Je lessen blijven staan."));
  else if (["wachtwoord", "password", "paswoord", "passwoord"].includes(q)) {
    say(t("Ik ga je echt geen wachtwoord geven. Knoxec zou het niet goedkeuren."));
    return "also";
  } else if (["lui", "lazy"].includes(q)) {
    say(t("Daarom bestaat Observer."));
    return "also";
  } else if (q === "observer") {
    egg({ kind: "wink" });
    return "also";
  } else return false;
  return "only";
}

/** "Dit komt op het examen" en varianten, in de talen van de app. */
const EXAM = [
  /komt (zeker |zeer zeker |echt )?op (het|je) (examen|toets)/i,
  /examenvraag|examenstof|dit moet je (kennen|kunnen|weten)|dat moet je (kennen|kunnen|weten)/i,
  /(will|is going to) be on the (exam|test)|you (need|have) to know this|exam question/i,
  /(sera|tombe(ra)?) à l'examen|question d'examen/i,
  /kommt (sicher )?in der (prüfung|klausur)|prüfungsrelevant/i,
];
export const saysExam = (text: string) => EXAM.some((re) => re.test(text));

/** Feestjes, vallend fruit en de aftiteling. Staat één keer in App. */
export function EggLayer() {
  const { t } = useI18n();
  const [toast, setToast] = useState<string | null>(null);
  const [rain, setRain] = useState<{ id: number; items: string[] } | null>(null);
  const [credits, setCredits] = useState(false);
  const timer = useRef<number | undefined>(undefined);
  const rainTimer = useRef<number | undefined>(undefined);

  useEffect(
    () =>
      onEgg((e) => {
        if (e.kind === "toast") {
          setToast(e.text);
          window.clearTimeout(timer.current);
          timer.current = window.setTimeout(() => setToast(null), 3500);
        } else if (e.kind === "fruit" || e.kind === "confetti") {
          if (reduceMotion()) return;
          const pool = e.kind === "fruit" ? ["🍎", "🍐", "🍊", "🍋", "🍑", "🍒", "🍏"] : ["🎉", "✨", "🎊", "⭐"];
          setRain({ id: Date.now(), items: Array.from({ length: 36 }, (_, i) => pool[i % pool.length]) });
          window.clearTimeout(rainTimer.current);
          rainTimer.current = window.setTimeout(() => setRain(null), 5200);
        } else if (e.kind === "wink") {
          document.documentElement.classList.add("wink");
          window.setTimeout(() => document.documentElement.classList.remove("wink"), 1400);
        } else if (e.kind === "credits") {
          setCredits(true);
        }
      }),
    [],
  );

  useEffect(() => {
    if (!credits) return;
    const close = (e: KeyboardEvent) => { if (e.key === "Escape") setCredits(false); };
    window.addEventListener("keydown", close);
    return () => window.removeEventListener("keydown", close);
  }, [credits]);

  return (
    <>
      {toast && (
        <div role="status" className="fixed bottom-5 end-5 z-[70] max-w-sm rounded-lg border border-line bg-elevated px-4 py-2.5 text-[13px] shadow-2xl shadow-black/50">
          {toast}
        </div>
      )}
      {rain && (
        <div key={rain.id} aria-hidden="true" className="pointer-events-none fixed inset-0 z-[65] overflow-hidden">
          {rain.items.map((f, i) => (
            <span
              key={i}
              className="egg-drop"
              style={{ left: `${(i * 37) % 100}%`, animationDelay: `${(i % 12) * 0.18}s`, animationDuration: `${2.6 + ((i * 7) % 10) / 6}s`, fontSize: `${18 + ((i * 5) % 16)}px` }}
            >
              {f}
            </span>
          ))}
        </div>
      )}
      {credits && (
        <div className="fixed inset-0 z-[80] overflow-hidden bg-black" onClick={() => setCredits(false)} role="dialog" aria-label={t("Aftiteling")}>
          <div className={reduceMotion() ? "egg-credits-static" : "egg-credits"}>
            <div className="text-3xl font-semibold tracking-tight">{BRAND.name}</div>
            <div className="text-sm text-muted">v{BRAND.version}</div>
            <div className="mt-14 text-xs uppercase tracking-widest text-faint">{t("Ontworpen en gebouwd door")}</div>
            <div className="text-xl">{BRAND.author}</div>
            <div className="text-sm text-muted">CBNO · Knoxec</div>
            <div className="mt-12 text-xs uppercase tracking-widest text-faint">{t("Met dank aan")}</div>
            <div className="text-lg">Abdullah</div>
            <div className="text-sm text-muted">{t("die zei dat zo'n app geld zou kosten")}</div>
            <div className="mt-6 text-sm text-muted">{t("de eerste testers")}</div>
            <div className="mt-12 text-xs uppercase tracking-widest text-faint">{t("Gebouwd met")}</div>
            <div className="text-sm text-muted">Whisper · whisper.cpp · Ollama · Qwen3 · Tauri · React · Typst · Tailwind CSS</div>
            <div className="mt-16 text-lg">{t("Iedereen mag eten van de fruitboom.")}</div>
            <div className="mt-24 text-xs text-faint">{t("Klik of druk op Esc om te sluiten")}</div>
          </div>
        </div>
      )}
    </>
  );
}
