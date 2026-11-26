# Security policy

Observer is built to keep recordings, transcripts and notes on your own computer. If you find a way around that, I want to hear about it.

## Supported versions

Only the latest release gets security fixes. Update to the newest version before you report something.

## Reporting a vulnerability

Please don't open a public issue for a security problem. Report it privately instead:

1. Go to the [Security tab](https://github.com/CBNO-GIT/Knoxec-Observer/security) of this repository.
2. Click "Report a vulnerability" and fill in the form.

Useful to include: the Observer version, your operating system, what an attacker can do, and the steps to reproduce it. A proof of concept helps. Reports in English or Dutch are both fine.

I try to reply within a week. Once a fix is out, I'm happy to credit you in the release notes, unless you'd rather stay anonymous.

## What is protected

- Transcripts, notes, audio and the keys for Notion and Todoist are stored encrypted on disk (ChaCha20-Poly1305). The key is kept in the Keychain (macOS) or Credential Manager (Windows).
- Sharing with a classmate is encrypted with ChaCha20-Poly1305. The key comes from the share code through SPAKE2, so someone listening on the network can't read the data or work out the code. After three wrong codes, sharing stops.
- The MCP server is off by default, can only read, and only talks to the app that started it (stdio, no network port).
- The webview has a strict Content Security Policy and makes no network requests itself.
- Whisper models are checked with SHA-256 before use.

## Known limitations

These are known and not considered vulnerabilities on their own:

- Exported files (PDF, Word, Markdown, Anki, subtitles) are not encrypted.
- Any program running as the same user can ask the Keychain or Credential Manager for the storage key.
- Ollama listens on localhost without authentication. Other programs on the same computer can use it.
- The Ollama installer has no fixed checksum, because Ollama only publishes its latest version. It is downloaded from ollama.com over HTTPS.
- The installers are not code-signed yet, so Windows and macOS show a warning the first time.

## Out of scope

Problems in Ollama, the language models, Whisper or other third-party software should go to those projects. If Observer uses them in an unsafe way, that is in scope.
