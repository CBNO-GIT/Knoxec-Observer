// Vertalingen. Nederlands is de brontaal: t("Nederlandse tekst") geeft in het Engels de
// vertaling uit i18n-en.ts terug. Variabelen: t("{n} zinnen", { n: 3 }).
// Rolafhankelijke woorden (les/vergadering, Leerstof/Notulen …) komen uit roles.ts via `r`.
import { createContext, useContext, type ReactNode } from "react";
import AR from "./i18n-ar";
import DE from "./i18n-de";
import EN from "./i18n-en";
import FR from "./i18n-fr";
import { roleOf, type Role } from "./roles";
import type { AppLang } from "./types";

type Vars = Record<string, string | number>;

export interface I18n {
  lang: AppLang;
  locale: string;
  /** "rtl" voor Arabisch. */
  dir: "ltr" | "rtl";
  t: (text: string, vars?: Vars) => string;
  role: Role;
  r: Role["words"]["nl"];
}

const DICTS: Partial<Record<AppLang, Record<string, string>>> = { en: EN, fr: FR, de: DE, ar: AR };
// Arabisch met westerse cijfers, zoals in de rest van de app (tijden, aantallen).
const LOCALES: Record<AppLang, string> = { nl: "nl-BE", en: "en-GB", fr: "fr-BE", de: "de-DE", ar: "ar-u-nu-latn" };

/** Talen in hun eigen naam, voor de keuzelijsten. */
export const APP_LANGS: { id: AppLang; name: string }[] = [
  { id: "nl", name: "Nederlands" },
  { id: "en", name: "English" },
  { id: "fr", name: "Français" },
  { id: "de", name: "Deutsch" },
  { id: "ar", name: "العربية" },
];

const fill = (s: string, vars?: Vars) =>
  vars ? Object.entries(vars).reduce((acc, [k, v]) => acc.split(`{${k}}`).join(String(v)), s) : s;

export function makeI18n(lang: AppLang, roleId: string): I18n {
  const role = roleOf(roleId);
  const dict = DICTS[lang];
  // In het Duits blijven zelfstandige naamwoorden met een hoofdletter, ook als de code er kleine letters van maakte.
  const words = role.words[lang];
  const keepCase = lang === "de" ? new Map([[words.output.toLowerCase(), words.output]]) : null;
  const t = (text: string, vars?: Vars) => {
    if (keepCase && vars) vars = Object.fromEntries(Object.entries(vars).map(([k, v]) => [k, typeof v === "string" ? keepCase.get(v) ?? v : v]));
    // Een woord uit roles.ts midden in een Engelse of Franse zin: kleine letter (Writing study notes).
    if ((lang === "en" || lang === "fr") && vars) vars = Object.fromEntries(Object.entries(vars).map(([k, v]) => [k, k === "output" && typeof v === "string" ? v.toLowerCase() : v]));
    if (dict && text) {
      // Ontbreekt een vertaling, dan eerst Engels (voor wie geen Nederlands leest), anders de brontekst.
      const tr = dict[text] ?? (lang !== "en" ? EN[text] : undefined);
      if (dict[text] === undefined && import.meta.env.DEV) console.warn(`[i18n] ontbreekt in ${lang.toUpperCase()}: ${text}`);
      return fill(tr ?? text, vars);
    }
    return fill(text, vars);
  };
  return { lang, locale: LOCALES[lang], dir: lang === "ar" ? "rtl" : "ltr", t, role, r: role.words[lang] };
}

const Ctx = createContext<I18n>(makeI18n("nl", "student"));

/** Vertaalfunctie buiten React (bv. voor foutmeldingen uit Rust in api.errText). */
export let translate: (text: string) => string = (s) => s;

export const I18nProvider = ({ value, children }: { value: I18n; children: ReactNode }) => {
  translate = (s: string) => value.t(s);
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
};

export const useI18n = () => useContext(Ctx);

/** Taal van het besturingssysteem als voorselectie. */
export const systemLang = (): AppLang => {
  const l = navigator.language?.toLowerCase() ?? "";
  return (APP_LANGS.find((x) => l.startsWith(x.id))?.id ?? "en") as AppLang;
};
