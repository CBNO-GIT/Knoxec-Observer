# Observer

Gemaakt door Ilias Belkhou (CBNO, Knoxec).

Observer zet een les, vergadering of interview om in een transcript en maakt er leerstof van: een samenvatting, kernbegrippen, oefenvragen en kaartjes om te herhalen. Alles draait op je eigen laptop. Whisper (whisper.cpp) doet de spraakherkenning, Ollama het taalmodel en Typst de PDF. Er gaat geen audio of tekst naar de cloud.

Werkt op Windows en macOS, in het Nederlands, Engels, Frans, Duits en Arabisch.

## Waarom Observer?

De naam komt van wat ik in de les zag. Veel studenten zaten er gewoon bij als observeerder: ze luisterden, maar er bleef weinig op papier. Ik wilde een assistent die ook observeert, maar er daarna iets bruikbaars van maakt.

Het begon met een opmerking van een klasgenoot. Hij zei dat een Mac-app met een gewone interface voor een AI die meeluistert geld zou kosten. Ik bluffte dat ik zo'n app meteen zelf zou maken en aan de klas zou geven. Iedereen mag eten van de fruitboom die ik geplant heb.

Ik snap de frustratie ook van mezelf. Ik ben lui: ik wil een les eerst in mijn hoofd verwerken en achteraf rustig nalezen, zonder tijdens de les te noteren. Noteren is multitasken. Je schrijft mee terwijl je luistert en eigenlijk een vraag wilt stellen, en bij sommige vakken gaat de leerstof daar gewoon te snel voor.

Als student-ondernemer en eigenaar van het merk CBNO, met Knoxec als cybersecuritytak, wilde ik dat Observer in dezelfde huisstijl past. De app blijft wel gratis. Alles draait lokaal op je eigen laptop, zonder account en zonder abonnement.

## Wat Observer kan

Opnemen en uitschrijven:
- een opname of video uitschrijven (mp3, m4a, wav, flac, ogg, mp4, mkv, webm)
- live meeluisteren tijdens de les, met een knop "Belangrijk" (sneltoets B) en "Wat heb ik gemist?" voor de laatste 5 minuten
- systeemgeluid opnemen op Windows, bv. een les in Teams of Zoom
- ruisonderdrukking, vaktermen per vak en sprekerherkenning (experimenteel)
- de opname bewaren om ze later terug te beluisteren, versleuteld

Studeren:
- leerstof met samenvatting, kernbegrippen, uitleg per onderwerp en oefenvragen
- dia's of een PDF bij een les voegen voor betere leerstof
- eigen notities tijdens de les, die het taalmodel als leidraad gebruikt
- flashcards, een quiz en dagelijks herhalen (spaced repetition)
- per vak een studiegids met begrippenlijst en proefexamen
- vragen stellen over al je lessen tegelijk, met bronvermelding en tijdstip
- een leesweergave voor dyslexie (OpenDyslexic, Atkinson Hyperlegible) en voorlezen met de stemmen van je eigen computer

Exporteren en delen:
- PDF, Word, Markdown, Anki-kaartjes, ondertitels (.srt) en tekst met tijden
- sjablonen voor je eigen huisstijl, ook over te nemen uit een Word-document
- delen met een klasgenoot op hetzelfde netwerk, versleuteld en zonder cloud
- Notion en Todoist met je eigen sleutel, en een MCP-server zodat Claude Desktop je lessen kan lezen
- een lessenrooster (ICS) dat het vak invult en meldt wanneer je les begint

Observer past zich aan je rol aan: student, docent, werknemer, onderzoeker of journalist, content creator of iets anders. Een werknemer krijgt bv. notulen met beslissingen en actiepunten in plaats van oefenvragen.

## Installeren

1. Download het installatiebestand bij Releases: `.exe` voor Windows, `.dmg` voor Mac.
2. Open de app. De installatiewizard haalt op wat ontbreekt: het Whisper-model, Ollama en het taalmodel. Klik op "Alles installeren".
3. Kies een opname of klik op "Live opnemen". Daarna maak je de leerstof, lees je ze na en exporteer je ze.

De app is niet ondertekend met een betaald certificaat, dus je besturingssysteem waarschuwt de eerste keer.
- Windows: klik op "Meer informatie" en daarna op "Toch uitvoeren".
- Mac: sleep de app naar Programma's, klik er met rechts op en kies "Open". Lukt dat niet, ga dan naar Systeeminstellingen > Privacy en beveiliging en klik op "Toch openen".

Het eerste gebruik downloadt enkele GB aan modellen. Doe dat op een goed netwerk. Lukt dat niet op school, kopieer dan de map `models` uit de app-data van een klasgenoot en controleer met de wizard.

Updaten: installeer de nieuwe versie gewoon over de oude heen. Je lessen en instellingen blijven bewaard.

