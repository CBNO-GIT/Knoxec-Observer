# Observer in de Microsoft Store

Waarom: Windows-pc's met Smart App Control blokkeren apps zonder handtekening, zonder knop om toch door te gaan. Een app uit de Microsoft Store is door Microsoft ondertekend en start daar wel. De Store is gratis voor individuele ontwikkelaars, en updates gaan vanzelf.

De Store-versie is hetzelfde programma als de gewone installer, maar verpakt als MSIX. De release-workflow maakt dat pakket bij elke versie (artefact `observer-msix`). Indienen bij Microsoft doe je zelf in Partner Center.

## Wat anders is in de Store-versie

- Observer weet dat het in een pakket draait. De installer van Ollama komt dan in je map Downloads en start via Verkenner, zodat Ollama gewoon voor heel Windows geïnstalleerd wordt.
- De MCP-server gebruikt het commando `observer.exe` (een alias van het pakket) in plaats van het pad naar de app.
- Windows bewaart nieuwe bestanden van de Store-versie in een eigen map, die verdwijnt als je de Store-versie verwijdert. Had iemand eerst de gewone installer, dan ziet de Store-versie die oude lessen en modellen ook, maar nieuwe lessen staan alleen in de Store-versie. Gebruik dus één van de twee, niet allebei.

## 1. Eerst lokaal testen

Doe dit voor je iets indient. Je hebt de Windows SDK nodig. Die staat er al als je Observer zelf kunt bouwen.

1. Zet de Ontwikkelaarsmodus aan: Instellingen > Systeem > Voor ontwikkelaars > Ontwikkelaarsmodus.
2. Bouw de app en registreer hem als testpakket:

   ```powershell
   cd A:\observer-app\observer
   npm run tauri build
   powershell -ExecutionPolicy Bypass -File scripts\build-msix.ps1 -Register
   ```

3. Start "Observer (test)" via het Startmenu. Het testpakket ziet je bestaande lessen en modellen ook.
4. Probeer dit:
   - de wizard: spraakmodel downloaden, Ollama installeren (de installer komt in Downloads en start vanzelf), taalmodel downloaden
   - live opnemen met de microfoon (Windows vraagt de eerste keer toestemming) en met systeemgeluid
   - leerstof maken, exporteren naar PDF en Word
   - delen met een tweede pc: links op Ontvangen klikken en de code invullen. Staat de tweede pc in een andere taal, dan moeten de notities vertaald aankomen
   - Examenmodus in de zijbalk: Ollama moet daarna uit staan (kijk in Taakbeheer) en Observer sluit vanzelf
   - een andere rol kiezen (bijvoorbeeld werknemer): de woorden passen zich aan en je krijgt een dossier in plaats van een studiegids
   - bij de MCP-server in Instellingen moet het commando eindigen op `WindowsApps\observer.exe`
5. Weghalen na het testen:

   ```powershell
   Get-AppxPackage *Observer.Test* | Remove-AppxPackage
   ```

## 2. Account en naam

Gedaan op 27 november 2026: individueel ontwikkelaarsaccount, en de naam "Knoxec Observer" is gereserveerd ("Observer" was bezet). Dien de app in binnen drie maanden na het reserveren, anders vervalt de naam.

Product identity uit Partner Center:

| Veld | Waarde |
|---|---|
| Package/Identity/Name | `CBNO.KnoxecObserver` |
| Package/Identity/Publisher | `CN=5DD9242B-02C9-4E07-BF54-DAE466CBECCE` |
| Package/Properties/PublisherDisplayName | `CBNO` |
| Store ID | `9NNWJFDHL8L0` |

Die waarden staan ook in `scripts/build-msix.ps1` (optie `-Store`). Ze zijn niet geheim: ze staan in elk pakket.

## 3. Het pakket maken

Op je eigen pc, na `npm run tauri build`:

```powershell
scripts\build-msix.ps1 -Store
```

Het pakket komt in de map `msix` naast je build (het script toont het pad), bijvoorbeeld `Observer_0.2.4.0_x64.msix`.

Of via GitHub: push een versie-tag. Als de workflow klaar is: Actions > de run > Artifacts > `observer-msix`.

Elke inzending heeft een hoger versienummer nodig dan de vorige. Dat komt vanzelf goed zolang je de versie in `tauri.conf.json` verhoogt.

## 4. Indienen in Partner Center

Maak een nieuwe inzending (Start your submission) en vul de onderdelen in:

- Pricing and availability: gratis (Free). Kies de markten, bijvoorbeeld alle markten of alleen België en Nederland.
- Properties: categorie Productivity. Observer is er niet alleen voor studenten, ook voor docenten, werknemers, onderzoekers en makers. Privacy policy URL: `https://github.com/CBNO-GIT/Knoxec-Observer/blob/main/PRIVACY.md`. Bij de systeemvereisten: microfoon, minstens 8 GB werkgeheugen.
- Age ratings: vul de vragenlijst eerlijk in. Gebruikers kunnen lessen rechtstreeks met elkaar delen, dus antwoord ja als er gevraagd wordt of gebruikers inhoud kunnen uitwisselen.
- Packages: sleep het `.msix`-bestand erin.
- Store listings: een vermelding in het Engels en een in het Nederlands (de teksten staan hieronder). Schermafbeeldingen (1920 x 1080): voor Engels de zes uit `docs/store/en`, voor Nederlands de zes uit `docs/store/nl`, in de volgorde van hun nummer.
- Submission options:
  - bij de vraag waarom het pakket `runFullTrust` nodig heeft, de tekst "Waarom runFullTrust" hieronder
  - bij Notes for certification, de tekst "Notities voor de keuring" hieronder

