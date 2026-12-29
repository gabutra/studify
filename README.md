# Studify

![Studify: type a request, get a set of stud-style cube pets](docs/banner.png)

*Banner is an AI-generated illustration. The screenshots below are the real app.*

Studify is a native Windows chat app that builds sets of stud-style Roblox models.
Tell it how many, which theme and which style; subagents build them one by one.
Rust + Slint, drawn entirely by the CPU. No Electron, no GPU, one self-contained `.exe`.

![A chat with six generated pets](docs/chat.png)

| Start | Large preview | Model settings |
|---|---|---|
| ![Home screen](docs/home.png) | ![Preview](docs/preview.png) | ![Settings](docs/settings.png) |

## Features

- Chat interface with saved conversations
- Any OpenAI-compatible API: Ollama, LM Studio, llama.cpp, or a hosted one with a key
- Up to 100 models per request, built 4 at a time; a rejected reply is retried once
- Cube pet kit: ears, horns, wings, tails, crowns, faces. Props are built from boxes
- OBJ + MTL export to `Documents\Studify`

## Run

Needs [Rust](https://rustup.rs) 1.95 or newer.

```
cargo run --release            # the app
cargo run --release -- --demo  # six sample pets, no AI model needed
cargo test --release
```

1. Open **Settings**, pick your API URL, model name and key.
2. Ask: *"12 cute pets for a sakura zone, one legendary"*.
3. Import the OBJ files with Roblox Studio's 3D Importer.

## How it works

The chat model answers you and, when you ask for models, returns a short order: a shared brief and one line per model.
One subagent per line replies with a small JSON description; the code turns it into geometry, so the style stays consistent even with small models.

| File | Role |
|---|---|
| `src/agents.rs` | chat agent and subagents |
| `src/model.rs` | JSON format and validation |
| `src/geo.rs` | pet kit |
| `src/render.rs` | CPU rasterizer, studs, outline |
| `src/export.rs` | OBJ export |
| `src/ui.rs`, `src/main.rs` | interface and app logic |

## Limits

- Not yet tried against a real language model, only against a fake server in the tests.
- Studs appear in the app's preview only. In Studio, use Plastic with a studs MaterialVariant.
- The API key is stored in plain text in `%APPDATA%\Studify\settings.json`.

## License

MIT
