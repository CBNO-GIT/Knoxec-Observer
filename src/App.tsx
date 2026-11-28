import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { CalendarClock, Mic, TriangleAlert } from "lucide-react";
import { api, errText, isReady, LANGS, liveApi, localDate, onLiveState, promptLang, subjectsOf } from "./api";
import { hideSplash } from "./splash";
import { I18nProvider, makeI18n, systemLang } from "./i18n";
import type { CalEvent, Item, Prefs, Screen, SetupState, Summary } from "./types";
import Sidebar from "./components/Sidebar";
import Topbar from "./components/Topbar";
import { Alert, Button } from "./components/ui";
import Wizard from "./screens/Wizard";
import Home from "./screens/Home";
import Review from "./screens/Review";
import Library from "./screens/Library";
import Licenses from "./screens/Licenses";
import Settings from "./screens/Settings";
import Live from "./screens/Live";
import Onboarding from "./screens/Onboarding";
import Tour from "./components/Tour";
import { egg, EggLayer, onEgg } from "./eggs";
import Subjects from "./screens/Subjects";
import Repeat from "./screens/Repeat";
import Ask from "./screens/Ask";
import { ReceiveDialog } from "./components/Share";
import { ExamDialog } from "./components/Exam";
import { cap } from "./roles";

/** Oude plek van de voorkeuren (vóór ze op schijf stonden); wordt één keer overgenomen. */
const LEGACY_PREFS_KEY = "observer.prefs";

function legacyPrefs(): Partial<Prefs> {
  try {
    return JSON.parse(localStorage.getItem(LEGACY_PREFS_KEY) ?? "{}");
  } catch {
    return {};
  }
}

