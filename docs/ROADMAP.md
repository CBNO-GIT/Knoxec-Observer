# Observer: plan en wensenlijst

Ontwikkelaar: Ilias Belkhou. Bijgewerkt: 26 november 2026 (19:45).
Dit bestand beschrijft wat er al is, wat er nog moet komen en in welke volgorde. Er wordt niets gebouwd zonder akkoord van Ilias.

## Waarom Observer?

De naam komt van wat ik in de les zag. Veel studenten zaten er gewoon bij als observeerder: ze luisterden, maar er bleef weinig op papier. Ik wilde een assistent die ook observeert, maar er daarna iets bruikbaars van maakt.

Het begon met een opmerking van een klasgenoot. Hij zei dat een Mac-app met een gewone interface voor een AI die meeluistert geld zou kosten. Ik bluffte dat ik zo'n app meteen zelf zou maken en aan de klas zou geven. Iedereen mag eten van de fruitboom die ik geplant heb.

Ik snap de frustratie ook van mezelf. Ik ben lui: ik wil een les eerst in mijn hoofd verwerken en achteraf rustig nalezen, zonder tijdens de les te noteren. Noteren is multitasken. Je schrijft mee terwijl je luistert en eigenlijk een vraag wilt stellen, en bij sommige vakken gaat de leerstof daar gewoon te snel voor.

Als student-ondernemer en eigenaar van het merk CBNO, met Knoxec als cybersecuritytak, wilde ik dat Observer in dezelfde huisstijl past. De app blijft wel gratis. Alles draait lokaal op je eigen laptop, zonder account en zonder abonnement.

Positionering: gratis, lokaal en privé, voor Windows én Mac, gericht op studeren (en later andere rollen), Nederlands als eerste taal, geen account, offline na installatie.

## Wat er al werkt

