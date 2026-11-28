# Observer

[English](README.md) | **Nederlands**

![Observer](docs/images/banner.png)

Gemaakt door Ilias Belkhou (CBNO, Knoxec).

Observer luistert mee en schrijft uit wat er gezegd wordt: een les, een vergadering, een interview, een podcast of een video. Daarna maakt het er iets bruikbaars van dat past bij wie je bent. Studenten krijgen leerstof met oefenvragen en kaartjes om te herhalen, docenten een lesverslag met toetsvragen, werknemers notulen met beslissingen en actiepunten, onderzoekers en journalisten thema's en citaten, en makers shownotes. Alles draait op je eigen laptop. Whisper (whisper.cpp) doet de spraakherkenning, Ollama het taalmodel en Typst de PDF. Er gaat geen audio of tekst naar de cloud.

Werkt op Windows, macOS en Linux, in het Nederlands, Engels, Frans, Duits en Arabisch.

![Live opnemen: Observer schrijft de les uit terwijl ze bezig is](docs/images/nl-live.png)

## Downloaden en installeren

[![Windows](https://img.shields.io/badge/Download-Windows-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Windows-setup.exe)
[![Mac met Apple-chip](https://img.shields.io/badge/Download-Mac%20%28Apple--chip%29-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Mac-AppleChip.dmg)
[![Mac met Intel](https://img.shields.io/badge/Download-Mac%20%28Intel%29-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Mac-Intel.dmg)
[![Linux AppImage](https://img.shields.io/badge/Download-Linux%20%28AppImage%29-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Linux.AppImage)
[![Linux deb](https://img.shields.io/badge/Download-Linux%20%28.deb%29-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Linux.deb)

Klik op de knop voor jouw computer: het bestand wordt meteen gedownload. Alle versies staan ook op de pagina [Releases](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest).

Hoe de Windows-downloads ondertekend worden: [Code signing policy](CODE_SIGNING_POLICY.md) (in het Engels).

Je hebt nodig: Windows 10 of 11, macOS 12 of nieuwer, of Linux (bv. Ubuntu 22.04 of nieuwer), minstens 8 GB werkgeheugen en ongeveer 5 GB vrije ruimte. Voor de installatie heb je één keer internet nodig, daarna werkt alles offline.

### Windows

1. Klik op de knop "Windows" hierboven.
2. Waarschuwt je browser dat het bestand "niet vaak gedownload" wordt? Kies dan "Behouden". In Edge klik je op de drie puntjes naast de download, dan op "Behouden", "Meer weergeven" en "Toch behouden".
3. Open het gedownloade bestand. Zie je een blauw venster "Windows heeft uw pc beschermd"? Klik dan op "Meer informatie" en daarna op "Toch uitvoeren". Dat komt doordat Observer nog niet digitaal ondertekend is.
4. Klik op "Volgende" tot de installatie klaar is. Observer staat daarna in je startmenu en op je bureaublad.

Staat er geen knop "Toch uitvoeren", of zegt Windows dat Smart App Control de app heeft geblokkeerd? Dan staat Smart App Control aan op je pc. Dat blokkeert elke app die niet ondertekend is, zonder uitzondering, dus ook Observer. Je kunt het uitzetten via Windows-beveiliging > App- en browserbeheer > Smart App Control-instellingen > Uit. Je pc is dan iets minder beschermd tegen onbekende apps, maar Microsoft Defender blijft gewoon werken. Zet je het later weer aan, dan blokkeert het Observer opnieuw. Op een laptop van school of werk kan de IT-dienst deze instelling vergrendeld hebben. Vraag het dan aan hen.

### Mac

1. Kijk welke Mac je hebt: klik linksboven op het Apple-logo en kies "Over deze Mac". Staat er "Chip: Apple M…", klik dan op de knop "Mac (Apple-chip)". Staat er "Processor: Intel", klik dan op "Mac (Intel)".
2. Open het `.dmg`-bestand en sleep Observer naar de map Programma's.
3. Open Observer de eerste keer met een rechtermuisklik op de app en kies "Open". Lukt dat niet, ga dan naar Systeeminstellingen > Privacy en beveiliging en klik onderaan op "Toch openen".

### Linux

1. Klik op de knop "Linux (AppImage)" (werkt op bijna elke Linux) of "Linux (.deb)" (Ubuntu, Debian, Linux Mint).
2. AppImage: klik er met rechts op, kies Eigenschappen > Rechten en vink "Uitvoeren als programma" aan. Daarna dubbelklik je erop. Een `.deb` open je met Software installeren, of met `sudo apt install ./Observer-Linux.deb`.
3. Installeer Ollama zelf, want de wizard kan dat op Linux niet: `curl -fsSL https://ollama.com/install.sh | sh`.

Op Linux werken voorlezen en systeemgeluid opnemen niet. Versleuteld bewaren vraagt een sleutelbos (GNOME Keyring of KWallet), wat op de meeste desktops al aanstaat.

### De eerste keer openen

Observer vraagt in welke taal je de app wilt en waarvoor je hem gebruikt (student, docent, werknemer ...). Daarna start de installatiewizard: klik op "Alles installeren". Hij downloadt het spraakmodel, Ollama en het taalmodel. Dat is enkele GB, dus doe het thuis op wifi. Lukt dat niet op school, kopieer dan de map `models` uit de app-data van een klasgenoot en controleer met de wizard.

Een korte rondleiding toont daarna waar alles staat. Neem een les op met "Live opnemen" of sleep een opname in het venster.

### Updaten

Download de nieuwe versie en installeer ze over de oude heen. Je lessen en instellingen blijven bewaard.

## Waarom Observer?

De naam komt van wat ik in de les zag. Veel studenten zaten er gewoon bij als observeerder: ze luisterden, maar er bleef weinig op papier. Ik wilde een assistent die ook observeert, maar er daarna iets bruikbaars van maakt.

Het begon met een opmerking van een klasgenoot. Hij zei dat een Mac-app met een gewone interface voor een AI die meeluistert geld zou kosten. Ik bluffte dat ik zo'n app meteen zelf zou maken en aan de klas zou geven. Iedereen mag eten van de fruitboom die ik geplant heb.

Ik snap de frustratie ook van mezelf. Ik ben lui: ik wil een les eerst in mijn hoofd verwerken en achteraf rustig nalezen, zonder tijdens de les te noteren. Noteren is multitasken. Je schrijft mee terwijl je luistert en eigenlijk een vraag wilt stellen, en bij sommige vakken gaat de leerstof daar gewoon te snel voor.

Als student-ondernemer en eigenaar van het merk CBNO, met Knoxec als cybersecuritytak, wilde ik dat Observer in dezelfde huisstijl past. De app blijft wel gratis. Alles draait lokaal op je eigen laptop, zonder account en zonder abonnement.

## Wat Observer kan

Bij de start kies je een rol: student, docent, werknemer, onderzoeker of journalist, content creator of iets anders. Observer past zijn woorden, de notities en de functies daaraan aan. Je kunt de rol later wijzigen in Instellingen.

Opnemen en uitschrijven:
- een opname of video uitschrijven (mp3, m4a, wav, flac, ogg, mp4, mkv, webm)
- live meeluisteren tijdens een les, vergadering of interview, met een knop "Belangrijk" (sneltoets B) en "Wat heb ik gemist?" voor de laatste 5 minuten
- systeemgeluid opnemen, bv. een gesprek in Teams of Zoom (Windows, en macOS 14.6 of nieuwer zonder extra software)
- ruisonderdrukking, vaktermen per vak of project, en sprekerherkenning (experimenteel)
- de opname bewaren om ze later terug te beluisteren, versleuteld

Notities voor jouw rol:
- studenten: leerstof met samenvatting, kernbegrippen, uitleg per onderwerp en oefenvragen
- docenten: een lesverslag met toetsvragen
- werknemers: notulen met beslissingen en actiepunten
- onderzoekers en journalisten: thema's en belangrijke citaten
- content creators: shownotes en highlights
- voor iedereen: dia's of een PDF toevoegen voor betere notities, en eigen notities typen tijdens de opname; het taalmodel gebruikt ze als leidraad

Verder werken met je notities:
- vragen stellen over alles tegelijk, met bronvermelding en tijdstip
- alles gebundeld per vak of project: studenten en docenten krijgen een studiegids met proefexamen, de anderen een dossier met overzicht en begrippenlijst
- flashcards, een quiz en dagelijks herhalen (spaced repetition) voor studenten en docenten
- een leesweergave voor dyslexie (OpenDyslexic, Atkinson Hyperlegible) en voorlezen met de stemmen van je eigen computer
- examenmodus: één klik bewaart een opname die nog loopt en sluit Observer, Ollama en het taalmodel volledig af, zodat toezichtsoftware tijdens een examen geen opnameprogramma of AI ziet draaien

Exporteren en delen:
- PDF, Word, Markdown, Anki-kaartjes, ondertitels (.srt) en tekst met tijden
- sjablonen voor je eigen huisstijl, ook over te nemen uit een Word-document
- delen met iemand op hetzelfde netwerk met Knoxec Sharing Technology: versleuteld, van computer tot computer, zonder cloud ([hoe het werkt](docs/SHARING.nl.md)). Gebruikt die Observer in een andere taal, dan vertaalt het lokale taalmodel de notities naar die taal
- Notion en Todoist met je eigen sleutel, en een MCP-server zodat Claude Desktop je notities kan lezen
- een lessenrooster of agenda (ICS) die het vak of project invult en meldt wanneer het begint

Observer past zich aan je rol aan: student, docent, werknemer, onderzoeker of journalist, content creator of iets anders. Een werknemer krijgt bv. notulen met beslissingen en actiepunten in plaats van oefenvragen.

## Zo ziet het eruit

Na de les maakt het lokale taalmodel er leerstof van: een samenvatting, kernbegrippen, uitleg per onderwerp en oefenvragen. Alles is na te lezen en aan te passen.

![Leerstof nakijken en bewerken](docs/images/nl-review.png)

Oefenen met flashcards en een quiz, gemaakt uit de kernbegrippen en oefenvragen.

![Flashcards](docs/images/nl-practice.png)

Een vraag stellen over al je lessen tegelijk. Het antwoord verwijst naar de les en het moment waar het vandaan komt.

![Vragen stellen over je lessen](docs/images/nl-ask.png)

Per vak een studiegids met overzicht, begrippenlijst en proefexamen.

![Studiegids per vak](docs/images/nl-subjects.png)

Een rustige leesweergave, met een lettertype voor dyslexie en voorlezen met de stem van je eigen computer.

![Leesweergave](docs/images/nl-read.png)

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

- `core/`: logica zonder interface, met tests. Downloads met controlesom, Whisper, live opnemen, Ollama, leerstof, studiegids, herhalen, delen (Knoxec Sharing Technology), PDF via Typst, Word, versleutelde opslag, MCP-server.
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

- Er gaat geen inhoud over het netwerk, behalve als je dat zelf vraagt: delen met iemand op hetzelfde netwerk (Knoxec Sharing Technology: versleuteld met ChaCha20-Poly1305, sleutel via SPAKE2 uit de code, uitleg in [docs/SHARING.nl.md](docs/SHARING.nl.md)), of exporteren naar Notion of Todoist.
- Downloads gaan alleen naar de hosts in het manifest, via HTTPS. Ollama wordt via `127.0.0.1` aangesproken, zonder proxy.
- De webview heeft een strikte CSP en doet zelf geen netwerkaanvragen.
- Transcripten, leerstof, audio en sleutels voor Notion en Todoist staan versleuteld op schijf (ChaCha20-Poly1305). De sleutel staat in de Sleutelhanger (macOS) of Credential Manager (Windows). Is die niet beschikbaar, dan bewaart Observer niets op schijf.
- De MCP-server staat standaard uit, kan alleen lezen en luistert niet op het netwerk.
- Whisper-modellen worden gecontroleerd met SHA-256. De Ollama-installer heeft geen vaste hash, want Ollama publiceert alleen de nieuwste versie. Die komt via HTTPS van ollama.com.
- Geëxporteerde bestanden (PDF, Word, Markdown) zijn niet versleuteld.
- Het volledige privacybeleid staat in [PRIVACY.md](PRIVACY.md#privacybeleid).

### Bekende beperkingen

- Systeemgeluid opnemen op een Mac werkt vanaf macOS 14.6, zonder extra software: de Mac vraagt de eerste keer om toestemming. Op een oudere Mac kan het met het gratis BlackHole, dat je zelf installeert en als microfoon kiest.
- Sprekerherkenning is experimenteel en werkt het best met duidelijke beurten en weinig lawaai.
- Delen werkt niet op een wifi die toestellen van elkaar afschermt, wat op schoolnetwerken vaak zo is. Gebruik dan een hotspot of geef het IP-adres in.
- Met 4 GB videogeheugen draait het taalmodel soms deels op de processor, vooral als je tijdens een live opname "Wat heb ik gemist?" gebruikt. Dat werkt wel, maar trager.
- Voorlezen werkt op Windows en macOS, niet op Linux.
- Het taalmodel kan fouten maken. Lees de leerstof altijd na.

## Licentie

Copyright 2026 Ilias Belkhou. Gelicentieerd onder de [Apache License 2.0](LICENSE).
Wie Observer of een afgeleid werk verspreidt, moet de naamsvermelding in [NOTICE](NOTICE) behouden.
Gebruikte open-source onderdelen: zie [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
