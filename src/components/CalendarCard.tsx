import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { CalendarDays, FileUp, LoaderCircle, RefreshCw, Trash2 } from "lucide-react";
import { api, errText, localDate } from "../api";
import { useI18n } from "../i18n";
import type { CalendarInfo, Prefs } from "../types";
import { Alert, Button, Card, CardHeader, Input } from "./ui";

/** Lessenrooster koppelen via een ICS-link of -bestand. */
export default function CalendarCard({ prefs, setPrefs }: { prefs: Prefs; setPrefs: (p: Prefs) => void }) {
  const { t, r, locale } = useI18n();
  const [info, setInfo] = useState<CalendarInfo | null>(null);
  const [url, setUrl] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const load = () => api.calendar(7).then(setInfo).catch(() => {});
  useEffect(() => { load(); }, []);

  async function link(source: string) {
    setBusy(true);
    setMsg(null);
    try {
      const n = await api.setCalendar(source);
      setUrl("");
      setMsg({ ok: true, text: t("{calendar} gekoppeld: {n} {items} in de komende 14 dagen.", { calendar: r.calendar, n, items: r.items }) });
      load();
    } catch (e) {
      setMsg({ ok: false, text: errText(e) });
    } finally {
      setBusy(false);
    }
  }
  async function pick() {
    const p = await open({ multiple: false, filters: [{ name: "ICS", extensions: ["ics"] }] });
    if (typeof p === "string") link(p);
  }

  const fmt = (s: string) => localDate(s).toLocaleString(locale, { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });

  return (
    <Card>
      <CardHeader
        icon={CalendarDays}
        title={r.calendar}
        description={t("Koppel je agenda (ICS-link of bestand). Observer neemt dan de naam over als {group} en meldt wanneer het begint. Alleen gelezen, nooit gewijzigd.", { group: r.group })}
      />
      <div className="space-y-3 p-4">
        {!info?.linked ? (
          <form className="flex gap-2" onSubmit={(e) => { e.preventDefault(); if (url.trim()) link(url.trim()); }}>
            <Input value={url} placeholder="https://…/rooster.ics" onChange={(e) => setUrl(e.target.value)} />
            <Button type="submit" variant="primary" disabled={busy || !url.trim()}>{busy ? <LoaderCircle className="animate-spin" /> : null} {t("Koppelen")}</Button>
            <Button type="button" disabled={busy} onClick={pick}><FileUp /> {t("Bestand")}</Button>
          </form>
        ) : (
          <div className="flex flex-wrap items-center gap-2 text-xs text-muted">
            <span className="truncate">{info.source || t("{calendar} uit een bestand", { calendar: r.calendar })}</span>
            {info.source && <Button size="sm" variant="ghost" disabled={busy} onClick={() => link(info.source)}><RefreshCw /> {t("Vernieuwen")}</Button>}
            <Button size="sm" variant="ghost" onClick={async () => { await api.clearCalendar(); load(); }}><Trash2 /> {t("Ontkoppelen")}</Button>
          </div>
        )}
        {msg && <Alert tone={msg.ok ? "success" : "danger"}>{msg.text}</Alert>}
        {info?.linked && (
          <>
            <label className="flex items-center gap-2 text-[13px]">
              <input type="checkbox" className="size-4 accent-white" checked={prefs.calendarReminders} onChange={(e) => setPrefs({ ...prefs, calendarReminders: e.target.checked })} />
              {t("Melding tonen als het begint (met knop ‘Live opnemen’)")}
            </label>
            <div className="divide-y divide-line rounded-md border border-line">
              {info.events.slice(0, 6).map((e, i) => (
                <div key={i} className="flex items-center gap-3 px-3 py-1.5 text-xs">
                  <span className="w-36 shrink-0 text-muted">{fmt(e.start)}</span>
                  <span className="truncate text-white">{e.summary}</span>
                  {e.location && <span className="ms-auto shrink-0 text-faint">{e.location}</span>}
                </div>
              ))}
              {info.events.length === 0 && <div className="px-3 py-2 text-xs text-muted">{t("Geen {items} in de komende 7 dagen.", { items: r.items })}</div>}
            </div>
          </>
        )}
      </div>
    </Card>
  );
}
