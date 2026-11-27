# Code signing policy

Observer's Windows downloads are signed, so Windows can check that they come from this repository and that nobody changed them on the way.

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

**Status:** not active yet. Until SignPath Foundation accepts the project, the Windows downloads are unsigned. This page will say from which version on they are signed.

## What gets signed

- the Observer app (`observer.exe`)
- the uninstaller that comes with it (`uninstall.exe`)
- the Windows installer (`Observer-Windows-setup.exe`)

Only files built from the source code in this repository are signed, and only by the release workflow ([`.github/workflows/release.yml`](.github/workflows/release.yml)) on GitHub-hosted runners. Nothing built on a personal computer gets signed.

Files from other projects are not signed with this certificate. The installer uses a few NSIS plugin DLLs while it runs. They come from NSIS and Tauri and are not installed on your computer. The macOS and Linux downloads are not covered by this policy.

## How a release gets signed

1. A version tag (for example `v0.2.2`) starts the release workflow.
2. GitHub Actions builds the app and hands the files to SignPath as a workflow artifact.
3. SignPath checks that the files come from this repository and this workflow.
4. The approver looks at the signing request and approves it by hand. Every release needs this, twice: once for the app and the uninstaller, once for the installer.
5. The signed installer is attached to the GitHub release.

## Team roles

- Committers and reviewers: [Ilias Belkhou](https://github.com/CBNO-GIT)
- Approvers: [Ilias Belkhou](https://github.com/CBNO-GIT)

Everyone in these roles uses multi-factor authentication for GitHub and SignPath.

## Privacy policy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

Observer has no accounts, no analytics and no telemetry. Recordings, transcripts and notes stay on your computer, stored encrypted. This is what Observer does on the network, each time only because you asked for it:

- During setup it downloads the speech recognition models from Hugging Face and the Ollama installer from ollama.com. Through Ollama it downloads the language model.
- It talks to Ollama on your own computer (`127.0.0.1`) to write notes.
- When you share a lesson with a classmate, it goes over the local network, encrypted end to end (SPAKE2 and ChaCha20-Poly1305). There is no server in between.
- When you link a calendar, Observer fetches that calendar link to show your next lessons.
- When you connect Notion or Todoist and export a lesson, Observer sends it there. The keys are stored encrypted on your computer.

## Reporting a problem

See [SECURITY.md](SECURITY.md).
