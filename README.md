# Observer

**English** | [Nederlands](README.nl.md)

![Observer](docs/images/banner.png)

Made by Ilias Belkhou (CBNO, Knoxec).

Observer listens along and writes out what is said: a lesson, a meeting, an interview, a podcast or a video. Then it turns that into something useful for who you are. Students get study notes with practice questions and flashcards, teachers a lesson report with test questions, employees meeting notes with decisions and action items, researchers and journalists themes and quotes, and creators show notes. Everything runs on your own laptop. Whisper (whisper.cpp) does the speech recognition, Ollama runs the language model and Typst makes the PDF. No audio or text goes to the cloud.

Works on Windows, macOS and Linux, in English, Dutch, French, German and Arabic.

![Record live: Observer writes out the lesson while it happens](docs/images/en-live.png)

## Download and install

[![Windows](https://img.shields.io/badge/Download-Windows-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Windows-setup.exe)
[![Mac with Apple chip](https://img.shields.io/badge/Download-Mac%20%28Apple%20chip%29-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Mac-AppleChip.dmg)
[![Mac with Intel](https://img.shields.io/badge/Download-Mac%20%28Intel%29-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Mac-Intel.dmg)
[![Linux AppImage](https://img.shields.io/badge/Download-Linux%20%28AppImage%29-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Linux.AppImage)
[![Linux deb](https://img.shields.io/badge/Download-Linux%20%28.deb%29-111111?style=for-the-badge)](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest/download/Observer-Linux.deb)

Click the button for your computer and the file downloads right away. All versions are also on the [Releases](https://github.com/CBNO-GIT/Knoxec-Observer/releases/latest) page.

How the Windows downloads are signed: [Code signing policy](CODE_SIGNING_POLICY.md).

You need Windows 10 or 11, macOS 12 or newer, or Linux (e.g. Ubuntu 22.04 or newer), at least 8 GB of memory and about 5 GB of free space. You need internet once for the setup; after that everything works offline.

### Windows

1. Click the "Windows" button above.
2. Does your browser warn that the file "isn't commonly downloaded"? Choose "Keep". In Edge, click the three dots next to the download, then "Keep", "Show more" and "Keep anyway".
3. Open the downloaded file. Do you see a blue window "Windows protected your PC"? Click "More info" and then "Run anyway". This happens because Observer isn't digitally signed yet.
4. Click "Next" until the setup is done. Observer is then in your Start menu and on your desktop.

No "Run anyway" button, or does Windows say Smart App Control blocked the app? Then Smart App Control is on. It blocks every unsigned app with no exceptions, so Observer too. You can turn it off in Windows Security > App & browser control > Smart App Control settings > Off. Your PC is then a bit less protected against unknown apps, but Microsoft Defender keeps running. If you turn it back on later, it blocks Observer again. On a school or work laptop the IT department may have locked this setting. Ask them in that case.

### Mac

1. Check which Mac you have: click the Apple logo in the top left and choose "About This Mac". If it says "Chip: Apple M…", click the "Mac (Apple chip)" button. If it says "Processor: Intel", click "Mac (Intel)".
2. Open the `.dmg` file and drag Observer to the Applications folder.
3. The first time, right-click Observer and choose "Open". If that doesn't work, go to System Settings > Privacy & Security and click "Open Anyway" at the bottom.

### Linux

1. Click the "Linux (AppImage)" button (works on almost any Linux) or "Linux (.deb)" (Ubuntu, Debian, Linux Mint).
2. AppImage: right-click it, choose Properties > Permissions and tick "Allow executing file as program". Then double-click it. Open a `.deb` with your software installer, or run `sudo apt install ./Observer-Linux.deb`.
3. Install Ollama yourself, because the wizard can't do that on Linux: `curl -fsSL https://ollama.com/install.sh | sh`.

On Linux, read-aloud and recording system audio don't work. Encrypted storage needs a keyring (GNOME Keyring or KWallet), which most desktops already have running.

### Opening it for the first time

Observer asks which language you want and what you'll use it for (student, teacher, employee ...). Then the setup wizard starts: click "Install everything". It downloads the speech model, Ollama and the language model. That's a few GB, so do it at home on Wi-Fi. If that isn't possible at school, copy the `models` folder from a classmate's app data and check it with the wizard.

A short tour then shows where everything is. Record a lesson with "Record live" or drag a recording into the window.

### Updating

Download the new version and install it over the old one. Your lessons and settings are kept.

## Why Observer?

The name comes from what I saw in class. Many students just sat there as observers: they listened, but little ended up on paper. I wanted an assistant that observes too, but then turns it into something useful.

It started with a remark from a classmate. He said that a Mac app with a normal interface for an AI that listens along would cost money. I bluffed that I'd build one myself right away and give it to the class. Everyone can eat from the fruit tree I planted.

I get the frustration because I feel it myself. I'm lazy: I want to process a lesson in my head first and read it back calmly later, without taking notes during class. Taking notes is multitasking. You write while you listen and actually want to ask a question, and in some courses the material simply goes too fast for that.

As a student entrepreneur and owner of the brand CBNO, with Knoxec as its cybersecurity branch, I wanted Observer to fit the same visual style. The app stays free, though. Everything runs locally on your own laptop, with no account and no subscription.

## What Observer can do

When you start, you pick a role: student, teacher, employee, researcher or journalist, content creator, or something else. Observer adapts its words, its notes and its tools to that role. You can change it later in Settings.

Recording and transcribing:
- transcribe a recording or video (mp3, m4a, wav, flac, ogg, mp4, mkv, webm)
- listen along live during a lesson, meeting or interview, with an "Important" button (shortcut B) and "What did I miss?" for the last 5 minutes
- record system audio, e.g. a call in Teams or Zoom (Windows, and macOS 14.6 or newer without extra software)
- noise reduction, technical terms per subject or project, and speaker recognition (experimental)
- keep the recording to listen back later, encrypted

Notes for your role:
- students: study notes with a summary, key terms, an explanation per topic and practice questions
- teachers: a lesson report with test questions
- employees: meeting notes with decisions and action items
- researchers and journalists: themes and key quotes
- content creators: show notes and highlights
- for everyone: add slides or a PDF for better notes, and type your own notes during the recording; the language model uses them as a guide

Working with your notes:
- ask questions about everything at once, with sources and timestamps
- everything bundled per subject or project: students and teachers get a study guide with a practice exam, everyone else a dossier with an overview and a glossary
- flashcards, a quiz and daily review (spaced repetition) for students and teachers
- a reading view for dyslexia (OpenDyslexic, Atkinson Hyperlegible) and read-aloud with your own computer's voices
- exam mode: one click saves a recording that is still running and shuts down Observer, Ollama and the language model completely, so proctoring software doesn't see a recorder or AI running during an exam

Exporting and sharing:
- PDF, Word, Markdown, Anki cards, subtitles (.srt) and text with timestamps
- templates for your own house style, which can also be taken from a Word document
- share with someone on the same network with Knoxec Sharing Technology: encrypted, from computer to computer, without the cloud ([how it works](docs/SHARING.md)). If they use Observer in another language, the local language model translates the notes into theirs
- Notion and Todoist with your own key, and an MCP server so Claude Desktop can read your notes
- a timetable or calendar (ICS) that fills in the subject or project and tells you when it starts

Observer adapts to your role: student, teacher, employee, researcher or journalist, content creator or something else. An employee gets meeting notes with decisions and action items instead of practice questions, for example.

## What it looks like

After the lesson, the local language model turns it into study notes: a summary, key terms, an explanation per topic and practice questions. You can read and edit everything.

![Reviewing and editing study notes](docs/images/en-review.png)

Practise with flashcards and a quiz, made from the key terms and practice questions.

![Flashcards](docs/images/en-practice.png)

Ask a question about all your lessons at once. The answer points to the lesson and the moment it came from.

![Asking questions about your lessons](docs/images/en-ask.png)

A study guide per subject with an overview, a glossary and a practice exam.

![Study guide per subject](docs/images/en-subjects.png)

A calm reading view, with a typeface for dyslexia and read-aloud using your own computer's voice.

![Reading view](docs/images/en-read.png)

## For developers

Requirements: Node 20 or newer, Rust (stable), CMake, LLVM (libclang) and a C++ compiler. On Windows: Visual Studio Build Tools. For GPU on Windows: the Vulkan SDK.

```bash
npm install
npm run tauri dev -- --features vulkan     # develop (Windows with GPU)
npm run tauri build -- --features vulkan   # Windows installer with GPU
npm run tauri build                        # Windows installer without GPU
npm run tauri build -- --features metal    # Mac installer with GPU
cargo test -p scribe_core --features whisper
cargo test -p observer
python scripts/check-i18n.py               # checks all translations
```

On Windows the Vulkan build fails on a path that's too long if the build folder is deep. So set a short one: `setx CARGO_TARGET_DIR "A:\ot"` (or another short folder).

### Structure

- `core/`: logic without a user interface, with tests. Downloads with checksums, Whisper, live recording, Ollama, study notes, study guide, review, sharing (Knoxec Sharing Technology), PDF via Typst, Word, encrypted storage, MCP server.
- `core/manifest.json`: everything the wizard may download (URL, size, SHA-256).
- `src-tauri/`: the Tauri app, with the commands and the library.
- `src/`: the interface in React and Tailwind CSS 4.
- `src/i18n-*.ts`: translations. Dutch is the source language: `t("Dutch text")`.
- `.github/workflows/`: tests on every push, and installers for Mac and Windows on a tag (e.g. `v0.2.0`).

### Translations

Every text in the app is written in Dutch in the code, with a translation in `src/i18n-en.ts`, `i18n-fr.ts`, `i18n-de.ts` and `i18n-ar.ts`. After a change, `python scripts/check-i18n.py` shows what's missing. If a translation is missing, the app shows the English one. The French, German and Arabic texts haven't been checked by a native speaker yet; improvements are welcome.

### Logo and name

- The logo is in `src/assets/logo.png` (app) and `assets/logo.png` (exports). Make new app icons with `npx tauri icon assets/logo.png`.
- The name is in `src/brand.ts`, `APP_NAME` in `src-tauri/src/lib.rs` and `productName` in `src-tauri/tauri.conf.json`.

### Security and privacy

- No content goes over the network unless you ask for it: sharing with someone on the same network (Knoxec Sharing Technology: encrypted with ChaCha20-Poly1305, key derived from the code with SPAKE2, details in [docs/SHARING.md](docs/SHARING.md)), or exporting to Notion or Todoist.
- Downloads only go to the hosts in the manifest, over HTTPS. Ollama is reached on `127.0.0.1`, without a proxy.
- The webview has a strict CSP and makes no network requests itself.
- Transcripts, study notes, audio and keys for Notion and Todoist are stored encrypted on disk (ChaCha20-Poly1305). The key is in the Keychain (macOS) or Credential Manager (Windows). If that isn't available, Observer stores nothing on disk.
- The MCP server is off by default, can only read and doesn't listen on the network.
- Whisper models are checked with SHA-256. The Ollama installer has no fixed hash, because Ollama only publishes its latest version. It comes from ollama.com over HTTPS.
- Exported files (PDF, Word, Markdown) aren't encrypted.
- The full privacy policy is in [PRIVACY.md](PRIVACY.md).

### Known limitations

- Recording system audio on a Mac works from macOS 14.6, without extra software: the Mac asks for permission the first time. On an older Mac you can use the free BlackHole, which you install yourself and pick as the microphone.
- Speaker recognition is experimental and works best with clear turns and little noise.
- Sharing doesn't work on Wi-Fi that isolates devices from each other, which is common on school networks. Use a hotspot or enter the IP address.
- With 4 GB of video memory the language model sometimes runs partly on the processor, especially if you use "What did I miss?" during a live recording. It works, just slower.
- Read-aloud works on Windows and macOS, not on Linux.
- The language model can make mistakes. Always read the notes through.

## License

Copyright 2026 Ilias Belkhou. Licensed under the [Apache License 2.0](LICENSE).
Anyone who distributes Observer or a derived work must keep the attribution in [NOTICE](NOTICE).
Open-source components used: see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
