import { useEffect, useRef, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { ArrowDown, ArrowUp, Check, Copy, FileDown, FileUp, ImagePlus, LayoutTemplate, Pencil, Plus, Trash2, X } from "lucide-react";
import { api, errText } from "../api";
import { useI18n } from "../i18n";
import { cn } from "../lib/cn";
import type { Prefs, Template } from "../types";
import { Alert, Badge, Button, Card, CardHeader, Input, Label, Segmented, Textarea } from "./ui";

const blank = (): Template => ({
  id: "", name: "", description: "", accent: "#1f3a5f", sans: false, header: "", footer: "", logo: "", hide_logo: false, sections: [], builtin: false,
});

const hex = (a: string) => (a.startsWith("#") ? a : `#${a}`);

/** Sjablonen voor de export: kiezen, maken, bewerken, delen. */
export default function Templates({ prefs, setPrefs }: { prefs: Prefs; setPrefs: (p: Prefs) => void }) {
  const { t } = useI18n();
  const [list, setList] = useState<Template[]>([]);
  const [edit, setEdit] = useState<Template | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);

  const load = () => api.templates().then(setList).catch((e) => setError(errText(e)));
  useEffect(() => { load(); }, []);

  const use = (id: string) => setPrefs({ ...prefs, templateId: id });

  async function saveEdit() {
    if (!edit) return;
    setError(null);
    try {
      const saved = await api.saveTemplate({ ...edit, accent: edit.accent.replace("#", "") });
      setEdit(null);
      await load();
      use(saved.id);
      setMsg(t("Sjabloon ‘{name}’ bewaard en in gebruik.", { name: saved.name }));
    } catch (e) {
      setError(errText(e));
    }
  }

  async function remove(tpl: Template) {
    try {
      await api.deleteTemplate(tpl.id);
      if (prefs.templateId === tpl.id) use("");
      load();
    } catch (e) {
      setError(errText(e));
    }
  }

  async function importFile() {
    setError(null);
    const p = await open({ multiple: false, filters: [{ name: "Observer", extensions: ["json"] }] });
    if (typeof p !== "string") return;
    try {
      const tpl = await api.importTemplate(p);
      await load();
      setMsg(t("Sjabloon ‘{name}’ geïmporteerd.", { name: tpl.name }));
    } catch (e) {
      setError(errText(e));
    }
  }

  async function importWord() {
    setError(null);
    const p = await open({ multiple: false, filters: [{ name: "Word", extensions: ["docx", "dotx"] }] });
    if (typeof p !== "string") return;
    try {
      const tpl = await api.importWordTemplate(p);
      await load();
      setEdit({ ...tpl, accent: hex(tpl.accent) });
      setMsg(t("Huisstijl overgenomen uit Word: kleur, lettertype, kop- en voettekst en logo. Controleer en bewaar."));
    } catch (e) {
      setError(errText(e));
    }
  }

  async function exportFile(tpl: Template) {
    const p = await save({ defaultPath: `${tpl.name.replace(/[\\/:*?"<>|]/g, "")}.observer-sjabloon.json`, filters: [{ name: "Observer", extensions: ["json"] }] });
    if (!p) return;
    try {
      await api.exportTemplate(tpl.id, p);
      setMsg(t("Opgeslagen als {path}", { path: p }));
    } catch (e) {
      setError(errText(e));
    }
  }

  function pickLogo(e: React.ChangeEvent<HTMLInputElement>) {
    const f = e.target.files?.[0];
    e.target.value = "";
    if (!f || !edit) return;
    if (f.size > 400 * 1024) { setError(t("Het logo is te groot (maximaal 400 KB).")); return; }
    const reader = new FileReader();
    reader.onload = () => {
      const data = String(reader.result);
      setEdit({ ...edit, logo: data.slice(data.indexOf(",") + 1), hide_logo: false });
    };
    reader.readAsDataURL(f);
  }

  const active = prefs.templateId;
  const Row = ({ tpl }: { tpl: Template | null }) => {
    const id = tpl?.id ?? "";
    const on = active === id;
    return (
      <div className={cn("flex items-center gap-3 px-4 py-2.5", on && "bg-elevated")}>
        <button onClick={() => use(id)} className={cn("flex size-4 shrink-0 items-center justify-center rounded-full border", on ? "border-white bg-white text-black" : "border-zinc-500")}>{on && <Check className="size-3" />}</button>
        <span className="size-3 shrink-0 rounded-sm" style={{ background: hex(tpl?.accent ?? "1f3a5f") }} />
        <button onClick={() => use(id)} className="min-w-0 flex-1 text-start">
          <div className="flex items-center gap-2 text-[13px] font-medium">
            {tpl ? (tpl.builtin ? t(tpl.name) : tpl.name) : t("Standaard")}
            {tpl?.builtin && <Badge>{t("Ingebouwd")}</Badge>}
            {tpl && tpl.sections.length > 0 && <Badge>{t("{n} secties", { n: tpl.sections.length })}</Badge>}
          </div>
          <div className="truncate text-xs text-muted">{tpl ? (tpl.builtin ? t(tpl.description) : tpl.description || t("Eigen sjabloon")) : t("De secties die bij je rol horen, in de Observer-stijl.")}</div>
        </button>
        {tpl && (
          <div className="flex shrink-0 gap-1">
            {!tpl.builtin && <Button size="icon" variant="ghost" className="size-7" title={t("Bewerken")} onClick={() => setEdit({ ...tpl, accent: hex(tpl.accent) })}><Pencil /></Button>}
            <Button size="icon" variant="ghost" className="size-7" title={t("Dupliceren")} onClick={() => setEdit({ ...tpl, id: "", builtin: false, name: `${tpl.name} (${t("kopie")})`, accent: hex(tpl.accent) })}><Copy /></Button>
            <Button size="icon" variant="ghost" className="size-7" title={t("Exporteren om te delen")} onClick={() => exportFile(tpl)}><FileDown /></Button>
            {!tpl.builtin && <Button size="icon" variant="ghost" className="size-7" title={t("Verwijderen")} onClick={() => remove(tpl)}><Trash2 /></Button>}
          </div>
        )}
      </div>
    );
  };

  return (
    <Card>
      <CardHeader
        icon={LayoutTemplate}
        title={t("Sjablonen")}
        description={t("Bepaal hoe je exports eruitzien (kleur, lettertype, kop- en voettekst, logo) en welke secties het taalmodel maakt.")}
        action={
          <div className="flex gap-2">
            <Button size="sm" onClick={importWord} title={t("Kleur, lettertype, kop- en voettekst en logo uit een Word-document halen")}><FileUp /> {t("Uit Word")}</Button>
            <Button size="sm" onClick={importFile}><FileUp /> {t("Importeren")}</Button>
            <Button size="sm" onClick={() => setEdit(blank())}><Plus /> {t("Nieuw")}</Button>
          </div>
        }
      />
      {(error || msg) && <div className="px-4 pt-3">{error ? <Alert tone="danger">{error}</Alert> : <Alert tone="success">{msg}</Alert>}</div>}
      <div className="divide-y divide-line">
        <Row tpl={null} />
        {list.map((tpl) => <Row key={tpl.id} tpl={tpl} />)}
      </div>

      {edit && (
        <div className="space-y-4 border-t border-line bg-canvas/40 p-4">
          <div className="text-[13px] font-medium">{edit.id ? t("Sjabloon bewerken") : t("Nieuw sjabloon")}</div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div><Label>{t("Naam")}</Label><Input value={edit.name} placeholder={t("bv. Verslag AP Hogeschool")} onChange={(e) => setEdit({ ...edit, name: e.target.value })} /></div>
            <div><Label hint={t("optioneel")}>{t("Beschrijving")}</Label><Input value={edit.description} onChange={(e) => setEdit({ ...edit, description: e.target.value })} /></div>
            <div>
              <Label>{t("Accentkleur")}</Label>
              <div className="flex gap-2">
                <input type="color" value={hex(edit.accent).length === 7 ? hex(edit.accent) : "#1f3a5f"} onChange={(e) => setEdit({ ...edit, accent: e.target.value })} className="h-8 w-10 cursor-pointer rounded border border-line bg-panel" />
                <Input value={edit.accent} onChange={(e) => setEdit({ ...edit, accent: e.target.value })} className="font-mono" />
              </div>
            </div>
            <div>
              <Label>{t("Lettertype")}</Label>
              <Segmented<"serif" | "sans">
                value={edit.sans ? "sans" : "serif"}
                onChange={(v) => setEdit({ ...edit, sans: v === "sans" })}
                options={[{ value: "serif", label: t("Boekletter") }, { value: "sans", label: t("Schreefloos") }]}
              />
            </div>
            <div><Label hint={t("optioneel")}>{t("Koptekst")}</Label><Input value={edit.header} placeholder={t("bv. naam van je school of bedrijf")} onChange={(e) => setEdit({ ...edit, header: e.target.value })} /></div>
            <div><Label hint={t("optioneel")}>{t("Voettekst")}</Label><Input value={edit.footer} placeholder={t("bv. Bachelor Toegepaste Informatica")} onChange={(e) => setEdit({ ...edit, footer: e.target.value })} /></div>
          </div>

          <div>
            <Label hint={t("PNG of JPG, max. 400 KB")}>{t("Logo")}</Label>
            <div className="flex items-center gap-3">
              {edit.logo && !edit.hide_logo ? (
                <img src={`data:image/${edit.logo.startsWith("/9j") ? "jpeg" : "png"};base64,${edit.logo}`} alt="" className="h-10 max-w-40 rounded border border-line bg-white object-contain p-1" />
              ) : (
                <span className="text-xs text-muted">{edit.hide_logo ? t("Geen logo") : t("Observer-logo")}</span>
              )}
              <input ref={fileRef} type="file" accept="image/png,image/jpeg" className="hidden" onChange={pickLogo} />
              <Button size="sm" onClick={() => fileRef.current?.click()}><ImagePlus /> {t("Eigen logo")}</Button>
              {edit.logo && <Button size="sm" variant="ghost" onClick={() => setEdit({ ...edit, logo: "" })}>{t("Observer-logo")}</Button>}
              <label className="ms-auto flex items-center gap-2 text-xs text-muted">
                <input type="checkbox" className="size-3.5 accent-white" checked={edit.hide_logo} onChange={(e) => setEdit({ ...edit, hide_logo: e.target.checked })} /> {t("Geen logo")}
              </label>
            </div>
          </div>

          <div>
            <Label hint={t("leeg = de secties van je rol")}>{t("Secties (inhoud)")}</Label>
            <div className="space-y-2">
              {edit.sections.map((s, i) => (
                <div key={i} className="grid grid-cols-[200px_1fr_auto] items-start gap-2">
                  <Input value={s.heading} placeholder={t("Kop")} onChange={(e) => setEdit({ ...edit, sections: edit.sections.map((x, j) => (j === i ? { ...x, heading: e.target.value } : x)) })} />
                  <Textarea rows={1} className="min-h-8" value={s.instruction} placeholder={t("Wat moet hierin komen? (optioneel)")} onChange={(e) => setEdit({ ...edit, sections: edit.sections.map((x, j) => (j === i ? { ...x, instruction: e.target.value } : x)) })} />
                  <div className="flex">
                    <Button size="icon" variant="ghost" className="size-8" disabled={i === 0} title={t("Omhoog")} onClick={() => { const a = [...edit.sections]; [a[i - 1], a[i]] = [a[i], a[i - 1]]; setEdit({ ...edit, sections: a }); }}><ArrowUp /></Button>
                    <Button size="icon" variant="ghost" className="size-8" disabled={i === edit.sections.length - 1} title={t("Omlaag")} onClick={() => { const a = [...edit.sections]; [a[i + 1], a[i]] = [a[i], a[i + 1]]; setEdit({ ...edit, sections: a }); }}><ArrowDown /></Button>
                    <Button size="icon" variant="ghost" className="size-8" title={t("Verwijderen")} onClick={() => setEdit({ ...edit, sections: edit.sections.filter((_, j) => j !== i) })}><X /></Button>
                  </div>
                </div>
              ))}
              <Button size="sm" onClick={() => setEdit({ ...edit, sections: [...edit.sections, { heading: "", instruction: "" }] })}><Plus /> {t("Sectie")}</Button>
            </div>
          </div>

          <TemplatePreview tpl={edit} />

          <div className="flex justify-end gap-2">
            <Button onClick={() => { setEdit(null); setError(null); }}>{t("Annuleren")}</Button>
            <Button variant="primary" disabled={!edit.name.trim()} onClick={saveEdit}><Check /> {t("Bewaren en gebruiken")}</Button>
          </div>
        </div>
      )}
    </Card>
  );
}

