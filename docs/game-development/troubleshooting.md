# Troubleshooting

This is this ecosystem's one `TROUBLESHOOTING.md`-equivalent page
(the mission's requested file list and this project's existing file
collide on a case-insensitive filesystem — `troubleshooting.md` and
`TROUBLESHOOTING.md` are the same file on Windows — so this single
page, now covering every engine adapter, serves both).

## `E-BEVY-TOOLCHAIN-MISSING`

No working `cargo` was found on `PATH`. This should not happen on a
machine that can build `rai` itself — if you see this, your shell's
`PATH` for this specific invocation is missing Rust; install it via
<https://rustup.rs> or check why this process's environment differs
from your normal shell.

## `E-BEVY-CARGO-TOML-MISSING` / `E-BEVY-DEPENDENCY-MISSING`

`game.yaml`'s project directory needs a real `Cargo.toml` declaring a
`bevy` dependency — a Bevy project is a normal Rust crate. Fix: add
`bevy = "0.14"` (or your chosen version) under `[dependencies]`.

## `E-BEVY-ENTRY-FILE-MISSING`

`main_scene` (repurposed for Bevy to mean the crate's entry Rust file,
e.g. `src/main.rs`) doesn't exist at the expected path.

## `E-BEVY-BUILD-FAILED`

A real `cargo build` exited non-zero. The diagnostic's explanation
carries the real `cargo`/`rustc` stderr tail — read that first, it's
a real Rust compile error, not something OmniForge invented.

## `E-BEVY-ANDROID-TOOLCHAIN-MISSING`

Bevy Android export needs `cargo-apk`/`cargo-ndk` and the Android NDK,
none of which this adapter assumes exist. Install the NDK (see
[`ANDROID-SETUP.md`](ANDROID-SETUP.md)) and the relevant cargo
subcommand, then re-run `rai game doctor`.

## `E-UNITY-NOT-INSTALLED`

No Unity editor found via `UNITY_EDITOR_PATH` or Unity Hub's default
install layout. Install Unity via Unity Hub:
<https://unity.com/download>.

## `E-UNITY-BUILD-BLOCKED`

Unity is installed but something else is missing — the diagnostic's
message names exactly what (no activated license, or no Android
module). See [`TOOLCHAIN-SETUP.md`](TOOLCHAIN-SETUP.md)'s Unity
section for the exact fix (both require the real Unity Hub UI; neither
can be scripted).

## `W-UNITY-NOT-LICENSED`

A warning (not an error) from `rai game engines`/`doctor` — Unity is
installed but has never been activated with a Unity ID. Every build-
affecting operation will report `E-UNITY-BUILD-BLOCKED` until this is
fixed by logging into Unity Hub.

## `E-GODOT-TOOLCHAIN-MISSING`

No real `godot` executable was found via `GODOT_BIN`, `PATH`, or the
common per-OS install directories `crates/omni-godot-adapter/src/toolchain.rs`
checks. Fix: install Godot 4.7+ from
[godotengine.org/download](https://godotengine.org/download), then
either put the executable on `PATH` or set the `GODOT_BIN` environment
variable to its full path. Confirm with `rai game doctor` or `rai game
engines`.

## `E-GAME-ANDROID-CONFIG-MISSING`

`game.yaml`'s `target_platforms` includes `android`, but no `android:`
block is configured. Fix: add an `android:` block with at least
`package` and `app_label` (see
`specs/game-project.schema.json`/`examples/open-world-android/game/game.yaml`
for the full shape).

## `E-GODOT-EXPORT-PRESETS-MISSING`

No `export_presets.cfg` was found in the project directory, but a
platform needing export is targeted. Fix: open the project in a real
Godot editor, go to Project > Export, add a preset literally named
`"Android"` (and/or `"Windows Desktop"`) — this adapter's pinned
convention, see [engine-adapters.md](engine-adapters.md) — and commit
the generated `export_presets.cfg`.

## `E-GODOT-MAIN-SCENE-MISSING` / `E-GODOT-PROJECT-FILE-MISSING`

`game.yaml`'s `main_scene` path (or `project.godot` itself) does not
exist where expected, relative to the directory containing `game.yaml`.
Fix: check the path is correct and the file actually exists; run `rai
game validate` to confirm after fixing it.

## `E-GODOT-EXPORT-FAILED`

The real `godot --export-debug`/`--export-release` invocation exited
non-zero. The diagnostic's explanation field carries the tail of
Godot's own stderr output — read that first; this is Godot's real
error, not something OmniForge invented. Common real causes (per
Godot's own documentation, not independently verified against this
exact failure mode in this session): a mismatched export template
version, a missing/misconfigured debug keystore, or an Android SDK
component Godot's editor settings don't point at correctly.

## `E-GAME-ARTIFACT-VERIFY`

The export command reported success, but the resulting file didn't
pass real verification (not a valid zip with a nonempty
`AndroidManifest.xml` for an APK, or missing the `MZ` DOS header for a
Windows executable). This means something produced a file at the
expected path that isn't a real, valid artifact — worth investigating
as a genuine bug, not a flaky check, since the verification step is
deliberately strict (see [engine-adapters.md](engine-adapters.md)'s
"never trust a claimed success" principle).

## `E-UNREAL-ENGINE-NOT-INSTALLED`

Expected in this environment — Unreal Engine is not installed, and
every build-affecting Unreal operation reports this rather than
attempting anything. See
[`docs/decisions/0020-game-engine-selection.md`](../decisions/0020-game-engine-selection.md).
If you have a real Unreal installation, set `UNREAL_ENGINE_ROOT` to its
root directory (the one containing `Engine/`) and re-run `rai game
doctor` — detection should then succeed, though build/export operations
remain unimplemented regardless (see
[engine-adapters.md](engine-adapters.md)).

## `error: no 'game' block configured in omni.yaml`

`rai game *` commands (other than `init`) need `omni.yaml`'s optional
`game.entry` field set. Run `rai game init` first, then add the printed
`game: { entry: game/game.yaml }` block to `omni.yaml` yourself (this
command deliberately does not auto-edit your `omni.yaml`'s existing
formatting/comments — see `crates/omni-cli/src/commands/game.rs::init`).

## The scaffolded project opens but looks wrong in the editor

The `rai game init`-scaffolded `project.godot`/`main.tscn`/
`export_presets.cfg` are real but intentionally minimal (an empty
scene, a placeholder export preset with no real keystore/icon
configuration) — they exist so `rai game validate` has something real
to check immediately, not as a finished starting point. Open the
project in a real Godot editor to build it out.
