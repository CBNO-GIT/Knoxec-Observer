# Privacy policy

**English** | [Nederlands](#privacybeleid)

Observer is made by Ilias Belkhou (CBNO). Last change: 27 November 2026.

Observer works on your own computer. It has no accounts, no analytics and no telemetry. What you record only leaves your computer when you send it somewhere yourself.

## What stays on your computer

- the audio you record (microphone, system audio or a file you open), the transcripts, the notes, the flashcards and your own notes
- your settings, and the keys for Notion and Todoist if you use those

Lessons, audio and keys are stored encrypted (ChaCha20-Poly1305). The key for that is in the Windows Credential Manager or the macOS Keychain. Files you export (PDF, Word, Markdown and so on) go where you save them and are not encrypted.

Observer only uses the microphone while you are recording.

## When Observer uses the network

Only for these things, and each time because you asked for it:

- During setup, Observer downloads the speech recognition models from Hugging Face and the Ollama installer from ollama.com. Through Ollama it downloads the language model.
- To write notes, Observer talks to Ollama on your own computer (`127.0.0.1`). Nothing goes to the internet.
- When you share something with someone, it goes straight from one computer to the other on the same network, encrypted end to end. There is no server in between. How this works: [docs/SHARING.md](docs/SHARING.md).
- If you add a calendar link for your timetable, Observer fetches it to show your next lessons.
- If you connect Notion or Todoist, Observer sends a lesson there when you export it. From then on, their privacy policies apply to that lesson.
- If you turn on the MCP server, an AI app on your computer that you connect yourself (for example Claude Desktop) can read your lessons. Observer sends nothing on its own. What that app does with it is covered by its own privacy policy.

## Changes and questions

Changes to this policy are published in this file. Questions go to [GitHub Issues](https://github.com/CBNO-GIT/Knoxec-Observer/issues). Security problems: see [SECURITY.md](SECURITY.md).

## Privacybeleid

Observer is gemaakt door Ilias Belkhou (CBNO). Laatste wijziging: 27 november 2026.

Observer werkt op je eigen computer. Er zijn geen accounts, geen analytics en geen telemetrie. Wat je opneemt, verlaat je computer alleen als je het zelf ergens naartoe stuurt.

### Wat op je computer blijft

- de audio die je opneemt (microfoon, systeemgeluid of een bestand dat je opent), de transcripten, de leerstof, de kaartjes en je eigen notities
- je instellingen, en de sleutels voor Notion en Todoist als je die gebruikt

Lessen, audio en sleutels staan versleuteld op schijf (ChaCha20-Poly1305). De sleutel daarvoor staat in Windows Referentiebeheer (Credential Manager) of de macOS-sleutelhanger. Bestanden die je exporteert (PDF, Word, Markdown enzovoort) komen waar jij ze bewaart en zijn niet versleuteld.

Observer gebruikt de microfoon alleen terwijl je opneemt.

### Wanneer Observer het netwerk gebruikt

Alleen hiervoor, en telkens omdat jij erom vroeg:

- Bij de installatie downloadt Observer de modellen voor spraakherkenning van Hugging Face en de installer van Ollama van ollama.com. Via Ollama komt het taalmodel binnen.
- Om leerstof te maken, praat Observer met Ollama op je eigen computer (`127.0.0.1`). Er gaat niets naar het internet.
- Als je iets deelt met iemand, gaat het rechtstreeks van de ene computer naar de andere op hetzelfde netwerk, versleuteld van begin tot eind. Er zit geen server tussen. Hoe dat werkt: [docs/SHARING.nl.md](docs/SHARING.nl.md).
- Als je een agendalink voor je lesrooster toevoegt, haalt Observer die op om je volgende lessen te tonen.
- Als je Notion of Todoist koppelt, stuurt Observer een les daarheen wanneer je exporteert. Vanaf dan geldt hun privacybeleid voor die les.
- Als je de MCP-server aanzet, kan een AI-app op je computer die je zelf koppelt (bijvoorbeeld Claude Desktop) je lessen lezen. Observer stuurt zelf niets door. Wat die app ermee doet, staat in haar eigen privacybeleid.

### Wijzigingen en vragen

Wijzigingen aan dit beleid komen in dit bestand. Vragen kun je stellen via [GitHub Issues](https://github.com/CBNO-GIT/Knoxec-Observer/issues). Beveiligingsproblemen: zie [SECURITY.md](SECURITY.md).
