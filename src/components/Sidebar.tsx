import { BookOpen, ChevronsUpDown, Inbox, MessagesSquare, Download, Library, Mic, Plus, Power, Repeat, Scale, Settings } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { BRAND } from "../brand";
import logo from "../assets/logo.png";
import { cn } from "../lib/cn";
import type { Screen } from "../types";
import { Dot } from "./ui";
import { useI18n } from "../i18n";
import { egg } from "../eggs";
import { useRef } from "react";
import { cap, practices } from "../roles";

interface Props {
  screen: Screen;
  go: (s: Screen) => void;
  /** Ontvangen is geen scherm maar een venster. */
  onReceive: () => void;
  /** Examenmodus: alles afsluiten, ook een venster. */
  onExam: () => void;
  libraryCount: number;
  dueCount: number;
  subjectCount: number;
  name: string;
  encrypted: boolean;
  ready: boolean;
  recording: boolean;
}

const initials = (n: string) =>
  n.trim().split(/\s+/).slice(0, 2).map((w) => w[0]?.toUpperCase() ?? "").join("") || "?";

export default function Sidebar({ screen, go, onReceive, onExam, libraryCount, dueCount, subjectCount, name, encrypted, ready, recording }: Props) {
  const { t, r, role } = useI18n();
  const active = screen === "review" ? "library" : screen;
  type Id = Screen | "receive" | "exam";
  // Herhalen alleen voor rollen met oefenvragen, of als er nog kaartjes klaarstaan.
  const showRepeat = practices(role) || dueCount > 0;
  const groups: { label: string; items: { id: Id; label: string; icon: LucideIcon }[] }[] = [
    {
      label: t("Functies"),
      items: [
        { id: "home", label: r.newItem, icon: Plus },
        { id: "live", label: t("Live opnemen"), icon: Mic },
        { id: "library", label: t("Bibliotheek"), icon: Library },
        { id: "receive", label: t("Ontvangen"), icon: Inbox },
      ],
    },
    {
      label: r.tools,
      items: [
        { id: "ask", label: t("Vragen stellen"), icon: MessagesSquare },
        { id: "subjects", label: cap(r.groups), icon: BookOpen },
        ...(showRepeat ? [{ id: "repeat" as const, label: t("Herhalen"), icon: Repeat }] : []),
      ],
    },
    {
      label: t("Systeem"),
      items: [
        { id: "setup", label: t("Installatie"), icon: Download },
        { id: "settings", label: t("Instellingen"), icon: Settings },
        { id: "licenses", label: t("Licenties"), icon: Scale },
        // Voor studenten en leerkrachten heet het examenmodus, voor de andere rollen gewoon alles afsluiten.
        { id: "exam", label: practices(role) ? t("Examenmodus") : t("Alles afsluiten"), icon: Power },
      ],
    },
  ];
  const fallbackName = role.id === "other" ? t("Gebruiker") : r.label;
  // Zeven keer op het versienummer klikken: de aftiteling (zoals de ontwikkelaarsopties op Android).
  const clicks = useRef<number[]>([]);
  const versionClick = () => {
    const now = Date.now();
    clicks.current = [...clicks.current.filter((c) => now - c < 3000), now];
    if (clicks.current.length >= 7) {
      clicks.current = [];
      egg({ kind: "credits" });
    }
  };
  return (
    <aside className="fixed inset-y-0 start-0 z-20 flex w-60 flex-col border-e border-line bg-panel">
      <div className="flex h-12 items-center gap-2.5 border-b border-line px-4">
        <img src={logo} alt="" className="egg-logo size-6 rounded-md ring-1 ring-line" />
        <span className="text-[13px] font-semibold tracking-tight">{BRAND.name}</span>
        <span className="ms-auto select-none rounded border border-line px-1.5 font-mono text-[10px] text-faint" onClick={versionClick}>v{BRAND.version}</span>
      </div>

      <nav className="flex-1 space-y-5 overflow-y-auto px-2 py-4">
        {groups.map((g) => (
          <div key={g.label}>
            <div className="mb-1 px-2.5 text-[11px] font-medium text-faint">{g.label}</div>
            <ul className="space-y-0.5">
              {g.items.map(({ id, label, icon: Icon }) => (
                <li key={id}>
                  <button
                    data-tour={`nav-${id}`}
                    onClick={() => (id === "receive" ? onReceive() : id === "exam" ? onExam() : go(id))}
                    className={cn(
                      "flex h-8 w-full items-center gap-2.5 rounded-md px-2.5 text-[13px] transition-colors",
                      active === id ? "bg-elevated text-white" : "text-muted hover:bg-hover hover:text-white",
                    )}
                  >
                    <Icon className="size-4" strokeWidth={1.75} />
                    <span>{label}</span>
                    {id === "library" && libraryCount > 0 && (
                      <span className="ms-auto font-mono text-[11px] tabular-nums text-faint">{libraryCount}</span>
                    )}
                    {id === "subjects" && subjectCount > 0 && (
                      <span className="ms-auto font-mono text-[11px] tabular-nums text-faint">{subjectCount}</span>
                    )}
                    {id === "repeat" && dueCount > 0 && (
                      <span className="ms-auto rounded-full bg-white px-1.5 font-mono text-[10px] font-semibold tabular-nums text-black">{dueCount}</span>
                    )}
                    {id === "setup" && !ready && <span className="ms-auto"><Dot ok={false} /></span>}
                    {id === "live" && recording && (
                      <span className="ms-auto flex items-center gap-1.5 text-[11px] font-medium text-red-400">
                        <span className="size-1.5 animate-pulse rounded-full bg-red-500" /> REC
                      </span>
                    )}
                  </button>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </nav>

      <button onClick={() => go("settings")} className="flex items-center gap-2.5 border-t border-line px-3 py-3 text-start transition-colors hover:bg-hover">
        <div className="flex size-8 shrink-0 items-center justify-center rounded-full border border-line bg-elevated text-xs font-medium">{initials(name || fallbackName)}</div>
        <div className="min-w-0 flex-1">
          <div className="truncate text-[13px] font-medium">{name || fallbackName}</div>
          <div className="flex items-center gap-1.5 truncate text-[11px] text-muted">
            <Dot ok={encrypted} /> {t("Lokaal profiel")} · {encrypted ? t("versleuteld") : t("niet bewaard")}
          </div>
        </div>
        <ChevronsUpDown className="size-3.5 text-faint" />
      </button>
    </aside>
  );
}
