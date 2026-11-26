import { ExternalLink } from "lucide-react";
import { BRAND } from "../brand";
import { Alert, Badge, Card, PageHeader } from "../components/ui";
import { useI18n } from "../i18n";

const PARTS: [string, string, string][] = [
  ["whisper.cpp", "MIT", "github.com/ggml-org/whisper.cpp"],
  ["OpenAI Whisper (modellen)", "MIT", "github.com/openai/whisper"],
  ["whisper-rs", "Unlicense", "github.com/tazz4843/whisper-rs"],
  ["Tauri", "MIT / Apache-2.0", "tauri.app"],
  ["Ollama", "MIT", "ollama.com"],
  ["Qwen3 (standaard taalmodel)", "Apache-2.0", "ollama.com/library/qwen3"],
  ["Typst (PDF-engine)", "Apache-2.0", "typst.app"],
  ["Symphonia (audio)", "MPL-2.0", "github.com/pdeljanov/Symphonia"],
  ["cpal (microfoon)", "Apache-2.0", "github.com/RustAudio/cpal"],
  ["nnnoiseless / RNNoise (ruisonderdrukking)", "BSD-3-Clause", "github.com/jneem/nnnoiseless"],
  ["React", "MIT", "react.dev"],
  ["Tailwind CSS", "MIT", "tailwindcss.com"],
  ["Lucide (iconen)", "ISC", "lucide.dev"],
  ["Geist (lettertype)", "OFL-1.1", "vercel.com/font"],
  ["OpenDyslexic (lettertype)", "OFL-1.1", "opendyslexic.org"],
  ["Atkinson Hyperlegible (lettertype)", "OFL-1.1", "brailleinstitute.org/freefont"],
  ["spake2 (veilig delen)", "MIT / Apache-2.0", "github.com/RustCrypto/PAKEs"],
];

export default function Licenses() {
  const { t } = useI18n();
  return (
    <div>
      <PageHeader
        title={t("Licenties")}
        description={t("{name} is ontworpen en ontwikkeld door {author} en gebouwd op open-source software. De auteursrechten van die onderdelen blijven bij hun makers.", { name: BRAND.name, author: BRAND.author })}
      />
      <Card className="mb-4 px-4 py-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <div className="text-[13px] font-medium">{BRAND.name} · © 2026 {BRAND.author}</div>
            <div className="text-xs text-muted">{t("Uitgebracht onder de Apache License 2.0. Bij hergebruik moeten de naamsvermelding en het NOTICE-bestand behouden blijven.")}</div>
          </div>
          <Badge tone="solid">Apache-2.0</Badge>
        </div>
      </Card>
      <Card className="mb-4 overflow-hidden">
        <table className="w-full text-[13px]">
          <thead>
            <tr className="border-b border-line text-start text-xs text-muted">
              <th className="px-4 py-2 font-medium">{t("Onderdeel")}</th>
              <th className="px-4 py-2 font-medium">{t("Licentie")}</th>
              <th className="px-4 py-2 font-medium">{t("Bron")}</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-line">
            {PARTS.map(([n, l, u]) => (
              <tr key={n}>
                <td className="px-4 py-2">{t(n)}</td>
                <td className="px-4 py-2"><Badge>{l}</Badge></td>
                <td className="px-4 py-2 text-xs text-muted"><span className="inline-flex items-center gap-1">{u} <ExternalLink className="size-3" /></span></td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>
      <div className="space-y-2">
        <Alert>{t("De volledige licentieteksten staan in LICENSE, NOTICE en THIRD_PARTY_LICENSES.md bij de app. Gebruik je een ander taalmodel, lees dan eerst de licentie van dat model.")}</Alert>
        <Alert tone="warning">{t("Deze app wordt geleverd zoals hij is, zonder garantie. Het taalmodel kan fouten maken of dingen verzinnen. Controleer het resultaat altijd zelf.")}</Alert>
      </div>
    </div>
  );
}
