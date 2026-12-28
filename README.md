# Studify

Ask for a whole set of stud-style models ("75 pets, deep sea theme") and let AI subagents build them, one by one.
Native Windows app written in Rust, drawn on the CPU (no Electron, no webview).

![Studify](docs/screenshot.png)

- Works with any OpenAI-compatible endpoint: a local one (Ollama, LM Studio, llama.cpp) or a hosted one with your API key.
- Each model is saved in `studify-export/` as a Luau script: paste it in the Roblox Studio command bar.
- **Try one sample** first, then **Generate all**.

The API key stays in memory and is only sent to the URL you typed.
You can prefill `STUDIFY_API_URL`, `STUDIFY_MODEL`, `STUDIFY_API_KEY`.

## Build

    cargo run --release
    cargo test --release

`index.html` is the design mockup (https://gabutra.github.io/studify/), not the app.

Built with AI assistance. MIT license.
