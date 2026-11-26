import { useState } from "react";
import { ArrowLeft, ArrowRight, Check } from "lucide-react";
import logo from "../assets/logo.png";
import { BRAND } from "../brand";
import { useI18n } from "../i18n";
import { cn } from "../lib/cn";
import { ROLES } from "../roles";
import type { AppLang, Prefs } from "../types";
import { Button } from "../components/ui";

interface Props {
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  onDone: (p: Prefs) => void;
}

const LANG_OPTIONS: { id: AppLang; name: string; hint: string }[] = [
  { id: "nl", name: "Nederlands", hint: "De app in het Nederlands" },
  { id: "en", name: "English", hint: "The app in English" },
  { id: "fr", name: "Français", hint: "L'application en français" },
  { id: "de", name: "Deutsch", hint: "Die App auf Deutsch" },
  { id: "ar", name: "العربية", hint: "التطبيق باللغة العربية" },
];

/** Alleen de allereerste keer dat Observer op deze computer opent. */
export default function Onboarding({ prefs, setPrefs, onDone }: Props) {
  const { t, lang } = useI18n();
  const [step, setStep] = useState<0 | 1>(0);

  return (
    <div className="flex min-h-full items-center justify-center px-6 py-10">
      <div className="w-full max-w-3xl">
        <div className="mb-8 flex items-center gap-3">
          <img src={logo} alt="" className="size-10 rounded-lg ring-1 ring-line" />
          <div>
            <div className="text-[15px] font-semibold tracking-tight">{t("Welkom bij {name}", { name: BRAND.name })}</div>
            <div className="text-xs text-muted">{t("Nog twee korte vragen, daarna kun je beginnen.")}</div>
          </div>
          <div className="ms-auto flex items-center gap-1.5">
            {[0, 1].map((i) => (
              <span key={i} className={cn("h-1.5 rounded-full transition-all", i === step ? "w-6 bg-white" : "w-1.5 bg-line")} />
            ))}
          </div>
        </div>

        {step === 0 && (
          <section>
            <h1 className="text-xl font-semibold tracking-tight">{t("In welke taal wil je de app gebruiken?")}</h1>
            <p className="mb-5 text-[13px] text-muted">{t("Je kunt dit later altijd wijzigen in Instellingen.")}</p>
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {LANG_OPTIONS.map((o) => (
                <button
                  key={o.id}
                  onClick={() => setPrefs({ ...prefs, appLang: o.id })}
                  className={cn(
                    "flex items-center justify-between rounded-lg border px-4 py-4 text-start transition-colors",
                    lang === o.id ? "border-white bg-elevated" : "border-line bg-panel hover:bg-hover",
                  )}
                >
                  <div>
                    <div className="text-[15px] font-medium" lang={o.id}>{o.name}</div>
                    <div className="text-xs text-muted" lang={o.id} dir={o.id === "ar" ? "rtl" : "ltr"}>{o.hint}</div>
                  </div>
                  {lang === o.id && <Check className="size-4" />}
                </button>
              ))}
            </div>
          </section>
        )}

        {step === 1 && (
          <section>
            <h1 className="text-xl font-semibold tracking-tight">{t("Waarvoor ga je {name} gebruiken?", { name: BRAND.name })}</h1>
            <p className="mb-5 text-[13px] text-muted">{t("Zo krijg je de juiste output. Je kunt dit later wijzigen in Instellingen.")}</p>
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {ROLES.map((role) => {
                const w = role.words[lang];
                const active = prefs.role === role.id;
                const Icon = role.icon;
                return (
                  <button
                    key={role.id}
                    onClick={() => setPrefs({ ...prefs, role: role.id })}
                    className={cn(
                      "flex flex-col gap-2 rounded-lg border p-4 text-start transition-colors",
                      active ? "border-white bg-elevated" : "border-line bg-panel hover:bg-hover",
                    )}
                  >
                    <div className="flex items-center justify-between">
                      <div className="flex size-8 items-center justify-center rounded-md border border-line bg-canvas">
                        <Icon className="size-4" strokeWidth={1.75} />
                      </div>
                      {active && <Check className="size-4" />}
                    </div>
                    <div className="text-[14px] font-medium">{w.label}</div>
                    <div className="text-xs text-muted">{w.description}</div>
                    <div className="mt-auto pt-1 text-[11px] text-faint">{t("Resultaat: {output}", { output: w.output })}</div>
                  </button>
                );
              })}
            </div>
          </section>
        )}

        <div className="mt-8 flex items-center justify-between">
          {step === 1 ? (
            <Button variant="ghost" onClick={() => setStep(0)}><ArrowLeft /> {t("Terug")}</Button>
          ) : (
            <span />
          )}
          {step === 0 ? (
            <Button variant="primary" onClick={() => setStep(1)}>{t("Verder")} <ArrowRight /></Button>
          ) : (
            <Button variant="primary" onClick={() => onDone(prefs)}>{t("Aan de slag")} <ArrowRight /></Button>
          )}
        </div>
      </div>
    </div>
  );
}
