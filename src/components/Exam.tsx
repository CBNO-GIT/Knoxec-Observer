import { useEffect, useState } from "react";
import { CircleCheck, LoaderCircle, Power, TriangleAlert } from "lucide-react";
import { api, errText, liveApi, type ExamKind, type ExamReport } from "../api";
import { useI18n } from "../i18n";
import { practices } from "../roles";
import { Modal } from "./Share";
import { Alert, Button } from "./ui";

/** Examenmodus: Observer, Ollama en alles wat erbij hoort echt afsluiten, niet alleen het venster. */
export function ExamDialog({ onClose }: { onClose: () => void }) {
  const { t, role } = useI18n();
  const exam = practices(role);
  const title = exam ? t("Examenmodus") : t("Alles afsluiten");
  const [live, setLive] = useState(false);
  const [phase, setPhase] = useState<"ask" | "busy" | "done">("ask");
  const [report, setReport] = useState<ExamReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [left, setLeft] = useState(3);

  useEffect(() => {
    liveApi.status().then((s) => setLive(s.running)).catch(() => {});
  }, []);

  const clean = report !== null && report.still_running.length === 0;
  // Alles gestopt: na drie seconden sluit Observer vanzelf.
  useEffect(() => {
    if (phase !== "done" || !clean) return;
    if (left <= 0) {
      api.examQuit().catch(() => {});
      return;
    }
    const id = window.setTimeout(() => setLeft((n) => n - 1), 1000);
    return () => window.clearTimeout(id);
  }, [phase, clean, left]);

  async function run() {
    setPhase("busy");
    setError(null);
    try {
      setReport(await api.examPrepare());
      setPhase("done");
    } catch (e) {
      setError(errText(e));
      setPhase("ask");
    }
  }

  const stoppedText = (k: ExamKind) => (k === "ollama" ? t("Ollama en het taalmodel zijn gestopt") : t("De MCP-server van Observer is gestopt"));
  const runningName = (k: ExamKind) => (k === "ollama" ? "Ollama" : t("De MCP-server van Observer"));
  const quit = () => api.examQuit().catch(() => {});

  return (
    <Modal title={title} icon={Power} onClose={phase === "ask" ? onClose : () => {}}>
      {phase === "ask" && (
        <>
          <p className="text-[13px] text-muted">
            {exam
              ? t("Sluit Observer volledig af voor je examen. Toezichtsoftware kijkt welke programma's draaien en kan een programma dat opneemt of een taalmodel op de achtergrond als verdacht melden. Daarom stopt Observer alles, niet alleen het venster.")
              : t("Sluit Observer volledig af, samen met alles wat erbij hoort, niet alleen het venster.")}
          </p>
          <div>
            <div className="mb-1.5 text-xs font-medium">{t("Dit wordt gestopt:")}</div>
            <ul className="list-disc space-y-1 ps-5 text-[13px] text-muted">
              {live && <li className="text-white">{t("De opname die nu loopt. Die wordt eerst bewaard in je bibliotheek.")}</li>}
              <li>{t("Delen dat nog loopt")}</li>
              <li>{t("Ollama en het taalmodel, ook als een andere app Ollama gebruikt")}</li>
              <li>{t("De MCP-server van Observer, als die draait")}</li>
              <li>{t("Observer zelf")}</li>
            </ul>
          </div>
          <p className="text-xs text-faint">{t("Start je computer opnieuw op? Dan start Ollama vanzelf weer mee. Doe dit dan opnieuw.")}</p>
          {exam && <p className="text-xs text-faint">{t("Volg altijd de regels van je school voor het examen.")}</p>}
          {error && <Alert tone="danger" icon={TriangleAlert}>{error}</Alert>}
          <div className="flex justify-end gap-2">
            <Button onClick={onClose}>{t("Annuleren")}</Button>
            <Button variant="danger" onClick={run}><Power /> {t("Alles afsluiten")}</Button>
          </div>
        </>
      )}

      {phase === "busy" && (
        <div className="flex items-center gap-2 py-4 text-[13px] text-muted">
          <LoaderCircle className="size-4 animate-spin" /> {t("Afsluiten…")}
        </div>
      )}

      {phase === "done" && report && (
        <>
          <ul className="space-y-1.5 text-[13px]">
            {report.recording !== null && <li className="flex items-center gap-2"><CircleCheck className="size-4 shrink-0 text-emerald-400" /> {t("Opname bewaard: {title}", { title: report.recording })}</li>}
            {report.sharing && <li className="flex items-center gap-2"><CircleCheck className="size-4 shrink-0 text-emerald-400" /> {t("Delen gestopt")}</li>}
            {report.stopped.map((k) => (
              <li key={k} className="flex items-center gap-2"><CircleCheck className="size-4 shrink-0 text-emerald-400" /> {stoppedText(k)}</li>
            ))}
            {report.recording === null && !report.sharing && report.stopped.length === 0 && report.still_running.length === 0 && (
              <li className="flex items-center gap-2"><CircleCheck className="size-4 shrink-0 text-emerald-400" /> {t("Er draaide niets anders van Observer of Ollama.")}</li>
            )}
          </ul>
          {report.recording_lost && <Alert tone="warning" icon={TriangleAlert}>{t("De opname had geen herkende spraak en is niet bewaard.")}</Alert>}
          {clean ? (
            <>
              <p className="text-[13px] text-muted">{t("Observer sluit over {n} seconden.", { n: Math.max(left, 0) })}</p>
              <div className="flex justify-end">
                <Button variant="primary" onClick={quit}><Power /> {t("Nu afsluiten")}</Button>
              </div>
            </>
          ) : (
            <>
              <Alert tone="warning" icon={TriangleAlert}>
                {t("Dit draait nog: {list}. Sluit het via Taakbeheer (Windows) of Activiteitenweergave (Mac). Op Linux draait Ollama soms als systeemdienst: stop het dan met sudo systemctl stop ollama.", { list: report.still_running.map(runningName).join(", ") })}
              </Alert>
              <div className="flex justify-end">
                <Button variant="danger" onClick={quit}><Power /> {t("Observer toch afsluiten")}</Button>
              </div>
            </>
          )}
        </>
      )}
    </Modal>
  );
}
