import { useEffect, useState } from "react";
import { Download, FolderOpen, LoaderCircle, Plus, Search, SearchX, Trash2, X } from "lucide-react";
import { ReceiveDialog } from "../components/Share";
import { api, errText, fmtClock, fmtDateTime, subjectsOf } from "../api";
import type { Hit, Screen, Summary } from "../types";
import { Alert, Badge, Button, Card, EmptyState, PageHeader, Segmented, Select } from "../components/ui";
import { useI18n } from "../i18n";

type Filter = "all" | "notes" | "transcript";

export default function Library({ items, reload, onOpen, go, query, setQuery }: {
  items: Summary[];
  reload: () => void;
  onOpen: (id: string, at?: number | null) => void;
  go: (s: Screen) => void;
  query: string;
  setQuery: (q: string) => void;
}) {
  const { t, r, locale } = useI18n();
  const [filter, setFilter] = useState<Filter>("all");
  const [subject, setSubject] = useState("");
  const [hits, setHits] = useState<Hit[] | null>(null);
  const [searching, setSearching] = useState(false);
  const [receiving, setReceiving] = useState(false);
  const subjects = subjectsOf(items);

  useEffect(() => {
    const q = query.trim();
    if (q.length < 2) { setHits(null); return; }
    setSearching(true);
    const h = window.setTimeout(() => {
      api.search(q).then(setHits).catch((e) => setError(errText(e))).finally(() => setSearching(false));
    }, 250);
    return () => window.clearTimeout(h);
  }, [query]);

  const fieldLabel: Record<Hit["field"], string> = { title: t("Titel"), notes: r.output, transcript: t("Transcript"), own: t("Eigen notities"), doc: t("Document") };
  const [confirm, setConfirm] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const withNotes = items.filter((i) => i.has_notes).length;
  const shown = items
    .filter((i) => filter === "all" || (filter === "notes" ? i.has_notes : !i.has_notes))
    .filter((i) => !subject || (subject === "-" ? !i.subject : i.subject.toLowerCase() === subject.toLowerCase()));

  async function remove(id: string) {
    try {
      await api.remove(id);
      setConfirm(null);
      reload();
    } catch (e) {
      setError(errText(e));
    }
  }

  return (
    <div>
      <PageHeader
        title={t("Bibliotheek")}
        description={t("Al je {items} op deze computer.", { items: r.items })}
        actions={
          <>
            <Button onClick={() => setReceiving(true)}><Download /> {t("Ontvangen")}</Button>
            <Button variant="primary" onClick={() => go("home")}><Plus /> {r.newItem}</Button>
          </>
        }
      />
      {receiving && <ReceiveDialog onClose={() => setReceiving(false)} onReceived={(it) => { setReceiving(false); reload(); onOpen(it.id); }} />}
      <div className="relative mb-3">
        <Search className="pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2 text-faint" />
        <input
          autoFocus={!!query}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={t("Zoek in titels, {output}, transcripten en eigen notities…", { output: r.output.toLowerCase() })}
          className="h-10 w-full rounded-lg border border-line bg-panel ps-9 pe-9 text-[13px] text-white outline-none placeholder:text-faint focus:border-zinc-500"
        />
        {query && <button className="absolute end-3 top-1/2 -translate-y-1/2 text-faint hover:text-white" title={t("Wissen")} onClick={() => setQuery("")}><X className="size-4" /></button>}
      </div>
      {hits !== null ? (
        <Card className="overflow-hidden">
          <div className="flex items-center justify-between border-b border-line px-4 py-2 text-xs text-muted">
            <span>{searching ? t("Zoeken…") : t("{n} resultaten", { n: hits.length })}</span>
            {searching && <LoaderCircle className="size-3.5 animate-spin" />}
          </div>
          {hits.length === 0 && !searching ? (
            <EmptyState icon={SearchX} title={t("Niets gevonden")} description={t("Probeer een ander woord. Hoofdletters en accenten maken niet uit.")} />
          ) : (
            <ul className="divide-y divide-line">
              {hits.map((h, i) => (
                <li key={i}>
                  <button onClick={() => onOpen(h.id, h.field === "transcript" ? h.at_ms : null)} className="block w-full px-4 py-2.5 text-start hover:bg-elevated">
                    <div className="mb-0.5 flex items-center gap-2 text-xs">
                      <span className="truncate font-medium text-white">{h.title}</span>
                      {h.subject && <Badge>{h.subject}</Badge>}
                      <span className="ms-auto shrink-0 text-faint">{fieldLabel[h.field]}{h.at_ms !== null ? ` · ${fmtClock(h.at_ms)}` : ""} · {fmtDateTime(h.created_ms, locale)}</span>
                    </div>
                    <p className="text-[13px] text-muted">
                      {h.len > 0 ? (
                        <>
                          {[...h.snippet].slice(0, h.start).join("")}
                          <mark className="rounded-sm bg-amber-400/25 px-0.5 text-amber-200">{[...h.snippet].slice(h.start, h.start + h.len).join("")}</mark>
                          {[...h.snippet].slice(h.start + h.len).join("")}
                        </>
                      ) : h.snippet}
                    </p>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </Card>
      ) : (<>
      <div className="mb-3 flex items-center justify-between gap-3">
        <Segmented
          value={filter}
          onChange={setFilter}
          options={[
            { value: "all", label: t("Alle"), count: items.length },
            { value: "notes", label: t("Uitgewerkt"), count: withNotes },
            { value: "transcript", label: t("Alleen transcript"), count: items.length - withNotes },
          ]}
        />
        {subjects.length > 0 && (
          <Select className="w-52" value={subject} onChange={(e) => setSubject(e.target.value)}>
            <option value="">{t("Alle vakken")}</option>
            {subjects.map((x) => <option key={x} value={x}>{x}</option>)}
            <option value="-">{t("Zonder vak")}</option>
          </Select>
        )}
      </div>
      {error && <Alert tone="danger" className="mb-3">{error}</Alert>}
      <Card className="overflow-hidden">
        {shown.length === 0 ? (
          <EmptyState
            icon={FolderOpen}
            title={items.length === 0 ? t("Nog geen {items}", { items: r.items }) : t("Niets in deze weergave")}
            description={items.length === 0 ? t("Begin bij ‘{newItem}’ of ‘Live opnemen’. Alles verschijnt dan hier.", { newItem: r.newItem }) : t("Kies een andere filter bovenaan.")}
            action={items.length === 0 ? (
              <div className="flex gap-2">
                <Button size="sm" onClick={() => go("home")}>{r.newItem}</Button>
                <Button size="sm" onClick={() => setReceiving(true)}><Download /> {t("Ontvangen van een klasgenoot")}</Button>
              </div>
            ) : undefined}
          />
        ) : (
          <table className="w-full table-fixed text-[13px]">
            <colgroup><col /><col className="w-36" /><col className="w-24" /><col className="w-28" /><col className="w-48" /></colgroup>
            <thead>
              <tr className="border-b border-line text-start text-xs text-muted">
                <th className="px-4 py-2 font-medium">{t("Titel")}</th>
                <th className="px-4 py-2 font-medium">{t("Datum")}</th>
                <th className="px-4 py-2 text-end font-medium">{t("Segmenten")}</th>
                <th className="px-4 py-2 font-medium">{t("Status")}</th>
                <th className="px-4 py-2" />
              </tr>
            </thead>
            <tbody className="divide-y divide-line">
              {shown.map((i) => (
                <tr key={i.id} className="group hover:bg-elevated">
                  <td className="truncate px-4 py-2.5">
                    <button onClick={() => onOpen(i.id)} className="block w-full truncate text-start font-medium hover:underline">{i.title}</button>
                    <div className="truncate text-xs text-faint">{i.subject ? `${i.subject} · ` : ""}{i.source_name}</div>
                  </td>
                  <td className="whitespace-nowrap px-4 py-2.5 text-muted">{fmtDateTime(i.created_ms, locale)}</td>
                  <td className="px-4 py-2.5 text-end font-mono text-xs tabular-nums text-muted">{i.segments}</td>
                  <td className="px-4 py-2.5">{i.has_notes ? <Badge tone="success">{t("Uitgewerkt")}</Badge> : <Badge tone="warning">{t("Transcript")}</Badge>}</td>
                  <td className="whitespace-nowrap px-4 py-2.5 text-end">
                    {confirm === i.id ? (
                      <div className="flex justify-end gap-1.5">
                        <Button size="sm" variant="danger" onClick={() => remove(i.id)}>{t("Verwijderen")}</Button>
                        <Button size="sm" onClick={() => setConfirm(null)}>{t("Annuleren")}</Button>
                      </div>
                    ) : (
                      <div className="flex justify-end gap-1.5">
                        <Button size="sm" onClick={() => onOpen(i.id)}>{t("Openen")}</Button>
                        <Button size="icon" variant="ghost" className="size-7" title={t("Verwijderen")} onClick={() => setConfirm(i.id)}><Trash2 /></Button>
                      </div>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </Card>
      </>)}
    </div>
  );
}
