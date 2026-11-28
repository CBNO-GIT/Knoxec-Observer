import { useEffect, useMemo, useRef, useState } from "react";
import { CircleCheck, CircleAlert, FileText, RefreshCw, Search, Settings } from "lucide-react";
import { fmtDate } from "../api";
import { cn } from "../lib/cn";
import type { Screen, Summary } from "../types";
import { Button, Kbd } from "./ui";
import { useI18n } from "../i18n";
import { cap } from "../roles";
import { searchEgg } from "../eggs";

/** Easter egg: wie dit in de zoekbalk typt, krijgt een roze Observer. */
const EASTER_EGG = "cutiepromax";

interface Props {
  title: string;
  items: Summary[];
  onOpenItem: (id: string) => void;
  go: (s: Screen) => void;
  onRefresh: () => void;
  refreshing: boolean;
  ready: boolean;
  mac: boolean;
  recording: boolean;
  onCutie: () => void;
  onSearchAll: (q: string) => void;
}

type Result = { kind: "item"; id: string; label: string; sub: string } | { kind: "page"; id: Screen; label: string } | { kind: "search"; id: string; label: string };

export default function Topbar({ title, items, onOpenItem, go, onRefresh, refreshing, ready, mac, recording, onCutie, onSearchAll }: Props) {
  const { t, r: words, locale } = useI18n();
  const PAGES: { id: Screen; label: string }[] = [
    { id: "home", label: words.newItem },
    { id: "live", label: t("Live opnemen") },
    { id: "library", label: t("Bibliotheek") },
    { id: "ask", label: t("Vragen stellen") },
    { id: "subjects", label: cap(words.groups) },
    { id: "repeat", label: t("Herhalen") },
    { id: "setup", label: t("Installatie") },
    { id: "settings", label: t("Instellingen") },
    { id: "licenses", label: t("Licenties") },
  ];
  const [q, setQ] = useState("");
  const [open, setOpen] = useState(false);
  const [idx, setIdx] = useState(0);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "j") {
        e.preventDefault();
        input.current?.focus();
        setOpen(true);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const results: Result[] = useMemo(() => {
    const t = q.trim().toLowerCase();
    const its: Result[] = items
      .filter((i) => !t || i.title.toLowerCase().includes(t) || i.source_name.toLowerCase().includes(t))
      .slice(0, 6)
      .map((i) => ({ kind: "item", id: i.id, label: i.title, sub: fmtDate(i.created_ms, locale) }));
    const pages: Result[] = PAGES.filter((p) => !t || p.label.toLowerCase().includes(t)).map((p) => ({ kind: "page", id: p.id, label: p.label }));
    const all: Result[] = t.length >= 2 ? [{ kind: "search", id: "search", label: q.trim() }] : [];
    return [...its, ...all, ...pages];
  }, [q, items, PAGES, locale]);

  const choose = (r: Result) => {
    if (r.kind === "item") onOpenItem(r.id);
    else if (r.kind === "search") onSearchAll(r.label);
    else go(r.id);
    setQ("");
    setOpen(false);
    input.current?.blur();
  };

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "ArrowDown") { e.preventDefault(); setIdx((i) => Math.min(i + 1, results.length - 1)); }
    else if (e.key === "ArrowUp") { e.preventDefault(); setIdx((i) => Math.max(i - 1, 0)); }
    else if (e.key === "Enter") {
      const found = searchEgg(q, t);
      if (found === "only") { setQ(""); setOpen(false); input.current?.blur(); }
      else if (results[idx]) choose(results[idx]);
    }
    else if (e.key === "Escape") { setOpen(false); input.current?.blur(); }
  };

  return (
    <header className="sticky top-0 z-10 flex h-12 items-center gap-3 border-b border-line bg-canvas/80 px-5 backdrop-blur">
      <div className="hidden min-w-0 items-center gap-1.5 text-[13px] md:flex">
        <span className="text-faint">Observer</span>
        <span className="text-faint">/</span>
        <span className="truncate text-white">{title}</span>
      </div>

      <div className="relative ms-auto w-full max-w-xs" data-tour="search">
        <Search className="pointer-events-none absolute start-2.5 top-1/2 size-3.5 -translate-y-1/2 text-faint" />
        <input
          ref={input}
          value={q}
          onChange={(e) => {
            const v = e.target.value;
            if (v.trim().toLowerCase() === EASTER_EGG) {
              onCutie();
              setQ("");
              setOpen(false);
              return;
            }
            setQ(v);
            setIdx(0);
            setOpen(true);
          }}
          onFocus={() => setOpen(true)}
          onBlur={() => setTimeout(() => setOpen(false), 120)}
          onKeyDown={onKeyDown}
          placeholder={t("Zoek {items} of pagina's…", { items: words.items })}
          className="h-8 w-full rounded-md border border-line bg-panel ps-8 pe-14 text-[13px] text-white placeholder:text-faint outline-none focus:border-zinc-500"
        />
        <span className="absolute end-2 top-1/2 -translate-y-1/2"><Kbd>{mac ? "⌘" : "Ctrl"} J</Kbd></span>

        {open && results.length > 0 && (
          <div className="absolute start-0 end-0 top-10 overflow-hidden rounded-lg border border-line bg-elevated p-1 shadow-2xl shadow-black/60">
            {results.map((r, i) => (
              <button
                key={`${r.kind}-${r.id}`}
                onMouseDown={(e) => { e.preventDefault(); choose(r); }}
                onMouseEnter={() => setIdx(i)}
                className={cn("flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-start text-[13px]", i === idx ? "bg-hover text-white" : "text-muted")}
              >
                {r.kind === "search" ? <Search className="size-3.5 shrink-0 text-faint" /> : <FileText className="size-3.5 shrink-0 text-faint" />}
                <span className="truncate">{r.kind === "search" ? t("Zoek “{q}” in alle {items}", { q: r.label, items: words.items }) : r.label}</span>
                <span className="ms-auto shrink-0 text-[11px] text-faint">{r.kind === "item" ? r.sub : r.kind === "search" ? "↵" : t("Pagina")}</span>
              </button>
            ))}
          </div>
        )}
      </div>

      <div className="flex items-center gap-1">
        {recording && (
          <button onClick={() => go("live")} className="me-1 inline-flex h-7 items-center gap-1.5 rounded-full border border-red-900/60 bg-red-950/40 px-2.5 text-xs font-medium text-red-300">
            <span className="size-1.5 animate-pulse rounded-full bg-red-500" /> {t("Opname bezig")}
          </button>
        )}
        <button
          onClick={() => go("setup")}
          title={ready ? t("Alles is geïnstalleerd") : t("Installatie nodig")}
          className={cn("inline-flex h-7 items-center gap-1.5 rounded-full border px-2.5 text-xs", ready ? "border-line text-muted hover:text-white" : "border-amber-900/60 bg-amber-950/30 text-amber-300")}
        >
          {ready ? <CircleCheck className="size-3.5 text-emerald-400" /> : <CircleAlert className="size-3.5" />}
          {ready ? t("Klaar") : t("Installatie nodig")}
        </button>
        <Button variant="ghost" size="icon" title={t("Status opnieuw controleren")} onClick={onRefresh}>
          <RefreshCw className={cn(refreshing && "animate-spin")} />
        </Button>
        <Button variant="ghost" size="icon" title={t("Instellingen")} onClick={() => go("settings")}>
          <Settings />
        </Button>
      </div>
    </header>
  );
}
