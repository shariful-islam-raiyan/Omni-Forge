# 34. Using the Bevy adapter

## Purpose and expected outcome

Build and run a real Bevy game through `rai game *` — the one engine
integration in this project that has gone all the way from "code
exists" to "a real, launched executable," verified in this repository's
own history, not just claimed.

## Prerequisites

- A Rust toolchain (the same one that builds `rai` itself — no new
  install needed; Bevy is a normal Cargo dependency, not a separate
  engine binary).
- [32. Understanding OmniForge game development architecture](32-game-development-architecture.md)

## Why Bevy is different from the other three engines

Godot, Unreal, and Unity are all separate binaries/installations this
project's own development machine either doesn't have or can't fully
license. Bevy is a Rust *crate* (`bevy` on crates.io) — if you can
build `rai` itself, you can build a Bevy game, with the exact same
`cargo`/`rustc` toolchain. This is why it's the only engine with a real,
automated, repeatable end-to-end proof rather than an implemented-but-
Blocked adapter.

## Status, stated plainly

**Implemented and verified end to end.** `examples/bevy-2d-platformer`
has a real, gated E2E test (`OMNIFORGE_RUN_BEVY_E2E=1`) confirming a
real `cargo build` compiles a real, launchable `.exe`.
`examples/bevy-3d-thirdperson` was verified once, manually, when added
— it isn't yet covered by that same automated test.

## Try it yourself

```sh
cd examples/bevy-2d-platformer
rai game validate     # prints "game project (bevy): OK"
rai game doctor       # confirms the real installed cargo toolchain
rai game build windows   # real cargo check, then real cargo build
./dist/game/windows/bevy-2d-platformer-debug.exe   # arrow keys + space
```

**Expected result**: on a cold dependency cache, the first `rai game
build windows` genuinely takes several minutes (downloading and
compiling Bevy and its dependency tree) and produces a real, multi-
megabyte `.exe`. `rai`'s own artifact inspection opens the `.exe` and
confirms the real `MZ` DOS-header magic bytes before reporting success
— not just a file-exists check.

You can also bypass `rai` entirely and run `cd game && cargo run`
directly — this is a completely normal Rust/Bevy project. `rai` adds
orchestration (validation, a consistent CLI, artifact verification) on
top; it is not a replacement for `cargo`.

## What this example is (and isn't)

A minimal, original 2D platformer: one rectangle that walks left/right
and jumps, with gravity and a ground line — a **starter**, not a
feature-complete game. See
[docs/game-types/2d-platformer.md](../game-types/2d-platformer.md) for
the genre guide this feeds into.

## Why `main_scene: src/main.rs`

Bevy has no engine-native scene-file format the way Godot/Unity do.
`game.yaml`'s `main_scene` field is repurposed here to mean "the
crate's entry Rust file" — documented in
`specs/game-project.schema.json` and `crates/omni-bevy-adapter`.

## Known gaps

- **No Android export.** Bevy Android needs `cargo-apk`/`cargo-ndk` and
  the Android NDK, none of which are installed in this project's
  reference environment — `rai game export android` correctly reports
  `E-BEVY-ANDROID-TOOLCHAIN-MISSING` rather than attempting anything.
- **No asset-import step** — Bevy has none to orchestrate; assets load
  at runtime via `AssetServer`.
- Verified on Windows only; Linux/macOS builds are architecturally
  identical (same `cargo build`) but not exercised in this project's
  own history.

## Common errors

| Symptom | Cause | Fix |
|---|---|---|
| First build takes minutes | Cold Cargo dependency cache, downloading/compiling Bevy and its full dependency tree | Expected; subsequent builds reuse the cache and are much faster |
| `E-BEVY-ANDROID-TOOLCHAIN-MISSING` | `cargo-apk`/`cargo-ndk`/NDK not installed | Install them if you need Android export; otherwise stick to `windows` |

## Related tutorials

- [32. Understanding OmniForge game development architecture](32-game-development-architecture.md)
- [33. The Godot adapter](33-the-godot-adapter.md) — contrast with an engine that's Blocked here
- [docs/EXAMPLES.md](../EXAMPLES.md) — catalog entries for both Bevy examples.