export default function App() {
  const [state, setState] = useState<SetupState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [screen, setScreen] = useState<Screen>("home");
  const [jumpTo, setJumpTo] = useState<number | null>(null);
  const [libraryQuery, setLibraryQuery] = useState("");
  const [dueCount, setDueCount] = useState(0);
  const [liveSubject, setLiveSubject] = useState<string | undefined>(undefined);
  const [lesson, setLesson] = useState<CalEvent | null>(null);
  const [dismissed, setDismissed] = useState<string[]>([]);
  const [itemId, setItemId] = useState<string | null>(null);
  const [prefs, setPrefsState] = useState<Prefs | null>(null);
  const [items, setItems] = useState<Summary[]>([]);
  const [refreshing, setRefreshing] = useState(false);
  const [liveRunning, setLiveRunning] = useState(false);

  useEffect(() => {
    liveApi.status().then((s) => setLiveRunning(s.running)).catch(() => {});
    const un = onLiveState((s) => setLiveRunning(s.running));
    return () => { un.then((f) => f()); };
  }, []);

  const refresh = useCallback(async () => {
    setRefreshing(true);
    try {
      const s = await api.setupState();
      setState(s);
      setError(null);
      return s;
    } catch (e) {
      setError(errText(e));
      return null;
    } finally {
      setRefreshing(false);
    }
  }, []);

  const [receiving, setReceiving] = useState(false);
  const [examOpen, setExamOpen] = useState(false);
  const reloadLibrary = useCallback(() => api.list().then(setItems).catch(() => {}), []);

  useEffect(() => {
    reloadLibrary();
    Promise.all([refresh(), api.getPrefs().catch(() => null)]).then(([s, disk]) => {
      hideSplash();
      if (!s) return;
      const legacy = legacyPrefs();
      const saved: Partial<Prefs> = disk ?? legacy;
      // Wie al voorkeuren had van vóór de welkomstflow, krijgt die niet opnieuw te zien.
      const existingUser = !disk && Object.keys(legacy).length > 0;
      const p: Prefs = {
        whisperId: saved.whisperId ?? s.recommendation.whisper_id,
        llmId: saved.llmId ?? s.recommendation.llm_id,
        language: saved.language ?? "nl",
        credit: saved.credit ?? "",
        exportFormat: saved.exportFormat ?? "pdf",
        liveAutoNotes: saved.liveAutoNotes ?? true,
        micId: saved.micId ?? null,
        appLang: saved.appLang ?? systemLang(),
        role: saved.role ?? "student",
        onboarded: saved.onboarded ?? existingUser,
        toured: saved.toured ?? false,
        cutie: saved.cutie ?? false,
        hacker: saved.hacker ?? false,
        denoise: saved.denoise ?? false,
        glossary: saved.glossary ?? {},
        templateId: saved.templateId ?? "",
        newPerDay: saved.newPerDay ?? 20,
        keepAudio: saved.keepAudio ?? false,
        mcpEnabled: saved.mcpEnabled ?? false,
        roles: saved.roles ?? [],
        speakers: saved.speakers === undefined ? null : saved.speakers,
        subjectTemplates: saved.subjectTemplates ?? {},
        calendarReminders: saved.calendarReminders ?? true,
        reading: { font: "default", size: 17, wide: false, tint: "none", appWide: false, voice: "", rate: 1, ...(saved.reading ?? {}) },
      };
      setPrefsState(p);
      if (!disk) api.setPrefs(p).catch(() => {});
      if (p.onboarded && !isReady(s, p.whisperId, p.llmId)) setScreen("setup");
    });
  }, [refresh, reloadLibrary]);

  const setPrefs = (p: Prefs) => {
    setPrefsState(p);
    api.setPrefs(p).catch(() => {});
  };

  // Aantal kaartjes dat vandaag aan de beurt is (voor de zijbalk).
  const refreshDue = useCallback(() => {
    if (!prefs) return;
    api.reviewQueue(null, prefs.newPerDay).then((q) => setDueCount(q.cards.length)).catch(() => {});
  }, [prefs?.newPerDay]);
  useEffect(() => { refreshDue(); }, [items, refreshDue]);

  // Rooster: melding als een les begint (5 min vooraf tot 10 min na de start).
  useEffect(() => {
    if (!prefs?.calendarReminders) { setLesson(null); return; }
    const check = () =>
      api.calendar(1).then((c) => {
        const now = Date.now();
        const soon = c.events.find((e) => {
          const st = localDate(e.start).getTime();
          return st - now < 5 * 60_000 && now - st < 10 * 60_000 && !dismissed.includes(e.start + e.summary);
        });
        setLesson(soon ?? null);
      }).catch(() => {});
    check();
    const h = window.setInterval(check, 60_000);
    return () => window.clearInterval(h);
  }, [prefs?.calendarReminders, dismissed]);

  // Toegankelijkheid: lettertype en spatiëring voor de hele app.
  useEffect(() => {
    const r = prefs?.reading;
    const el = document.documentElement;
    el.classList.toggle("font-atkinson", !!r?.appWide && r.font === "atkinson");
    el.classList.toggle("font-dyslexic", !!r?.appWide && r.font === "dyslexic");
    el.classList.toggle("wide-spacing", !!r?.appWide && r.wide);
  }, [prefs?.reading]);

  // Easter eggs: roze en groen thema.
  useEffect(() => {
    document.documentElement.classList.toggle("cutie", !!prefs?.cutie);
    document.documentElement.classList.toggle("hacker", !!prefs?.hacker);
  }, [prefs?.cutie, prefs?.hacker]);

  const i18n = useMemo(() => makeI18n(prefs?.appLang ?? "nl", prefs?.role ?? "student"), [prefs?.appLang, prefs?.role]);
  // Taal en leesrichting op <html>: Arabisch van rechts naar links, ook voor schermlezers en voorlezen.
  useEffect(() => {
    document.documentElement.lang = i18n.lang;
    document.documentElement.dir = i18n.dir;
  }, [i18n.lang, i18n.dir]);
  const { t, r } = i18n;

  const toggleCutie = () => {
    if (!prefs) return;
    const on = !prefs.cutie;
    setPrefs({ ...prefs, cutie: on, hacker: false });
    egg({ kind: "toast", text: on ? t("cutiepromax geactiveerd 💖") : t("cutiepromax uitgeschakeld") });
  };

  // Hackerthema (typ "knoxec"): de nieuwste prefs via een ref, want de luisteraar blijft staan.
  const prefsRef = useRef(prefs);
  prefsRef.current = prefs;
  useEffect(
    () =>
      onEgg((e) => {
        const p = prefsRef.current;
        if (e.kind !== "hacker" || !p) return;
        const on = !p.hacker;
        setPrefs({ ...p, hacker: on, cutie: false });
        egg({ kind: "toast", text: on ? t("Hackermodus aan. Knoxec keurt dit goed.") : t("Hackermodus uit.") });
      }),
    [t],
  );

  // Verjaardag: Observer kwam online op 26 november 2026.
  useEffect(() => {
    if (!prefs?.onboarded) return;
    const now = new Date();
    if (now.getMonth() !== 10 || now.getDate() !== 26) return;
    const years = now.getFullYear() - 2026;
    const timer = window.setTimeout(() => egg({ kind: "toast", text: years > 0 ? t("Observer bestaat vandaag {n} jaar. 🎂", { n: years }) : t("Vandaag is Observer online gekomen. 🎂") }), 3500);
    return () => window.clearTimeout(timer);
  }, [prefs?.onboarded]);

  const go = (s: Screen) => {
    setScreen(s);
    if (s === "library" || s === "home") reloadLibrary();
  };
  const open = (id: string, at: number | null = null) => {
    setItemId(id);
    setJumpTo(at);
    setScreen("review");
    reloadLibrary();
  };
  const searchAll = (q: string) => {
    setLibraryQuery(q);
    go("library");
  };

  if (error && !state)
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3">
        <Alert tone="danger" icon={TriangleAlert}>{t("Opstarten mislukt: {error}", { error })}</Alert>
        <Button onClick={refresh}>{t("Opnieuw proberen")}</Button>
      </div>
    );
  if (!state || !prefs) return <div className="flex h-full items-center justify-center text-muted">{t("Laden…")}</div>;

  if (!prefs.onboarded)
    return (
      <I18nProvider value={i18n}>
        <Onboarding
          prefs={prefs}
          setPrefs={setPrefs}
          onDone={(p) => {
            setPrefs({ ...p, onboarded: true });
            setScreen(isReady(state, p.whisperId, p.llmId) ? "home" : "setup");
          }}
        />
      </I18nProvider>
    );

  const ready = isReady(state, prefs.whisperId, prefs.llmId);
  // Een gedeelde les in een andere taal wordt vertaald naar de taal waarin jij je leerstof maakt.
  const myLang = prefs.language === "auto" ? prefs.appLang : prefs.language;
  const receiveTranslate = ready
    ? {
        language: t(LANGS.find((l) => l.code === myLang)?.label ?? "Nederlands"),
        run: async (it: Item) => (await api.translateItem(it.id, prefs.llmId, promptLang(prefs.language, prefs.appLang), myLang)).item,
      }
    : undefined;
  const titles: Record<Screen, string> = {
    home: r.newItem,
    live: t("Live opnemen"),
    library: t("Bibliotheek"),
    review: r.item,
    subjects: cap(r.groups),
    repeat: t("Herhalen"),
    ask: t("Vragen stellen"),
    setup: t("Installatie"),
    settings: t("Instellingen"),
    licenses: t("Licenties"),
  };

  return (
    <I18nProvider value={i18n}>
      <div className="min-h-full">
        <Sidebar screen={screen} go={go} onReceive={() => setReceiving(true)} onExam={() => setExamOpen(true)} dueCount={dueCount} subjectCount={subjectsOf(items).length} libraryCount={items.length} name={prefs.credit} encrypted={state.library_encrypted} ready={ready} recording={liveRunning} />
        <div className="ps-60">
          <Topbar
            title={screen === "review" ? items.find((i) => i.id === itemId)?.title ?? r.item : titles[screen]}
            items={items}
            onOpenItem={open}
            go={go}
            onRefresh={refresh}
            refreshing={refreshing}
            ready={ready}
            mac={state.platform === "macos"}
            recording={liveRunning && screen !== "live"}
            onCutie={toggleCutie}
            onSearchAll={searchAll}
          />
          {examOpen && <ExamDialog onClose={() => setExamOpen(false)} />}
          {receiving && <ReceiveDialog translate={receiveTranslate} onClose={() => setReceiving(false)} onReceived={(it) => { setReceiving(false); reloadLibrary(); open(it.id); }} />}
          <main className="mx-auto max-w-5xl px-6 py-6">
            {lesson && !liveRunning && (
              <div className="mb-5 flex items-center gap-3 rounded-lg border border-sky-900/60 bg-sky-950/30 px-4 py-3 text-[13px]">
                <CalendarClock className="size-4 shrink-0 text-sky-300" />
                <div className="min-w-0 flex-1">
                  <div className="font-medium text-sky-100">{t("Je {item} begint: {name}", { item: r.item, name: lesson.summary })}</div>
                  <div className="text-xs text-sky-200/70">
                    {localDate(lesson.start).toLocaleTimeString(i18n.locale, { hour: "2-digit", minute: "2-digit" })}{lesson.location ? ` · ${lesson.location}` : ""}
                    {localDate(lesson.start).getDay() === 1 && localDate(lesson.start).getHours() < 9 ? ` · ${t("Maandagochtend. Sterkte.")}` : ""}
                  </div>
                </div>
                <Button size="sm" variant="primary" onClick={() => { setLiveSubject(lesson.summary); setDismissed((d) => [...d, lesson.start + lesson.summary]); go("live"); }}><Mic /> {t("Live opnemen")}</Button>
                <Button size="sm" variant="ghost" onClick={() => setDismissed((d) => [...d, lesson.start + lesson.summary])}>{t("Niet nu")}</Button>
              </div>
            )}
            {!state.library_encrypted && (
              <Alert tone="warning" icon={TriangleAlert} className="mb-5">
                {t("Beveiligde opslag is niet beschikbaar op dit toestel. Opnames worden niet op schijf bewaard en verdwijnen als je de app sluit. Exporteer je resultaat dus eerst.")}
              </Alert>
            )}
            {screen === "setup" && <Wizard state={state} prefs={prefs} setPrefs={setPrefs} refresh={refresh} onDone={() => go("home")} />}
            {screen === "home" && <Home state={state} prefs={prefs} setPrefs={setPrefs} items={items} onOpen={open} go={go} ready={ready} onReceive={() => setReceiving(true)} />}
            {screen === "live" && <Live key={liveSubject ?? ""} state={state} prefs={prefs} setPrefs={setPrefs} onOpen={open} go={go} items={items} initialSubject={liveSubject} />}
            {screen === "library" && <Library items={items} reload={reloadLibrary} onOpen={open} go={go} query={libraryQuery} setQuery={setLibraryQuery} onReceive={() => setReceiving(true)} />}
            {screen === "review" && itemId && <Review key={`${itemId}-${jumpTo}`} id={itemId} prefs={prefs} setPrefs={setPrefs} onBack={() => go("library")} onChanged={reloadLibrary} subjects={subjectsOf(items)} jumpTo={jumpTo} />}
            {screen === "subjects" && <Subjects state={state} prefs={prefs} setPrefs={setPrefs} items={items} onOpen={open} go={go} reload={reloadLibrary} />}
            {screen === "ask" && <Ask state={state} prefs={prefs} items={items} onOpen={open} go={go} />}
            {screen === "repeat" && <Repeat prefs={prefs} setPrefs={setPrefs} items={items} go={go} onChanged={refreshDue} />}
            {screen === "settings" && <Settings state={state} prefs={prefs} setPrefs={setPrefs} go={go} />}
            {screen === "licenses" && <Licenses />}
          </main>
        </div>
        {!prefs.toured && screen !== "setup" && (
          <Tour name={prefs.credit} mac={state.platform === "macos"} onDone={() => setPrefs({ ...prefs, toured: true })} />
        )}
        <EggLayer />
      </div>
    </I18nProvider>
  );
}