Klik op Submit to the Store. Microsoft keurt de app eerst. Dat kan enkele dagen duren. Krijg je een afwijzing, stuur me de reden.

Staat de app in de Store, geef me dan de link. Dan zet ik een Store-knop in de README.

## 5. Updates

Bij elke nieuwe versie: tag pushen, `observer-msix` downloaden, in Partner Center een nieuwe inzending maken (Update) en alleen het pakket vervangen. Gebruikers krijgen de update daarna automatisch.

## Teksten om te kopiëren

Volgens de regels van de Store (10.2.4) moet de beschrijving beginnen met wat de app nog nodig heeft. Daarom begint ze met Ollama.

### Waarom runFullTrust

> Observer is a Win32 desktop app (built with Tauri) packaged as MSIX. It needs full trust to record the microphone and system audio with WASAPI, run speech recognition (whisper.cpp) on the device, talk to Ollama on 127.0.0.1, and keep its encryption key in the Windows Credential Manager.

### Notities voor de keuring

> Observer needs Ollama (free, ollama.com) to write notes. On first start a setup wizard downloads a speech recognition model and offers to download the Ollama installer, which opens normally. After that it downloads a language model through Ollama. These downloads are several GB. Recording and transcription work as soon as the speech model is there. Observer has no account and sends no data to a server.

### Korte beschrijving (Engels)

> Turns lessons, meetings, interviews and podcasts into notes, on your own laptop. No account, no cloud.

### Beschrijving (Engels)

> Requires Ollama (free). Observer helps you install it the first time you open the app.
>
> Observer listens along with a lesson, a meeting or a recording and writes out what is said while it happens. Then it turns that into something useful for who you are: study notes with practice questions and flashcards for students, a lesson report with test questions for teachers, meeting notes with decisions and action items for employees, themes and quotes for researchers and journalists, and show notes for content creators.
>
> Everything runs on your own laptop. Speech recognition uses Whisper (whisper.cpp) and the language model runs in Ollama. No audio or text goes to the cloud, and you don't need an account.
>
> - Record live from your microphone, system audio or both, or open an audio or video file
> - Press "Important" while you listen, or ask "What did I miss?" for the last five minutes
> - Ask questions about all your recordings at once, with sources
> - Everything bundled per subject or project, with an overview and a glossary
> - Share with someone on the same network with Knoxec Sharing Technology, encrypted from computer to computer. If they use another language, the notes arrive translated into theirs
> - Export to PDF, Word, Markdown, Anki, Notion or Todoist
> - Exam mode: one click shuts down Observer and the AI completely before an exam
> - In English, Dutch, French, German and Arabic
>
> Observer is free and open source (Apache 2.0). Made by Ilias Belkhou (CBNO).

### Korte beschrijving (Nederlands)

> Maakt van lessen, vergaderingen, interviews en podcasts bruikbare notities, op je eigen laptop. Geen account, geen cloud.

### Beschrijving (Nederlands)

> Vereist Ollama (gratis). Observer helpt je het te installeren als je de app de eerste keer opent.
>
> Observer luistert mee met een les, een vergadering of een opname en schrijft uit wat er gezegd wordt, terwijl het gebeurt. Daarna maakt het er iets bruikbaars van, afgestemd op wie je bent: leerstof met oefenvragen en kaartjes voor studenten, een lesverslag met toetsvragen voor leerkrachten, notulen met beslissingen en actiepunten voor werknemers, thema's en citaten voor onderzoekers en journalisten, en shownotes voor makers.
>
> Alles draait op je eigen laptop. De spraakherkenning gebeurt met Whisper (whisper.cpp) en het taalmodel draait in Ollama. Er gaat geen audio of tekst naar de cloud, en je hebt geen account nodig.
>
> - Neem live op met je microfoon, systeemgeluid of allebei, of open een audio- of videobestand
> - Druk op "Belangrijk" terwijl je luistert, of vraag "Wat heb ik gemist?" voor de laatste vijf minuten
> - Stel vragen over al je opnames tegelijk, met bronvermelding
> - Alles gebundeld per vak of project, met een overzicht en een begrippenlijst
> - Deel met iemand op hetzelfde netwerk met Knoxec Sharing Technology, versleuteld van computer tot computer. Gebruikt die een andere taal, dan komen de notities vertaald aan
> - Exporteer naar PDF, Word, Markdown, Anki, Notion of Todoist
> - Examenmodus: met één klik gaan Observer en de AI volledig uit voor een examen
> - In het Nederlands, Engels, Frans, Duits en Arabisch
>
> Observer is gratis en open source (Apache 2.0). Gemaakt door Ilias Belkhou (CBNO).
