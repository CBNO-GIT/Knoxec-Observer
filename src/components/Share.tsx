import { useEffect, useState } from "react";
import { CircleCheck, Download, ExternalLink, LoaderCircle, LockKeyhole, Share2, ShieldCheck, TriangleAlert, Wifi, X } from "lucide-react";
import { api, errText, onShare, type ShareEvent } from "../api";
import { BRAND } from "../brand";
import { useI18n } from "../i18n";
import type { Item } from "../types";
import { Alert, Button, Input, Label } from "./ui";

export function Modal({ title, icon: Icon, onClose, children }: { title: string; icon: typeof Share2; onClose: () => void; children: React.ReactNode }) {
  useEffect(() => {
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") onClose(); };
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  }, [onClose]);
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-6" onMouseDown={onClose}>
      <div className="w-full max-w-lg rounded-xl border border-line bg-panel shadow-2xl" onMouseDown={(e) => e.stopPropagation()}>
        <div className="flex items-center gap-2 border-b border-line px-4 py-3">
          <Icon className="size-4 text-muted" />
          <div className="text-[13px] font-semibold">{title}</div>
          <button className="ms-auto text-faint hover:text-white" onClick={onClose}><X className="size-4" /></button>
        </div>
        <div className="space-y-4 p-4">{children}</div>
      </div>
    </div>
  );
}

// Uitleg over het delen, in het Nederlands of anders in het Engels.
const SHARING_DOCS = "https://github.com/CBNO-GIT/Knoxec-Observer/blob/main/docs/";

const SecurityNote = () => {
  const { t, lang } = useI18n();
  const docs = SHARING_DOCS + (lang === "nl" ? "SHARING.nl.md" : "SHARING.md");
  return (
    <div className="flex gap-2.5 rounded-md border border-emerald-900/50 bg-emerald-950/20 px-3 py-2.5 text-xs text-emerald-200/90">
      <ShieldCheck className="mt-0.5 size-4 shrink-0 text-emerald-400" />
      <div className="space-y-1">
        <div className="font-semibold text-emerald-300">{BRAND.sharing}</div>
        <div>{t("Rechtstreeks van computer naar computer, zonder cloud. Versleuteld met ChaCha20-Poly1305; de sleutel komt uit de code via SPAKE2. Wie meeluistert op het netwerk ziet alleen onleesbare gegevens en kan de code niet achterhalen.")}</div>
        <button type="button" className="inline-flex items-center gap-1 text-emerald-300 underline-offset-2 hover:underline" onClick={() => api.openLink(docs).catch(() => {})}>
          {t("Hoe werkt het?")} <ExternalLink className="size-3" />
        </button>
      </div>
    </div>
  );
};

/** Delen: toont een code die de ontvanger intypt. */
export function ShareDialog({ id, title, hasOwnNotes, defaultFrom, onClose }: { id: string; title: string; hasOwnNotes: boolean; defaultFrom: string; onClose: () => void }) {
  const { t, r } = useI18n();
  const [withTranscript, setWithTranscript] = useState(false);
  const [withOwn, setWithOwn] = useState(false);
  const [info, setInfo] = useState<{ code: string; addresses: string[] } | null>(null);
  const [event, setEvent] = useState<ShareEvent | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const un = onShare(setEvent);
    return () => { un.then((f) => f()); api.shareStop().catch(() => {}); };
  }, []);

  async function start() {
    setError(null);
    setEvent(null);
    try {
      setInfo(await api.shareStart(id, withTranscript, withOwn, defaultFrom.trim() || null));
    } catch (e) {
      setError(errText(e));
    }
  }

  const done = event?.state === "sent";
  const ended = done || event?.state === "failed" || event?.state === "stopped";

  return (
    <Modal title={t("Delen op hetzelfde netwerk")} icon={Share2} onClose={onClose}>
      <div className="text-[13px]"><span className="text-muted">{r.item.charAt(0).toUpperCase() + r.item.slice(1)}:</span> <span className="font-medium">{title}</span></div>
      {!info ? (
        <>
          <div className="space-y-2">
            <label className="flex items-center gap-2 text-[13px]">
              <input type="checkbox" className="size-4 accent-white" checked={withTranscript} onChange={(e) => setWithTranscript(e.target.checked)} />
              {t("Ook het volledige transcript meesturen")}
            </label>
            {hasOwnNotes && (
              <label className="flex items-center gap-2 text-[13px]">
                <input type="checkbox" className="size-4 accent-white" checked={withOwn} onChange={(e) => setWithOwn(e.target.checked)} />
                {t("Ook mijn eigen notities meesturen")}
              </label>
            )}
            <p className="text-xs text-faint">{t("De audio wordt nooit gedeeld. De ontvanger moet op hetzelfde (wifi-)netwerk zitten en Observer open hebben.")}</p>
          </div>
          <SecurityNote />
          {error && <Alert tone="danger" icon={TriangleAlert}>{error}</Alert>}
          <div className="flex justify-end gap-2">
            <Button onClick={onClose}>{t("Annuleren")}</Button>
            <Button variant="primary" onClick={start}><Share2 /> {t("Start delen")}</Button>
          </div>
        </>
      ) : (
        <>
          <div className="rounded-lg border border-line bg-elevated px-4 py-5 text-center">
            <div className="mb-1 text-xs text-muted">{t("Geef deze code aan de ontvanger")}</div>
            <div className="font-mono text-4xl font-semibold tracking-widest">{info.code}</div>
            <div className="mt-2 text-[11px] text-faint">{t("Zeg hem hardop of toon je scherm. Zet hem niet in een groepschat.")}</div>
            <div className="mt-3 text-xs text-muted">{t("De ontvanger klikt in Observer links op ‘Ontvangen’ en typt deze code in.")}</div>
          </div>
          <div className="flex items-center gap-2 text-[13px]">
            {done ? (
              <><CircleCheck className="size-4 text-emerald-400" /> {t("Verstuurd. De ontvanger heeft de {item} binnen.", { item: r.item })}</>
            ) : event?.state === "failed" || event?.state === "stopped" ? (
              <><TriangleAlert className="size-4 text-amber-400" /> {event.message}</>
            ) : (
              <><LoaderCircle className="size-4 animate-spin text-muted" /> {t("Wachten op de ontvanger…")}</>
            )}
          </div>
          {event?.state === "wrong_code" && (
            <Alert tone="warning" icon={TriangleAlert}>{t("Iemand probeerde een foute code. Nog {n} pogingen, daarna stopt het delen.", { n: event.left })}</Alert>
          )}
          {info.addresses.length > 0 && !ended && (
            <p className="flex items-start gap-1.5 text-xs text-faint">
              <Wifi className="mt-0.5 size-3.5 shrink-0" />
              {t("Vindt de ontvanger je niet automatisch? Laat dan dit adres invullen: {addr}", { addr: info.addresses.join(" of ") })}
            </p>
          )}
          <div className="flex justify-end gap-2">
            {ended ? <Button variant="primary" onClick={onClose}>{t("Sluiten")}</Button> : <Button onClick={onClose}>{t("Stoppen met delen")}</Button>}
          </div>
        </>
      )}
    </Modal>
  );
}