- Tauri 2 + React/TypeScript + Tailwind (dark dashboard), Rust-kern in `core/`
- Installatiewizard: hardware-detectie, Whisper-model downloaden (SHA-256), Ollama installeren/starten, taalmodel ophalen
- Bestand transcriberen (mp3, m4a, wav, flac, ogg, mp4, mkv, webm)
- Live opnemen via microfoon: knippen op pauzes, zachte microfoons versterkt, waarschuwing bij te stil, pauzeren, doorgaan op andere pagina's
- Leerstof via Ollama (map-reduce voor lange lessen): samenvatting, kernbegrippen, uitleg per onderwerp, oefenvragen, "controleer dit nog"
- Nakijken en bewerken, export als PDF (Typst) of Markdown
- Versleutelde bibliotheek (ChaCha20-Poly1305, sleutel in keychain)
- Splash screen, eigen logo/icoon, auteur Ilias Belkhou, licentiepagina
- GPU via Vulkan (`--features vulkan`), Metal op Mac
- Welkomstflow bij de allereerste keer openen: taal (NL/EN) en rol, achteraf te wijzigen in Instellingen
- Hele interface in het Nederlands en Engels; ook de koppen en voettekst van PDF/Markdown volgen de app-taal
- Zes rollen met eigen woorden, AI-opdracht en exportsecties (beslissingen, actiepunten, citaten)
- Easter egg "cutiepromax" (roze thema)
- Live: knop "Belangrijk" (sneltoets B) en "Wat heb ik gemist?" (samenvatting laatste 5 minuten)
- Vaktermen per vak als Whisper-hint, ruisonderdrukking (RNNoise) als optie
- Oefenen in de app: flashcards en quiz (meerkeuze + open vragen met zelfcontrole)
- Export naar Word (.docx), Anki-kaartjes, ondertitels (.srt) en tekst met tijden
- Eigen notities typen tijdens live (met tijdstip); het taalmodel gebruikt ze als leidraad
- Zoeken in alle lessen (titels, leerstof, transcripten, eigen notities), ook via Ctrl/⌘ J
- Vak per les, scherm Vakken met studiegids: overzicht, begrippenlijst, proefexamen; export PDF/Word/Markdown
- Herhalen over dagen (spaced repetition, SM-2) met daglimiet voor nieuwe kaartjes
- Sjablonen: kleur, lettertype, kop-/voettekst, eigen logo en vaste secties; delen via .json
- Delen met klasgenoten op hetzelfde netwerk: code van 8 cijfers, SPAKE2 + ChaCha20-Poly1305, max. 3 foute pogingen, geen cloud
- Toegankelijkheid: leesweergave met OpenDyslexic/Atkinson Hyperlegible, lettergrootte, ruime spatiëring, achtergrondkleur; voorlezen met alleen lokale stemmen
- Licentie Apache-2.0 met LICENSE en NOTICE, © 2026 Ilias Belkhou in Over en Licenties, "Gemaakt met Observer van Ilias Belkhou" in exports
- Vragen stellen over al je lessen (chat met bronnen en tijdstip, alleen lokaal taalmodel)
- Audio terugspelen bij het transcript (opt-in, versleuteld, µ-law ±60 MB per uur), klik op een zin om te luisteren
- Dia's en documenten bij een les (PDF, PowerPoint .pptx, Word .docx, txt/md) als extra context voor het taalmodel
- MCP-server: Claude Desktop en andere MCP-apps kunnen je lessen lezen en doorzoeken (alleen lezen, lokaal, standaard uit)
- Meerdere rollen tegelijk: per opname kiezen wat er gemaakt wordt
- Systeemgeluid opnemen (Teams, Zoom, video), apart of gemengd met de microfoon: Windows via WASAPI-loopback, macOS 14.6+ via Core Audio taps zonder extra driver (nog te testen op een echte Mac); oudere Macs via BlackHole
- Sprekerherkenning (experimenteel): sprekers krijgen een nummer en een zelfgekozen naam
- Lessenrooster via ICS-link of -bestand: vak wordt ingevuld en een melding "Live opnemen" verschijnt als een les begint
- Sjablonen: Word-huisstijl importeren (kleur, lettertype, kop- en voettekst, logo), sjabloon per vak, voorbeeldweergave
- Notion en Todoist met je eigen sleutel (versleuteld bewaard): notities als subpagina, actiepunten als taken
- Vijf talen voor de app: Nederlands, Engels, Frans, Duits en Arabisch (van rechts naar links); ook exportkoppen, datums en foutmeldingen uit Rust
- Producttour voor nieuwe gebruikers (opnieuw te starten in Instellingen → Over)
- Opstartanimatie in de stijl van de Knoxec-site: patroon, streep en brein bouwen zich op met een scanlijn

## Fase 0: de basis stabiel krijgen (eerst)

