# Studify

A native Windows chat app that builds stud-style Roblox models: cube pets and blocky props.
Rust + Slint, drawn entirely by the CPU. No Electron, no GPU.

![screenshot](docs/screenshot.png)

## Use

1. `cargo run --release` (`-- --demo` shows three built-in pets with no AI model).
2. **Settings**: pick an OpenAI-compatible API (Ollama, LM Studio, llama.cpp or hosted), model name, key if needed.
3. Chat: say how many models, the theme, the style. Ctrl+Enter sends.

Models are saved to `Documents\Studify` as OBJ + MTL (import with Studio's 3D Importer).
Studs are drawn in the app's preview only: in Studio, set the parts to Plastic with a studs MaterialVariant.

Settings, including the key in plain text, are stored in `%APPDATA%\Studify\settings.json`.

MIT license.
