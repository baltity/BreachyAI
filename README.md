# BreachyAI Desktop

BreachyAI Desktop is a Windows desktop window for the real BreachyAI web app at
https://ai.craby.site/chat.

It deliberately uses the same web frontend rather than a separate native
redesign. This keeps the desktop interface, login, account, chat history,
folders, folder instructions, themes, model selector and supported file
attachments in sync with the website.

## Build

1. Install Rust from https://rustup.rs/.
2. Run `build-windows.bat`.
3. The executable is created at `target/release/breachyai-desktop.exe`.

The app requires an internet connection and uses the existing BreachyAI
Cloudflare service for authentication, chat storage and AI inference.

## Phone access

The phone can use the same account and chats by opening
https://ai.craby.site/chat in its browser. This release does not yet turn the
Windows computer into a local-network server; the website remains the shared
service.
