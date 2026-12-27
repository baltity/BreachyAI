# BreachyAI Desktop

Windows desktop client written in Rust. AI requests currently use local Ollama at localhost:11434.

## Build
Install Rust from https://rustup.rs/ and Ollama from https://ollama.com/download. Run build-windows.bat or cargo build --release. Output: target/release/breachyai-desktop.exe.

## Automatic updater
The app checks the latest public GitHub Release on startup. When a newer version is available, use **Download & install**. The app downloads the release asset and launches a small Windows script to replace the executable after the app closes, then restarts it.

To publish an update:
1. Increase the version in Cargo.toml.
2. Commit and push the changes to main.
3. Create a tag matching that version, e.g. git tag v0.1.1 && git push origin v0.1.1.
4. GitHub Actions builds the Windows executable and attaches breachyai-desktop.exe to the GitHub Release.

Model presets: Lite qwen2.5:1.5b, Bite llama3.2:3b, Hearchy qwen2.5:7b. This MVP does not yet include BreachyAI account login or cloud chat synchronization.
