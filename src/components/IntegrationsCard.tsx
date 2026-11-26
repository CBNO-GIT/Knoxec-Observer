import { useEffect, useState } from "react";
import { CheckCircle2, ExternalLink, LoaderCircle, Plug, Trash2 } from "lucide-react";
import { api, errText } from "../api";
import { useI18n } from "../i18n";
import type { IntegrationStatus } from "../types";
import { Alert, Button, Card, CardHeader, Input } from "./ui";

type Kind = "notion" | "todoist";

/** Notion en Todoist koppelen met een eigen sleutel. De sleutels worden versleuteld bewaard, nooit in prefs.json. */
export default function IntegrationsCard() {
  const { t } = useI18n();
  const [status, setStatus] = useState<IntegrationStatus>({ notion: false, todoist: false });
  const [notionToken, setNotionToken] = useState("");
  const [notionPage, setNotionPage] = useState("");
  const [todoistToken, setTodoistToken] = useState("");
  const [busy, setBusy] = useState<Kind | null>(null);
  const [msg, setMsg] = useState<{ kind: Kind; ok: boolean; text: string } | null>(null);

  const load = () => api.integrationsStatus().then(setStatus).catch(() => {});
  useEffect(() => { load(); }, []);

  async function run(kind: Kind, fn: () => Promise<void>, ok: string) {
    setBusy(kind);
    setMsg(null);
    try {
      await fn();
      setMsg({ kind, ok: true, text: ok });
      load();
    } catch (e) {
      setMsg({ kind, ok: false, text: errText(e) });
    } finally {
      setBusy(null);
    }
  }

  const connectNotion = () =>
    run("notion", async () => {
      await api.setNotion(notionToken, notionPage);
      setNotionToken("");
      setNotionPage("");
    }, t("Notion is gekoppeld."));
  const connectTodoist = () =>
    run("todoist", async () => {
      await api.setTodoist(todoistToken);
      setTodoistToken("");
    }, t("Todoist is gekoppeld."));
  const disconnect = (kind: Kind) => run(kind, () => api.clearIntegration(kind), t("Ontkoppeld."));

  const help = (url: string, text: string) => (
    <button type="button" className="inline-flex items-center gap-1 text-white underline-offset-2 hover:underline" onClick={() => api.openLink(url).catch(() => {})}>
      {text} <ExternalLink className="size-3" />
    </button>
  );
  const note = (kind: Kind) => msg?.kind === kind && <Alert tone={msg.ok ? "success" : "danger"}>{msg.text}</Alert>;
  const linked = (kind: Kind, label: string) => (
    <div className="flex items-center gap-2 text-xs text-muted">
      <CheckCircle2 className="size-4 text-white" /> {label}
      <Button size="sm" variant="ghost" className="ms-auto" disabled={busy === kind} onClick={() => disconnect(kind)}><Trash2 /> {t("Ontkoppelen")}</Button>
    </div>
  );

  return (
    <Card>
      <CardHeader
        icon={Plug}
        title={t("Koppelingen")}
        description={t("Stuur je notities naar Notion of je actiepunten naar Todoist, met je eigen sleutel. De sleutel wordt versleuteld op deze computer bewaard. Er gaat alleen iets naar buiten als jij op exporteren klikt.")}
      />
      <div className="divide-y divide-line">
        <div className="space-y-2.5 p-4">
          <div className="text-[13px] font-medium text-white">Notion</div>
          {status.notion ? linked("notion", t("Gekoppeld. Nieuwe notities komen als subpagina onder je gekozen pagina.")) : (
            <form className="space-y-2" onSubmit={(e) => { e.preventDefault(); connectNotion(); }}>
              <p className="text-xs leading-relaxed text-muted">
                {t("Maak een interne integratie en kopieer de sleutel. Open daarna in Notion de pagina waar je notities moeten komen, kies ••• → Connections en voeg je integratie toe.")}{" "}
                {help("https://www.notion.so/profile/integrations", t("Integratie maken"))}
              </p>
              <Input type="password" autoComplete="off" spellCheck={false} value={notionToken} placeholder={t("Integratiesleutel (ntn_…)")} onChange={(e) => setNotionToken(e.target.value)} />
              <div className="flex gap-2">
                <Input value={notionPage} spellCheck={false} placeholder={t("Link van de Notion-pagina")} onChange={(e) => setNotionPage(e.target.value)} />
                <Button type="submit" variant="primary" disabled={busy === "notion" || !notionToken.trim() || !notionPage.trim()}>
                  {busy === "notion" && <LoaderCircle className="animate-spin" />} {t("Koppelen")}
                </Button>
              </div>
            </form>
          )}
          {note("notion")}
        </div>
        <div className="space-y-2.5 p-4">
          <div className="text-[13px] font-medium text-white">Todoist</div>
          {status.todoist ? linked("todoist", t("Gekoppeld. Actiepunten komen in je Inbox.")) : (
            <form className="space-y-2" onSubmit={(e) => { e.preventDefault(); connectTodoist(); }}>
              <p className="text-xs leading-relaxed text-muted">
                {t("Je vindt je API-sleutel in Todoist onder Instellingen → Koppelingen → Ontwikkelaar.")}{" "}
                {help("https://app.todoist.com/app/settings/integrations/developer", t("Sleutel opzoeken"))}
              </p>
              <div className="flex gap-2">
                <Input type="password" autoComplete="off" spellCheck={false} value={todoistToken} placeholder={t("API-sleutel")} onChange={(e) => setTodoistToken(e.target.value)} />
                <Button type="submit" variant="primary" disabled={busy === "todoist" || !todoistToken.trim()}>
                  {busy === "todoist" && <LoaderCircle className="animate-spin" />} {t("Koppelen")}
                </Button>
              </div>
            </form>
          )}
          {note("todoist")}
        </div>
      </div>
    </Card>
  );
}