/** Voorbeeld van een pagina met dit sjabloon (benadering van de PDF). */
export function TemplatePreview({ tpl }: { tpl: Template }) {
  const { t, r } = useI18n();
  const accent = hex(tpl.accent).length === 7 ? hex(tpl.accent) : "#1f3a5f";
  const font = tpl.sans ? "Arial, Helvetica, sans-serif" : "Georgia, 'Times New Roman', serif";
  const logo = tpl.hide_logo ? null : tpl.logo ? `data:image/${tpl.logo.startsWith("/9j") ? "jpeg" : "png"};base64,${tpl.logo}` : null;
  const heads = tpl.sections.length ? tpl.sections.map((s) => s.heading).filter(Boolean).slice(0, 4) : [t("Samenvatting"), t("Kernbegrippen"), t("Uitleg per onderwerp")];
  return (
    <div>
      <div className="mb-1.5 text-xs text-muted">{t("Voorbeeld")}</div>
      <div className="mx-auto flex aspect-[1/1.414] w-full max-w-sm flex-col overflow-hidden rounded-sm bg-white p-6 text-[9px] text-neutral-800 shadow-lg" style={{ fontFamily: font }}>
        {tpl.header && <div className="mb-2 text-[7px] text-neutral-500">{tpl.header}</div>}
        <div className="mb-1 flex items-center gap-2 text-[7px] text-neutral-500">
          {logo ? <img src={logo} alt="" className="h-5 max-w-16 object-contain" /> : !tpl.hide_logo && <span className="rounded bg-neutral-200 px-1">Observer</span>}
          26 november 2026
        </div>
        <div className="mb-3 text-[15px] font-bold leading-tight">{r.output}: {t("voorbeeld")}</div>
        {heads.map((h, i) => (
          <div key={i} className="mb-2.5">
            <div className="mb-1 text-[10px] font-bold" style={{ color: accent }}>{h}</div>
            <div className="space-y-0.5">
              <div className="h-1 w-full rounded bg-neutral-200" />
              <div className="h-1 w-11/12 rounded bg-neutral-200" />
              <div className="h-1 w-3/4 rounded bg-neutral-200" />
            </div>
          </div>
        ))}
        <div className="mt-auto pt-6 text-[6px] text-neutral-400">{[tpl.footer, t("Gemaakt met Observer van Ilias Belkhou")].filter(Boolean).join(" · ")}</div>
      </div>
    </div>
  );
}