/** Ontvangen: code intypen, les komt in de bibliotheek. */
export function ReceiveDialog({ onClose, onReceived, translate }: {
  onClose: () => void;
  onReceived: (item: Item) => void;
  /** Zet de les in de taal van deze gebruiker. `language` = de naam van die taal, voor de melding. */
  translate?: { run: (item: Item) => Promise<Item>; language: string };
}) {
  const { t, r } = useI18n();
  const [code, setCode] = useState("");
  const [address, setAddress] = useState("");
  const [showAddress, setShowAddress] = useState(false);
  const [busy, setBusy] = useState(false);
  const [translating, setTranslating] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const digits = code.replace(/\D/g, "").slice(0, 8);
  const pretty = digits.length > 2 ? `${digits.slice(0, 2)}-${digits.slice(2)}` : digits;

  async function receive() {
    setBusy(true);
    setError(null);
    try {
      let item = await api.shareReceive(pretty, address.trim() || null);
      if (translate && item.notes) {
        // Andere taal dan de jouwe? Dan vertaalt het lokale taalmodel de notities. Lukt dat niet, dan blijft de les zoals ze is.
        setTranslating(true);
        item = await translate.run(item).catch(() => item);
      }
      onReceived(item);
    } catch (e) {
      setError(errText(e));
      setShowAddress(true);
    } finally {
      setBusy(false);
      setTranslating(false);
    }
  }

  return (
    <Modal title={t("Ontvangen")} icon={Download} onClose={onClose}>
      <form className="space-y-4" onSubmit={(e) => { e.preventDefault(); if (digits.length === 8) receive(); }}>
        <div>
          <Label>{t("Code")}</Label>
          <Input autoFocus value={pretty} placeholder="47-382915" inputMode="numeric" className="h-11 text-center font-mono text-2xl tracking-widest" onChange={(e) => setCode(e.target.value)} />
        </div>
        {showAddress ? (
          <div>
            <Label hint={t("optioneel")}>{t("Adres van de verzender")}</Label>
            <Input value={address} placeholder="192.168.1.5:50123" className="font-mono" onChange={(e) => setAddress(e.target.value)} />
            <p className="mt-1.5 text-xs text-faint">{t("Staat onder de code op het scherm van de verzender.")}</p>
          </div>
        ) : (
          <button type="button" className="text-xs text-muted underline underline-offset-2 hover:text-white" onClick={() => setShowAddress(true)}>{t("Adres zelf invullen")}</button>
        )}
        <SecurityNote />
        {error && <Alert tone="danger" icon={TriangleAlert}>{error}</Alert>}
        <div className="flex justify-end gap-2">
          <Button type="button" onClick={onClose}>{t("Annuleren")}</Button>
          <Button type="submit" variant="primary" disabled={busy || digits.length !== 8}>
            {busy ? <LoaderCircle className="animate-spin" /> : <LockKeyhole />} {translating && translate ? t("Vertalen naar {language}…", { language: translate.language }) : busy ? t("Zoeken en ophalen…") : t("Ophalen")}
          </Button>
        </div>
        <p className="text-center text-[11px] text-faint">{t("De {item} komt in je bibliotheek, versleuteld bewaard zoals je eigen {items}.", { item: r.item, items: r.items })}</p>
        {translate && <p className="-mt-2 text-center text-[11px] text-faint">{t("In een andere taal? Dan vertaalt het lokale taalmodel de {output} naar het {language}. Transcript en citaten blijven zoals ze zijn.", { output: r.output.toLowerCase(), language: translate.language })}</p>}
      </form>
    </Modal>
  );
}
