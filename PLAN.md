# Loop rules (read at every run)
1. In D:\dev\studforge: `git status`; commit and push anything pending BEFORE changing code.
2. Take the first unchecked item (or fix a bug you find). One item per run.
3. `cargo test --release` and `cargo build --release` must pass. Add a test for new logic.
4. Commit, push, tick the item, add one line to LOG.md (say what was NOT verified).
5. No personal data, no API keys in the repo, never force-push, only touch this folder.
   New crates only if unavoidable. No paid API calls: test with a fake local server.
6. Do not publish a release or submit anything to Clanker: that is the owner's call.
7. Stop the loop after 2026-12-28 12:00 (local), or if push fails twice.

# Backlog
- [ ] Retry a failed model once, sending the parse error back to the LLM; show failures as cards
- [ ] Stop button; progress "12 / 75"; choose how many subagents run at once
- [ ] Avoid duplicate ideas and top up when the planner returns fewer than asked
- [ ] Click a card: large view, rotate, delete, regenerate with a note
- [ ] Better CPU renderer: outlines, soft shadow, anti-aliasing, per-part screen bounds (speed)
- [ ] Part shapes beyond boxes (wedge, cylinder) in JSON, renderer and Luau export
- [ ] Export the whole set as one Luau script and as .rbxmx
- [ ] Check in current Roblox docs how studs should be applied to Parts and fix the export
- [ ] Save and reopen a set; remember URL and model (never the key)
- [ ] Style presets and a reference palette per set, so a series stays coherent
- [ ] Local model help: detect Ollama / LM Studio, list their models
- [ ] Make the window match the HTML mockup (own buttons and fields, hover states)
- [ ] App icon; silence the slint edition warning; GitHub Actions build (no release)
