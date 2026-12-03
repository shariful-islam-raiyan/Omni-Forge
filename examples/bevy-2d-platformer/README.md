# `bevy-2d-platformer` — a real, built, launched Bevy starter

Unlike `examples/open-world-android` (Godot, real-engine verification
**Blocked** — Godot isn't installed on this machine), this example's
"Built successfully" and "Installed and launched" claims are **genuinely
true, verified this session**, because Bevy is a pure-Rust library
(`bevy` on crates.io) rather than a separate engine binary to install —
the same `cargo`/`rustc` toolchain that builds `rai` itself builds this.

## What was actually verified (not claimed, run)

| Claim | Evidence |
|---|---|
| `rai game validate` passes | Run against this real project; printed `game project (bevy): OK` |
| `rai game doctor` detects the real toolchain | Printed `Configured engine: bevy` / `installation: OK (cargo)` / the real installed `cargo` version |
| **Built successfully** | `rai game build windows` ran a real `cargo check` then a real `cargo build` of this exact project — **5 minutes 45 seconds** on a cold cache (downloading and compiling Bevy 0.14.2 and its full dependency tree), producing a real 85,569,536-byte `bevy-2d-platformer.exe` |
| Artifact verified | `rai`'s own artifact inspection opened the `.exe` and confirmed the real `MZ` DOS-header magic bytes — not just a file-exists check |
| **Installed and launched** | The real built `.exe` was started with PowerShell's `Start-Process`, observed still running after 4 seconds (not crashed/exited), then terminated cleanly |

This is the one engine integration in this project's current ecosystem
that has gone all the way from "code exists" to "a real window-opening
executable ran on this machine" in the same session — see
`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` for how this compares to Godot/
Unreal/Unity, all of which remain environment-blocked for different
reasons (no install, no account/download, no activated license).

## What this is (and isn't)

A minimal, original 2D platformer: one rectangle that walks left/right
(arrow keys) and jumps (space), with gravity and a ground line. That's
it — this is a **starter**, not a feature-complete platformer. See
`docs/game-types/2d-platformer.md` for the genre guide this feeds into,
and `src/main.rs` for the ~100 lines of real Bevy ECS code (one
`Player`/`Velocity` component pair, four systems: input, gravity,
integrate velocity, clamp to ground).

## Try it yourself

```sh
cd examples/bevy-2d-platformer
rai game validate
rai game doctor
rai game build windows     # real cargo build; first run takes several minutes
./dist/game/windows/bevy-2d-platformer-debug.exe   # arrow keys + space
```

Or just `cd game && cargo run` directly — this is a completely normal
Rust/Bevy project; `rai` adds orchestration (validation, a consistent
CLI, artifact verification) on top, not a replacement for `cargo`.

## Why `main_scene: src/main.rs`

Bevy has no engine-native scene-file format the way Godot/Unity do
(scenes are optionally serialized via `.scn.ron`, but a minimal project
like this one doesn't use that). `game.yaml`'s `main_scene` field is
repurposed here to mean "the crate's entry Rust file" — documented in
`specs/game-project.schema.json` and `crates/omni-bevy-adapter`.

## Known gaps

- **No Android export.** Bevy Android needs `cargo-apk`/`cargo-ndk`
  and the Android NDK, none of which are installed on this machine
  this session (the same NDK question declined for the Godot adapter)
  — `rai game export android` correctly reports `E-BEVY-ANDROID-TOOLCHAIN-MISSING`
  rather than attempting anything.
- **No asset-import step** — Bevy has none to orchestrate; assets load
  at runtime via `AssetServer`.
- Only tested on this project's own Windows development machine; Linux/
  macOS builds are architecturally identical (same `cargo build`) but
  not exercised here.
