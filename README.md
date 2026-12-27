# BreachyAI Desktop

A Windows desktop client for [BreachyAI](https://ai.craby.site/chat). It uses the real web application, so the website and desktop share the same login, account, conversations, folders, model selector, and file attachments.

## Build locally

1. Install Rust from https://rustup.rs/.
2. Run `build-windows.bat`.
3. The executable is created at `target\\release\\breachyai-desktop.exe`.

## Automatic updates

The app checks the GitHub Releases API at startup and installs a newer Windows executable when one is published. If GitHub has no release yet or the update check fails, the app still opens normally. Releases are published by the GitHub Actions workflow when code is pushed to `main`.

## Phone access

Open https://ai.craby.site/chat on the phone and sign in with the same account. The Windows app is currently a desktop client, not a LAN server; it does not relay phone traffic through the PC.