## Voor ontwikkelaars

Vereisten: Node 20 of nieuwer, Rust (stable), CMake, LLVM (libclang) en een C++-compiler. Op Windows: Visual Studio Build Tools. Voor GPU op Windows: de Vulkan SDK.

```bash
npm install
npm run tauri dev -- --features vulkan     # ontwikkelen (Windows met GPU)
npm run tauri build -- --features vulkan   # Windows-installer met GPU
npm run tauri build                        # Windows-installer zonder GPU
npm run tauri build -- --features metal    # Mac-installer met GPU
cargo test -p scribe_core --features whisper
cargo test -p observer
python scripts/check-i18n.py               # controleert alle vertalingen
```

Op Windows faalt de Vulkan-build op een te lang pad als de build-map diep zit. Zet daarom een korte map: `setx CARGO_TARGET_DIR "A:\ot"` (of een andere korte map).

### Structuur

- `core/`: logica zonder interface, met tests. Downloads met controlesom, Whisper, live opnemen, Ollama, leerstof, studiegids, herhalen, delen (SPAKE2), PDF via Typst, Word, versleutelde opslag, MCP-server.
- `core/manifest.json`: alles wat de wizard mag downloaden (URL, grootte, SHA-256).
- `src-tauri/`: de Tauri-app, met de commando's en de bibliotheek.
- `src/`: de interface in React en Tailwind CSS 4.
- `src/i18n-*.ts`: vertalingen. Nederlands is de brontaal: `t("Nederlandse tekst")`.
- `.github/workflows/`: tests bij elke push, en installers voor Mac en Windows bij een tag (bv. `v0.2.0`).

### Vertalingen

Elke tekst in de app staat in het Nederlands in de code, met een vertaling in `src/i18n-en.ts`, `i18n-fr.ts`, `i18n-de.ts` en `i18n-ar.ts`. Na een wijziging toont `python scripts/check-i18n.py` wat er ontbreekt. Ontbreekt een vertaling, dan toont de app het Engels. De Franse, Duitse en Arabische teksten zijn nog niet nagelezen door iemand die de taal als moedertaal spreekt; verbeteringen zijn welkom.

### Logo en naam

- Het logo staat in `src/assets/logo.png` (app) en `assets/logo.png` (exports). Nieuwe app-iconen maak je met `npx tauri icon assets/logo.png`.
- De naam staat in `src/brand.ts`, `APP_NAME` in `src-tauri/src/lib.rs` en `productName` in `src-tauri/tauri.conf.json`.

### Beveiliging en privacy

- Er gaat geen inhoud over het netwerk, behalve als je dat zelf vraagt: delen met een klasgenoot (versleuteld met ChaCha20-Poly1305, sleutel via SPAKE2 uit de code), of exporteren naar Notion of Todoist.
- Downloads gaan alleen naar de hosts in het manifest, via HTTPS. Ollama wordt via `127.0.0.1` aangesproken, zonder proxy.
- De webview heeft een strikte CSP en doet zelf geen netwerkaanvragen.
- Transcripten, leerstof, audio en sleutels voor Notion en Todoist staan versleuteld op schijf (ChaCha20-Poly1305). De sleutel staat in de Sleutelhanger (macOS) of Credential Manager (Windows). Is die niet beschikbaar, dan bewaart Observer niets op schijf.
- De MCP-server staat standaard uit, kan alleen lezen en luistert niet op het netwerk.
- Whisper-modellen worden gecontroleerd met SHA-256. De Ollama-installer heeft geen vaste hash, want Ollama publiceert alleen de nieuwste versie. Die komt via HTTPS van ollama.com.
- Geëxporteerde bestanden (PDF, Word, Markdown) zijn niet versleuteld.

### Bekende beperkingen

- Systeemgeluid opnemen op een Mac kan alleen met het gratis BlackHole.
- Sprekerherkenning is experimenteel en werkt het best met duidelijke beurten en weinig lawaai.
- Delen werkt niet op een wifi die toestellen van elkaar afschermt, wat op schoolnetwerken vaak zo is. Gebruik dan een hotspot of geef het IP-adres in.
- Met 4 GB videogeheugen draait het taalmodel soms deels op de processor, vooral als je tijdens een live opname "Wat heb ik gemist?" gebruikt. Dat werkt wel, maar trager.
- Voorlezen werkt op Windows en macOS, niet op Linux.
- Het taalmodel kan fouten maken. Lees de leerstof altijd na.

## Licentie

Copyright 2026 Ilias Belkhou. Gelicentieerd onder de [Apache License 2.0](LICENSE).
Wie Observer of een afgeleid werk verspreidt, moet de naamsvermelding in [NOTICE](NOTICE) behouden.
Gebruikte open-source onderdelen: zie [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
