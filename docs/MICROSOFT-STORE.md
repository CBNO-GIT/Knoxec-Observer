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
   - delen met een tweede pc
   - bij de MCP-server in Instellingen moet het commando eindigen op `WindowsApps\observer.exe`
5. Weghalen na het testen:

   ```powershell
   Get-AppxPackage *Observer.Test* | Remove-AppxPackage
   ```

## 2. Account en naam

1. Ga naar storedeveloper.microsoft.com, kies "Get started for free" en daarna "Individual developer". Log in met je Microsoft-account en doe de identiteitscontrole.
2. In Partner Center: Apps and games > New product > MSIX or PWA app. Reserveer de naam "Observer". Is die al bezet, neem dan bijvoorbeeld "Knoxec Observer".
3. Ga naar Product management > Product identity en noteer:
   - Package/Identity/Name
   - Package/Identity/Publisher (begint met `CN=`)
   - Package/Properties/PublisherDisplayName

## 3. Gegevens in GitHub zetten

In de repo: Settings > Secrets and variables > Actions > tabblad Variables. Maak deze variabelen:

| Variabele | Waarde |
|---|---|
| `MSIX_IDENTITY_NAME` | Package/Identity/Name |
| `MSIX_PUBLISHER` | Package/Identity/Publisher |
| `MSIX_PUBLISHER_DISPLAY_NAME` | Package/Properties/PublisherDisplayName |
| `MSIX_DISPLAY_NAME` | de gereserveerde naam, alleen nodig als die niet "Observer" is |

## 4. Het pakket ophalen

Push een nieuwe versie-tag (bijvoorbeeld `v0.2.2`). Als de workflow klaar is: Actions > de run > onderaan bij Artifacts > `observer-msix`. Pak het zip-bestand uit. Daarin zit `Observer_0.2.2.0_x64.msix`.

Elke inzending heeft een hoger versienummer nodig dan de vorige. Dat komt vanzelf goed zolang je de versie in `tauri.conf.json` verhoogt.

## 5. Indienen in Partner Center

Maak een nieuwe inzending (Start your submission) en vul de onderdelen in:

- Pricing and availability: gratis (Free). Kies de markten, bijvoorbeeld alle markten of alleen België en Nederland.
- Properties: categorie Education. Privacy policy URL: `https://github.com/CBNO-GIT/Knoxec-Observer/blob/main/PRIVACY.md`. Bij de systeemvereisten: microfoon, minstens 8 GB werkgeheugen.
- Age ratings: vul de vragenlijst eerlijk in. Gebruikers kunnen lessen rechtstreeks met elkaar delen, dus antwoord ja als er gevraagd wordt of gebruikers inhoud kunnen uitwisselen.
- Packages: sleep het `.msix`-bestand erin.
- Store listings: een vermelding in het Engels en een in het Nederlands (de teksten staan hieronder). Gebruik de schermafbeeldingen uit `docs/images`.
- Submission options:
  - bij de vraag waarom het pakket `runFullTrust` nodig heeft, de tekst "Waarom runFullTrust" hieronder
  - bij Notes for certification, de tekst "Notities voor de keuring" hieronder

Klik op Submit to the Store. Microsoft keurt de app eerst. Dat kan enkele dagen duren. Krijg je een afwijzing, stuur me de reden.

Staat de app in de Store, geef me dan de link. Dan zet ik een Store-knop in de README.

## 6. Updates

Bij elke nieuwe versie: tag pushen, `observer-msix` downloaden, in Partner Center een nieuwe inzending maken (Update) en alleen het pakket vervangen. Gebruikers krijgen de update daarna automatisch.

## Teksten om te kopiëren

Volgens de regels van de Store (10.2.4) moet de beschrijving beginnen met wat de app nog nodig heeft. Daarom begint ze met Ollama.

### Waarom runFullTrust

> Observer is a Win32 desktop app (built with Tauri) packaged as MSIX. It needs full trust to record the microphone and system audio with WASAPI, run speech recognition (whisper.cpp) on the device, talk to Ollama on 127.0.0.1, and keep its encryption key in the Windows Credential Manager.

### Notities voor de keuring

> Observer needs Ollama (free, ollama.com) to write notes. On first start a setup wizard downloads a speech recognition model and offers to download the Ollama installer, which opens normally. After that it downloads a language model through Ollama. These downloads are several GB. Recording and transcription work as soon as the speech model is there. Observer has no account and sends no data to a server.

### Korte beschrijving (Engels)

> Turns lessons, meetings and recordings into notes, on your own laptop. No account, no cloud.

### Beschrijving (Engels)

> Requires Ollama (free). Observer helps you install it the first time you open the app.
>
> Observer listens along with a lesson, a meeting or a recording and writes out what is said while it happens. Then it turns that into something useful: study notes with practice questions and flashcards for students, a lesson report with test questions for teachers, meeting notes with decisions and action items for employees.
>
> Everything runs on your own laptop. Speech recognition uses Whisper (whisper.cpp) and the language model runs in Ollama. No audio or text goes to the cloud, and you don't need an account.
>
> - Record live from your microphone, system audio or both, or open an audio or video file
> - Press "Important" while you listen, or ask "What did I miss?" for the last five minutes
> - Flashcards, a quiz and daily review, and questions about all your lessons at once
> - Share a lesson with a classmate on the same network, encrypted
> - Export to PDF, Word, Markdown, Anki, Notion or Todoist
> - In English, Dutch, French, German and Arabic
>
> Observer is free and open source (Apache 2.0). Made by Ilias Belkhou (CBNO).

### Korte beschrijving (Nederlands)

> Maakt van lessen, vergaderingen en opnames leerstof, op je eigen laptop. Geen account, geen cloud.

### Beschrijving (Nederlands)

> Vereist Ollama (gratis). Observer helpt je het te installeren als je de app de eerste keer opent.
>
> Observer luistert mee met een les, een vergadering of een opname en schrijft uit wat er gezegd wordt, terwijl het gebeurt. Daarna maakt het er iets bruikbaars van: leerstof met oefenvragen en kaartjes voor studenten, een lesverslag met toetsvragen voor leerkrachten, vergadernotities met beslissingen en actiepunten voor werknemers.
>
> Alles draait op je eigen laptop. De spraakherkenning gebeurt met Whisper (whisper.cpp) en het taalmodel draait in Ollama. Er gaat geen audio of tekst naar de cloud, en je hebt geen account nodig.
>
> - Neem live op met je microfoon, systeemgeluid of allebei, of open een audio- of videobestand
> - Druk op "Belangrijk" terwijl je luistert, of vraag "Wat heb ik gemist?" voor de laatste vijf minuten
> - Kaartjes, een quiz en dagelijks herhalen, en vragen stellen over al je lessen tegelijk
> - Deel een les met een klasgenoot op hetzelfde netwerk, versleuteld
> - Exporteer naar PDF, Word, Markdown, Anki, Notion of Todoist
> - In het Nederlands, Engels, Frans, Duits en Arabisch
>
> Observer is gratis en open source (Apache 2.0). Gemaakt door Ilias Belkhou (CBNO).