- [x] Vulkan-build op Windows werkt (oplossing lang pad: `setx CARGO_TARGET_DIR "A:\ot"`)
- [x] Log toont `using Vulkan0 backend` op de NVIDIA GeForce GTX 1650
- [x] Live opnemen blijft zinnen geven tot het einde (fix: geen vorige tekst meer als context)
- [ ] Whisper large-v3-turbo testen nu de GPU meedoet; vaktermen via het veld "Vak of onderwerp" (bv. SIEM werd "seam")
- [ ] Live opnemen 1–2 minuten testen met large-v3-turbo: snelheid, kwaliteit Nederlands
- [ ] Taalmodel kiezen op basis van test (Qwen3 4B vs 8B) en Whisper-model (small vs large-v3-turbo)
- [ ] Installatiebestand maken (`npm run tauri build -- --features vulkan`), komt in `A:\ot\release\bundle\nsis\`
- [ ] GitHub-repo (publiek) + Releases voor de klas
- [ ] Op een Mac testen: systeemgeluid op macOS 14.6+ (toestemmingsvenster, geluid blijft hoorbaar), en of de app nog opent op een oudere macOS (12 of 13)
- [ ] GitHub Actions-workflow aanpassen:
  - korte target-map op Windows (`CARGO_TARGET_DIR`), anders faalt whisper.cpp op het 260-tekens-pad
  - LLVM/libclang en Vulkan SDK installeren op de Windows-runner
  - twee Windows-varianten: met GPU (Vulkan) en zonder (reserve)
  - Mac (Apple Silicon + Intel) met Metal
  - Linux optioneel, nog niet getest
  - installatie-uitleg op de Releases-pagina (SmartScreen, Mac "rechtsklik → Open", `xattr -cr`)

## Welkomstflow bij de allereerste keer openen ✅ gebouwd

Alleen de allereerste keer dat Observer ooit op een computer opent (daarna nooit meer, ook niet na een update). Direct na het splash screen, vóór de installatiewizard:

1. **Taal van de app** kiezen (zie "Taalkeuze voor de app")
2. **Rol** kiezen (zie "Rollen")
3. Daarna de installatiewizard, alleen als er iets ontbreekt

Beide keuzes zijn achteraf te wijzigen in Instellingen. Technisch: een vlag `onboarded` in `prefs.json` (app-datamap); zolang die ontbreekt, toont de app de welkomstflow. Wie Observer al gebruikte, krijgt de flow niet (bestaande voorkeuren worden overgenomen).

## Taalkeuze voor de app (language switcher) ✅ NL/EN/FR/DE/AR gebouwd

Gebouwd: `src/i18n.tsx` (Nederlands is de brontaal, `t("…")`), `src/i18n-en.ts`, `i18n-fr.ts`, `i18n-de.ts` en `i18n-ar.ts`, controle met `python scripts/check-i18n.py` (alle talen). Vaste foutmeldingen uit Rust worden in de app vertaald. Arabisch zet de app van rechts naar links (zijbalk rechts, logische marges), PDF en Word ook. Ontbreekt een vertaling, dan toont de app het Engels.

Nog open: Franse, Duitse en Arabische vertalingen laten nalezen door iemand die de taal goed kent (gemaakt door Claude); eigen splash per taal.


- De hele interface vertaalbaar: menu's, knoppen, meldingen, wizard, foutmeldingen
- Kiezen bij de allereerste keer openen (stap 1 van de welkomstflow) en altijd wijzigen in Instellingen
- Voorselectie op basis van de taal van het besturingssysteem
- Startset: Nederlands, Engels; later Frans, Duits, Arabisch (Arabisch vraagt rechts-naar-links-opmaak)
- Los van de taal van de les (Whisper) en de taal van de output (leerstof); de output volgt standaard de app-taal maar is apart te kiezen
- Ook PDF/Markdown-koppen ("Samenvatting", "Kernbegrippen" …) in de gekozen taal
- Splash screen: nu Engels ("Your note-taking assistant"); eventueel per taal een eigen versie of taalneutraal maken
- Technisch: vertaalbestanden per taal (bv. `src/i18n/nl.json`, `en.json`), alle teksten via een vertaalfunctie i.p.v. vast in de code; Rust-foutmeldingen via codes die de interface vertaalt

## Rollen (stap 2 van de welkomstflow) ✅ gebouwd

Gebouwd: `src/roles.ts`, `core/src/profile.rs`, rol per opname bewaard, editors voor beslissingen/actiepunten/citaten in Nakijken, meerdere rollen tegelijk, SRT-export, flashcards.


**Gedrag**
- Bij de allereerste keer openen, na de taalkeuze: "Waarvoor ga je Observer gebruiken?" met keuzekaarten (icoon + korte uitleg).
- Niet in de installatiewizard. De wizard komt daarna, en alleen als er iets ontbreekt.
- Achteraf wijzigen in Instellingen. Iemand kan meerdere rollen hebben.

**Rollen en wat Observer per rol maakt**

| Rol | Neemt op | Output |
|---|---|---|
| Student | lessen | leerstof, kernbegrippen, oefenvragen (later flashcards) |
| Docent | eigen lessen, vakvergaderingen | lesverslag voor afwezigen, toetsvragen, samenvatting |
| Werknemer | vergaderingen, calls | notulen, beslissingen, actiepunten (wie/wat/deadline), open vragen |
| Onderzoeker / journalist | interviews | transcript met tijdcodes, belangrijkste citaten, thema's |
| Content creator | video's, podcasts | ondertitels (SRT), shownotes, hoofdstukken met tijdcodes |
| Anders | alles | algemene samenvatting en kernpunten |

Bewust weggelaten: zorgverlener (patiëntgesprekken = gevoelige gezondheidsgegevens). Eventueel later met duidelijke waarschuwing.

**Wat per rol verandert**
- Woorden in de app ("Nieuwe les" → "Nieuwe vergadering" / "Nieuw interview")
- AI-opdracht en JSON-structuur van het resultaat
- Koppen in PDF/Markdown (bv. "Oefenvragen" vs "Toetsvragen", "Controleer dit nog" vs "Open vragen")
- Standaardinstellingen (exportformaat, zichtbare knoppen)

**Technische aanpak (voorstel)**
- `src/roles.ts`: per rol id, naam, icoon, uitleg, zelfstandig naamwoord (les/vergadering/interview/opname), labels
- `Prefs.role`; geen rol → welkomstscherm
- `core/src/notes.rs`: `NotesOptions.profile`; prompts en schema per rol; `Notes` krijgt extra optionele velden: `decisions`, `action_items {task, owner, deadline}`, `quotes {quote, context}`, en `profile` zodat export de juiste koppen kiest
- `core/src/pdf.rs` en `markdown.rs`: nieuwe secties renderen als ze niet leeg zijn
- `src/screens/Review.tsx`: editors voor de nieuwe velden, alleen tonen wat bij de rol hoort
- Nieuw exportformaat SRT uit het transcript (handig voor alle rollen)

## Sjablonen (templates) voor de opmaak ✅ gebouwd

Gebouwd: opmaak (accentkleur, boek- of schreefloze letter, koptekst, voettekst, eigen logo of geen logo) en inhoud (vaste secties met instructie) in één sjabloon. Drie ingebouwde sjablonen om te dupliceren. Delen via importeren/exporteren als .json. Geldt voor PDF en Word. Ook gebouwd: huisstijl uit een Word-document (.docx) overnemen, sjabloon per vak koppelen, voorbeeldweergave.


Idee van Ilias: een eigen sjabloon invoegen dat Observer gebruikt voor de opmaak van de output.

Twee soorten, eventueel apart in te stellen:
1. **Opmaaksjabloon**: hoe de PDF/Markdown/Word eruitziet: logo, kleuren, lettertype, kop- en voettekst, voorblad, bv. de huisstijl van de school of het bedrijf
2. **Inhoudssjabloon**: welke secties er moeten komen en in welke volgorde, bv. het verplichte verslagformaat van een vak, of notulen volgens het bedrijfsmodel. Observer geeft deze structuur mee aan de AI-opdracht.

**Gedrag**
- Sjabloon importeren via Instellingen (en eventueel bij een vak of rol koppelen)
- Ingebouwde standaardsjablonen per rol (student, docent, werknemer …) als vertrekpunt
- Voorbeeldweergave voordat je het sjabloon gebruikt
- Sjablonen exporteren en delen met klasgenoten of collega's

**Technische opties (nog te kiezen)**
- Markdown met plaatshouders, bv. `{{title}}`, `{{summary}}`, `{{#questions}}…{{/questions}}`: eenvoudig, ook voor niet-programmeurs
- Typst-sjabloon voor de PDF: de PDF-motor is al Typst, dus volledige controle over de opmaak
- Word-sjabloon (.docx) met plaatshouders: herkenbaar voor docenten en bedrijven, meer werk
- Inhoudssjabloon als eenvoudige lijst secties met korte instructie per sectie
- Veiligheid: sjablonen bevatten geen uitvoerbare code; plaatshouders worden ingevuld als tekst (zelfde aanpak als nu in `pdf.rs`)

**Open vragen voor Ilias**
- Welk formaat hebben de sjablonen die je nu al gebruikt (Word, PDF, iets anders)?
- Moet een sjabloon per vak of per rol gekoppeld kunnen worden?

## Koppelingen (integraties)

Idee van Ilias: koppelingen met MCP en met agenda's.

**Stand:** ✅ MCP-server, ✅ lessenrooster via ICS, ✅ Notion, ✅ Todoist. Google Agenda, Outlook, OneNote en Google Drive voorlopig overgeslagen (keuze van Ilias). Observer als MCP-client nog niet.

**Uitgangspunt: lokaal blijft de standaard.** Elke koppeling staat standaard uit, je zet ze zelf aan, en de app toont duidelijk wat er de computer verlaat. Toegangssleutels (OAuth-tokens) komen in de keychain, net als de versleutelingssleutel.

### MCP (Model Context Protocol)

1. **Observer als MCP-server** (belangrijkste): andere AI-apps (Claude Desktop, Claude Code, andere MCP-clients) kunnen je lessen lokaal raadplegen, bijvoorbeeld:
   - "Zoek in mijn lessen cybersecurity naar SIEM"
   - "Maak een samenvatting van alle lessen van deze week"
   - "Maak oefenvragen over les 3 en 4"
   Tools (voorstel): `list_lessons`, `get_lesson`, `search_lessons`, `get_notes`, `export_lesson`. Lokaal via stdio, alleen-lezen als standaard; schrijven (bv. notities bijwerken) pas na expliciete toestemming.
2. **Observer als MCP-client** (later): Observer gebruikt zelf MCP-servers, bijvoorbeeld om leerstof rechtstreeks naar Notion, Google Drive of een takenlijst te sturen.

### Agenda's

- **Google Agenda, Outlook/Microsoft 365, Apple Agenda**, en elke agenda met een **ICS-link** (bv. een lessenrooster dat als ICS te exporteren is)
- Wat het oplevert:
  - lessen en vergaderingen krijgen automatisch de juiste titel en het juiste vak
  - melding "Je les Netwerken begint, live opnemen?" (nooit automatisch opnemen zonder klik)
  - vakdossiers vullen zichzelf op basis van het rooster
  - de vakken uit je rooster worden automatisch de Whisper-hint (vaktermen)
  - voor werknemers: actiepunten uit notulen als taak of afspraak in de agenda zetten (alleen na bevestiging)

### Andere koppelingen (ideeën)

- Exporteren naar **Notion, Obsidian, OneNote, Google Drive, OneDrive**
- **Anki** (flashcards)
- Taken: **Todoist, Microsoft To Do**, takenlijst in Notion (actiepunten van werknemers)
- Eventueel later: schoolplatformen, als die een open koppeling of ICS-export aanbieden

### Aandachtspunten

- Privacy en vertrouwen: een koppeling met een clouddienst stuurt gegevens naar die dienst; altijd vooraf melden
- Toegangsrechten zo klein mogelijk houden (bv. agenda alleen lezen)
- Elke koppeling apart aan/uit en verwijderbaar in Instellingen
- MCP-server: alleen lokaal bereikbaar, geen netwerkpoort open zetten

## Easter egg: "cutiepromax" ✅ gebouwd

Gekozen: blijft roze tot je het opnieuw typt (ook na herstart), met een korte melding. Alleen kleuren (`html.cutie` in `styles.css`).


- Typ `cutiepromax` in de zoekbalk (Ctrl/⌘ J) → de hele interface wordt roze
- Technisch eenvoudig: een extra thema (roze tinten voor achtergrond, panelen, randen, knoppen, accenten) dat het donkere thema tijdelijk vervangt
- Uitwerken (te beslissen):
  - blijft het roze tot je het opnieuw typt, of tot de app herstart?
  - kleine extra's: roze splash, hartjes bij de volumemeter, een melding "cutiepromax geactiveerd"
  - niet vermelden in de app of de readme, zodat het een verrassing blijft
- Mag nooit iets breken: alleen kleuren, geen andere functies

## Naamsvermelding en auteurschap (Ilias Belkhou)

Wens van Ilias: zijn naam moet vast aan het programma blijven en mag niet te wijzigen zijn.

**Wat technisch kan**
- De auteursnaam staat vast in de code (`src/brand.ts`, `tauri.conf.json`, Cargo.toml), niet als instelling: gebruikers kunnen hem in de app niet wijzigen (is nu al zo)
- Naam tonen op vaste plekken: Over-pagina, Licenties, eigenschappen van het .exe-bestand, voettekst export, eventueel splash of zijbalk
- Code-signing op naam van Ilias (later): bewijst welke installers echt van hem komen

**Wat technisch níét kan**
- Bij open source kan niemand technisch voorkomen dat iemand de code aanpast, ook de naam niet. Bescherming komt van licentie en recht, niet van code.

**Juridisch (geen juridisch advies, laten nakijken)**
- In België ontstaat auteursrecht automatisch; het recht op naamsvermelding is onvervreemdbaar
- Licentie kiezen voor de repo. MIT of Apache-2.0 verplichten iedereen die de code gebruikt de copyrightvermelding (`Copyright (c) 2026 Ilias Belkhou`) te behouden. Apache-2.0 heeft daarnaast een NOTICE-bestand dat mee moet
- Alternatief: geen open source ("alle rechten voorbehouden"), dan mag niemand de code hergebruiken, maar verlies je het voordeel "controleerbaar privé"
- Onzeker: de auteursrechtelijke bescherming van code die grotendeels met AI geschreven is. Concept, ontwerp, logo, naam en teksten zijn duidelijk van Ilias
- Bewijs van auteurschap: GitHub-geschiedenis met datums, releases op zijn account
- Merknaam "Observer": eventueel later merkonderzoek/registratie (zie Merk en presentatie)

**Taken**
- [x] `LICENSE` (Apache-2.0) met copyrightregel op naam van Ilias Belkhou
- [x] `NOTICE` met "Observer, ontworpen en ontwikkeld door Ilias Belkhou"
- [x] Copyrightregel in de Over-pagina en Licenties; in exports "Gemaakt met Observer van Ilias Belkhou" (geen © op de inhoud, die is van de gebruiker)
- [ ] Code-signing op naam van Ilias (later)

## Optioneel idee: "Observer Core" als bibliotheek

Observer is een applicatie, geen framework: hij is gebouwd óp frameworks (Tauri, React, Tailwind). Wil Ilias later iets framework-achtigs maken, dan kan de kern (`core/`: lokale transcriptie, live opnemen, leerstof via een lokaal taalmodel, PDF/Markdown, versleutelde opslag) een losse, gedocumenteerde Rust-bibliotheek worden die andere ontwikkelaars kunnen gebruiken (bv. op crates.io). Pas zinvol als de app zelf stabiel is.

## Fase 1: alles wat de concurrenten ook kunnen

| Functie | Komt van | Moeilijkheid |
|---|---|---|
| ✅ Zelf notities typen tijdens de les, AI neemt ze mee | Granola, Glean | gebouwd |
| ✅ Knop "belangrijk" / bladwijzer tijdens live (sneltoets B) | Otter | gebouwd |
| ✅ Flashcards en quizmodus | studie-apps | gebouwd |
| ✅ Zoeken in al je lessen en vragen stellen over al je lessen (chat) | Otter, Granola | gebouwd |
| ✅ Audio terugspelen gekoppeld aan transcript (opt-in, versleuteld) | MacWhisper, Notability | gebouwd |
| ✅ Dia's / PDF importeren bij een les | Glean | gebouwd |
| ✅ Systeemgeluid opnemen (Teams/Zoom) | Glean | gebouwd: Windows, macOS 14.6+ (Core Audio taps, nog testen op een Mac); oudere Macs via BlackHole |
| ✅ Ruisonderdrukking (RNNoise, optie in Instellingen) | Glean | gebouwd |
| ✅ Eigen woordenlijst per vak (Whisper-hint) | Otter | gebouwd |
| ✅ Export naar SRT en Word (+ Anki, tekst met tijden) | MacWhisper | gebouwd |
| ✅ Sprekerherkenning (experimenteel, op stemklank) | Otter, MacWhisper | gebouwd |

## Fase 2: wat de anderen niet hebben

1. ✅ "Wat heb ik gemist?"-knop: tijdens live één klik → samenvatting van de laatste 5 minuten (lokaal). Gebouwd.
2. ✅ Vakdossier en examenpakket: alle lessen van een vak samen tot één studiegids met begrippenlijst en proefexamen (PDF, Word, Markdown). Gebouwd.
3. ✅ Ingebouwde spaced repetition (zoals Anki), lokaal, met export naar Anki. Gebouwd: scherm Herhalen, SM-2, daglimiet, filter per vak.
4. ✅ Delen in de klas zonder cloud, versleuteld (SPAKE2 + ChaCha20-Poly1305). Gebouwd. Let op: school-wifi met "client isolation" blokkeert toestellen onderling; dan een hotspot gebruiken.
5. ✅ Toegankelijkheid: dyslexievriendelijke weergave, voorlezen met lokale stem. Gebouwd (voorlezen werkt op Windows en Mac, niet op Linux).
6. Volledig open source en controleerbaar privé.

## Niet doen (bewuste keuze)

- Mobiele app: AI te zwaar voor een gsm, cloudversie botst met het idee.
- Live samenwerken via de cloud: punt 4 van fase 2 is het lokale alternatief.

## Beveiliging (Ilias, later, eigen cybersec-inbreng)

- [ ] Threat model: aanvallers (laptop in andermans handen, malware, netwerk), wat wel/niet beschermd is
- [ ] Bekende zwakke plekken:
  - geëxporteerde PDF/MD zijn niet versleuteld
  - elk programma als dezelfde Windows-gebruiker kan de keychain-sleutel opvragen
  - Ollama-installer heeft geen vaste controlesom → Authenticode-handtekening van `OllamaSetup.exe` controleren vóór starten
  - Ollama luistert op localhost zonder authenticatie
- [ ] `cargo audit` en `npm audit`, eventueel in GitHub Actions
- [ ] `SECURITY.md`: wat beschermd is, wat niet, hoe kwetsbaarheden melden

## Merk en presentatie

- [x] README met het verhaal "Waarom Observer?", alle functies en installatie-uitleg (versie 0.2.0)
- [ ] GitHub-repo "Knoxec-Observer" (publiek) en eerste release met tag `v0.2.0`
- [ ] Optioneel: "Ontwikkelaar: Ilias Belkhou" onderaan in de zijbalk of klein op het splash screen
- [ ] Vereenvoudigd icoon voor kleine formaten (16–32 px): alleen brein + microfoon, zonder fleur-de-lis-details
- [ ] Taal kiezen: splash zegt "Your note-taking assistant" (Engels), app is Nederlands. Later eventueel Engelse app-versie.
- [ ] Naam "Observer" is generiek: merkonderzoek doen vóór iets commercieels
- [ ] Windows-ondertekening via SignPath Foundation (gratis voor open source): workflow, hulpscript en Code signing policy staan klaar. Nog te doen: aanvraag indienen, en na goedkeuring de instellingen in GitHub zetten.
- [ ] Mac-ondertekening (betalend Apple Developer Program) pas als het groter wordt
- [ ] Microsoft Store (gratis, Microsoft ondertekent, werkt met Smart App Control): MSIX-pakket, privacybeleid en uitleg staan klaar (docs/MICROSOFT-STORE.md). Nog te doen: lokaal testen, account maken, naam reserveren, indienen.

## Ontwikkelomgeving Ilias (Windows)

- Project: `A:\observer-app\observer`
- Build-map: `A:\ot` (via `CARGO_TARGET_DIR`)
- Geïnstalleerd: Node 24, Rust, CMake 4.4, VS Build Tools (C++), LLVM (`LIBCLANG_PATH`), Vulkan SDK 1.4.363, Ollama
- Laptop: 16 kernen, 14 GB RAM, NVIDIA GeForce GTX 1650 + AMD Radeon (geïntegreerd), ingebouwde microfoon defect → externe microfoon via jack
- Na een update met nieuwe pakketten eerst `npm install`
- Starten: `npm run tauri dev -- --features vulkan`
- Installer: `npm run tauri build -- --features vulkan`, daarna de nieuwe installer uit `A:\ot\release\bundle\nsis\` installeren (anders opent het bureaubladicoon de oude versie)
