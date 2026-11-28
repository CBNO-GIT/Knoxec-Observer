import { useEffect, useState } from "react";
import { Accessibility, BookA, Bot, Compass, Copy, Languages, Lock, LockOpen, Scale, ShieldCheck, User, UserCog, Wifi, X } from "lucide-react";
import { BRAND } from "../brand";
import Templates from "../components/Templates";
import CalendarCard from "../components/CalendarCard";
import IntegrationsCard from "../components/IntegrationsCard";
import { LANGS, api } from "../api";
import { APP_LANGS, useI18n } from "../i18n";
import { ROLES } from "../roles";
import type { AppLang, ExportFormat, Prefs, ReadingFont, RoleId, Screen, SetupState } from "../types";
import { Badge, Button, Card, CardHeader, Input, Label, PageHeader, Segmented, Select } from "../components/ui";

type About = { name: string; author: string; copyright: string; license: string; version: string };

export default function Settings({ state, prefs, setPrefs, go }: { state: SetupState; prefs: Prefs; setPrefs: (p: Prefs) => void; go: (s: Screen) => void }) {
  const { t, r, lang } = useI18n();
  const [info, setInfo] = useState<About | null>(null);
  useEffect(() => { api.about().then(setInfo).catch(() => {}); }, []);
  const [mcp, setMcp] = useState<{ command: string; config: string } | null>(null);
  const [copied, setCopied] = useState(false);
  useEffect(() => { api.mcpInfo().then(setMcp).catch(() => {}); }, []);
  const name = info?.name ?? BRAND.name;
  const version = info?.version ?? BRAND.version;
  const author = info?.author ?? BRAND.author;
  const copyright = info?.copyright ?? `© 2026 ${BRAND.author}`;
  const license = info?.license ?? "Apache-2.0";

  return (
    <div>
      <PageHeader title={t("Instellingen")} description={t("Je voorkeuren worden alleen op deze computer bewaard.")} />
      <div className="space-y-4">
        <Card>
          <CardHeader title={t("Profiel")} icon={User} />
          <div className="p-4">
            <Label hint={t("optioneel")}>{t("Naam")}</Label>
            <Input value={prefs.credit} placeholder={t("bv. Jan Peeters")} onChange={(e) => setPrefs({ ...prefs, credit: e.target.value })} className="max-w-sm" />
            <p className="mt-1.5 text-xs text-faint">{t("Komt in de voettekst van je PDF- en Markdown-bestanden.")}</p>
          </div>
        </Card>

        <Card>
          <CardHeader title={t("Taal en rol")} icon={Languages} />
          <div className="divide-y divide-line">
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Taal van de app")}</div>
                <div className="text-xs text-muted">{t("Menu's, knoppen en de koppen in je exports.")}</div>
              </div>
              <Segmented<AppLang>
                value={prefs.appLang}
                onChange={(v) => setPrefs({ ...prefs, appLang: v })}
                options={APP_LANGS.map((l) => ({ value: l.id, label: l.name }))}
              />
            </div>
            <div className="px-4 py-3">
              <div className="mb-2.5 flex items-center gap-2">
                <UserCog className="size-3.5 text-muted" />
                <div>
                  <div className="text-[13px] font-medium">{t("Hoofdrol")}</div>
                  <div className="text-xs text-muted">{t("Bepaalt wat het taalmodel maakt en hoe de app het noemt.")}</div>
                </div>
              </div>
              <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
                {ROLES.map((role) => {
                  const w = role.words[lang];
                  const active = prefs.role === role.id;
                  const Icon = role.icon;
                  return (
                    <button
                      key={role.id}
                      type="button"
                      onClick={() => setPrefs({ ...prefs, role: role.id as RoleId })}
                      className={`flex items-start gap-2.5 rounded-md border px-3 py-2.5 text-start transition-colors ${active ? "border-zinc-500 bg-elevated" : "border-line hover:bg-hover"}`}
                    >
                      <Icon className="mt-0.5 size-4 shrink-0 text-muted" />
                      <div className="min-w-0">
                        <div className="text-[13px] font-medium">{w.label}</div>
                        <div className="text-xs text-muted">{w.output}</div>
                      </div>
                    </button>
                  );
                })}
              </div>
            </div>
          </div>
        </Card>

        <Card>
          <CardHeader title={t("Extra rollen")} description={t("Gebruik je Observer voor meer dan één ding (bv. student én werknemer)? Kies hier je andere rollen. Bij een nieuwe opname kies je dan wat er gemaakt wordt.")} />
          <div className="flex flex-wrap gap-2 px-4 py-3">
            {ROLES.filter((x) => x.id !== prefs.role).map((role) => {
              const on = prefs.roles.includes(role.id as RoleId);
              const Icon = role.icon;
              return (
                <button
                  key={role.id}
                  type="button"
                  onClick={() => setPrefs({ ...prefs, roles: on ? prefs.roles.filter((r) => r !== role.id) : [...prefs.roles, role.id as RoleId] })}
                  className={`inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-xs transition-colors ${on ? "border-white bg-white text-black" : "border-line text-muted hover:bg-hover"}`}
                >
                  <Icon className="size-3.5" /> {role.words[lang].label}
                </button>
              );
            })}
          </div>
        </Card>

        <Card>
          <CardHeader title={t("Standaarden")} />
          <div className="divide-y divide-line">
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Exportformaat")}</div>
                <div className="text-xs text-muted">{t("PDF om te printen of te delen, Word om verder te bewerken, Markdown voor Obsidian of Notion. Anki-kaartjes en ondertitels vind je bij Exporteren.")}</div>
              </div>
              <Segmented<ExportFormat>
                value={prefs.exportFormat}
                onChange={(v) => setPrefs({ ...prefs, exportFormat: v })}
                options={[{ value: "pdf", label: "PDF" }, { value: "docx", label: "Word" }, { value: "md", label: "Markdown" }]}
              />
            </div>
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Gesproken taal")}</div>
                <div className="text-xs text-muted">{t("Een vaste taal geeft betere transcripten dan automatisch herkennen.")}</div>
              </div>
              <Select className="w-52" value={prefs.language} onChange={(e) => setPrefs({ ...prefs, language: e.target.value })}>
                {LANGS.map((l) => <option key={l.code} value={l.code}>{t(l.label)}</option>)}
              </Select>
            </div>
            <label className="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Audio bewaren om terug te spelen")}</div>
                <div className="text-xs text-muted">{t("Versleuteld op deze computer, ongeveer 60 MB per uur. Klik dan op een zin in het transcript om die te horen.")}</div>
              </div>
              <input type="checkbox" className="size-4 accent-white" checked={prefs.keepAudio} onChange={(e) => setPrefs({ ...prefs, keepAudio: e.target.checked })} />
            </label>
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Sprekerherkenning (experimenteel)")}</div>
                <div className="text-xs text-muted">{t("Herkent wie er spreekt (bv. docent en student) aan de klank van de stem. Werkt het best met duidelijke wissels en weinig ruis.")}</div>
              </div>
              <Select className="w-40" value={prefs.speakers === null ? "off" : String(prefs.speakers)} onChange={(e) => setPrefs({ ...prefs, speakers: e.target.value === "off" ? null : Number(e.target.value) })}>
                <option value="off">{t("Uit")}</option>
                <option value="2">{t("2 sprekers")}</option>
                <option value="3">{t("3 sprekers")}</option>
                <option value="4">{t("4 sprekers")}</option>
                <option value="0">{t("Automatisch")}</option>
              </Select>
            </div>
            <label className="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Ruisonderdrukking")}</div>
                <div className="text-xs text-muted">{t("Filtert achtergrondgeluid (ventilator, verkeer, geroezemoes) weg voor het transcriberen. Bij een rustige opname laat je dit beter uit.")}</div>
              </div>
              <input type="checkbox" className="size-4 accent-white" checked={prefs.denoise} onChange={(e) => setPrefs({ ...prefs, denoise: e.target.checked })} />
            </label>
            <label className="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("{output} maken na live opname", { output: r.output })}</div>
                <div className="text-xs text-muted">{t("Na het stoppen van een live opname meteen de {output} maken.", { output: r.output.toLowerCase() })}</div>
              </div>
              <input type="checkbox" className="size-4 accent-white" checked={prefs.liveAutoNotes} onChange={(e) => setPrefs({ ...prefs, liveAutoNotes: e.target.checked })} />
            </label>
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Nieuwe kaartjes per dag")}</div>
                <div className="text-xs text-muted">{t("Bij Herhalen. Herhalingen van kaartjes die je al kent, komen daar nog bij.")}</div>
              </div>
              <Select className="w-28" value={String(prefs.newPerDay)} onChange={(e) => setPrefs({ ...prefs, newPerDay: Number(e.target.value) })}>
                {[5, 10, 20, 30, 50, 100].map((n) => <option key={n} value={n}>{n}</option>)}
              </Select>
            </div>
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Modellen")}</div>
                <div className="text-xs text-muted">
                  {t(state.whisper.find((w) => w.id === prefs.whisperId)?.label ?? "")} · {t(state.llm.find((l) => l.id === prefs.llmId)?.label ?? "")}
                </div>
              </div>
              <Button size="sm" onClick={() => go("setup")}>{t("Wijzigen")}</Button>
            </div>
          </div>
        </Card>

        <Card>
          <CardHeader title={t("Toegankelijkheid")} icon={Accessibility} description={t("Voor wie vlotter leest met een ander lettertype of meer ruimte, bv. bij dyslexie. Voorlezen vind je bij Nakijken → Lezen.")} />
          <div className="divide-y divide-line">
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Lettertype")}</div>
                <div className="text-xs text-muted">{t("OpenDyslexic is ontworpen voor lezers met dyslexie; Atkinson Hyperlegible voor slechtziende lezers.")}</div>
              </div>
              <Segmented<ReadingFont>
                value={prefs.reading.font}
                onChange={(v) => setPrefs({ ...prefs, reading: { ...prefs.reading, font: v } })}
                options={[{ value: "default", label: t("Standaard") }, { value: "atkinson", label: "Atkinson" }, { value: "dyslexic", label: "OpenDyslexic" }]}
              />
            </div>
            <label className="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Ruime spatiëring")}</div>
                <div className="text-xs text-muted">{t("Meer ruimte tussen letters, woorden en regels.")}</div>
              </div>
              <input type="checkbox" className="size-4 accent-white" checked={prefs.reading.wide} onChange={(e) => setPrefs({ ...prefs, reading: { ...prefs.reading, wide: e.target.checked } })} />
            </label>
            <label className="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("In de hele app gebruiken")}</div>
                <div className="text-xs text-muted">{t("Anders alleen in de leesweergave.")}</div>
              </div>
              <input type="checkbox" className="size-4 accent-white" checked={prefs.reading.appWide} onChange={(e) => setPrefs({ ...prefs, reading: { ...prefs.reading, appWide: e.target.checked } })} />
            </label>
          </div>
        </Card>

        <CalendarCard prefs={prefs} setPrefs={setPrefs} />
        <IntegrationsCard />

        <Templates prefs={prefs} setPrefs={setPrefs} />

        <Card>
          <CardHeader icon={Bot} title={t("Koppelen met AI-apps (MCP)")} description={t("Laat Claude Desktop of een andere MCP-app je {items} doorzoeken en lezen. Alleen lezen, alleen op deze computer, geen netwerk.", { items: r.items })} />
          <div className="divide-y divide-line">
            <label className="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div>
                <div className="text-[13px] font-medium">{t("Toegang geven")}</div>
                <div className="text-xs text-muted">{t("Uit = de koppeling weigert alles, ook als ze ingesteld is. Je eigen notities worden nooit gedeeld.")}</div>
              </div>
              <input type="checkbox" className="size-4 accent-white" checked={prefs.mcpEnabled} onChange={(e) => setPrefs({ ...prefs, mcpEnabled: e.target.checked })} />
            </label>
            {mcp && (
              <div className="space-y-2 px-4 py-3">
                <div className="text-xs text-muted">{t("Plak dit in de instellingen van je MCP-app (Claude Desktop: Instellingen → Ontwikkelaar → Config bewerken):")}</div>
                <pre className="overflow-x-auto rounded-md border border-line bg-canvas p-3 font-mono text-[11px] text-zinc-200">{mcp.config}</pre>
                <Button size="sm" onClick={() => { navigator.clipboard.writeText(mcp.config).then(() => { setCopied(true); setTimeout(() => setCopied(false), 1500); }); }}><Copy /> {copied ? t("Gekopieerd") : t("Kopiëren")}</Button>
              </div>
            )}
          </div>
        </Card>

        <Card>
          <CardHeader title={t("Vaktermen")} icon={BookA} description={t("Per {group} onthouden. Gaan als hint naar Whisper zodat namen en vaktermen juist geschreven worden.", { group: r.group })} />
          {Object.keys(prefs.glossary).length === 0 ? (
            <p className="px-4 py-3 text-xs text-muted">{t("Nog geen vaktermen. Vul ze in bij {newItem} of Live opnemen.", { newItem: r.newItem })}</p>
          ) : (
            <div className="divide-y divide-line">
              {Object.entries(prefs.glossary).sort(([a], [b]) => a.localeCompare(b)).map(([subject, terms]) => (
                <div key={subject} className="grid grid-cols-[160px_1fr_auto] items-center gap-2 px-4 py-2">
                  <span className="truncate text-[13px] font-medium">{subject || t("Zonder {group}", { group: r.group })}</span>
                  <Input value={terms} onChange={(e) => setPrefs({ ...prefs, glossary: { ...prefs.glossary, [subject]: e.target.value.slice(0, 300) } })} />
                  <Button variant="ghost" size="icon" className="size-8" title={t("Verwijderen")} onClick={() => { const g = { ...prefs.glossary }; delete g[subject]; setPrefs({ ...prefs, glossary: g }); }}><X /></Button>
                </div>
              ))}
            </div>
          )}
        </Card>

        <Card>
          <CardHeader title={t("Privacy en opslag")} icon={ShieldCheck} />
          <div className="divide-y divide-line text-[13px]">
            <div className="flex items-center justify-between gap-3 px-4 py-3">
              <span className="flex items-center gap-2 text-muted">{state.library_encrypted ? <Lock className="size-3.5" /> : <LockOpen className="size-3.5" />} {t("{items} op schijf", { items: r.items.charAt(0).toUpperCase() + r.items.slice(1) })}</span>
              {state.library_encrypted ? <Badge tone="success">{t("Versleuteld (ChaCha20-Poly1305)")}</Badge> : <Badge tone="warning">{t("Niet bewaard")}</Badge>}
            </div>
            <div className="flex items-center justify-between gap-3 px-4 py-3">
              <span className="flex items-center gap-2 text-muted"><Wifi className="size-3.5" /> {t("Netwerk")}</span>
              <span className="text-end text-xs text-muted">{t("Alleen modellen downloaden. Opnames en tekst verlaten je computer nooit.")}</span>
            </div>
          </div>
        </Card>

        <Card>
          <CardHeader title={t("Over")} />
          <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
            <div>
              <div className="text-[13px] font-medium">{name} v{version}</div>
              <div className="text-xs text-muted">{t("Ontworpen en ontwikkeld door {author}", { author })}</div>
              <div className="mt-0.5 text-xs text-faint">{copyright} · {t("Licentie")}: {license}</div>
            </div>
            <div className="flex gap-2">
              <Button size="sm" onClick={() => { setPrefs({ ...prefs, toured: false }); go("home"); }}><Compass /> {t("Rondleiding opnieuw")}</Button>
              <Button size="sm" onClick={() => go("licenses")}><Scale /> {t("Licenties")}</Button>
            </div>
          </div>
        </Card>
      </div>
    </div>
  );
}
