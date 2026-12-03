# Game architecture

How the pieces fit together, end to end — for readers who want the
full picture in one page rather than following links through
`overview.md`/`engine-adapters.md`/`project-format.md`.

## Layered view

```
omni.yaml (existing project manifest)
  └── game: { entry: game/game.yaml }          [additive, optional]
        │
        ▼
game.yaml (omniforge.dev/game-project/v1)        [core-validated]
  - metadata, engine, game_type, target_platforms, main_scene
  - assets / world / rendering / input / physics
  - android / windows / build_profiles / performance_targets / test
        │
        ▼
GameEngineAdapter (crates/omni-game-api)          [standalone trait]
  detect / validate_project / import_assets / headless_validate /
  launch_editor / export_android / export_windows / run_tests /
  inspect_artifact
        │
        ├── omni-godot-adapter    (real; engine execution Blocked)
        ├── omni-unreal-adapter   (detection/.uproject-validation only)
        ├── omni-bevy-adapter     (real; verified buildable today)
        └── omni-unity-adapter    (detection/module/license-aware only)
        │
        ▼
rai game <init|validate|engines|doctor|dev|build|export|test|info|assets|templates>
  (crates/omni-cli/src/commands/game.rs)
```

## Why a separate path from `rai build <target>`

Every target `rai build` already knows about (`web`, `android` via
`android-gradle`, `windows` via `rustc`, `backend`) ultimately builds
one of OmniForge's own *components* — a `component.yaml` plus a
template/source file OmniForge itself resolves against a declared
interface. A real Godot/Unreal/Unity project, or a real Bevy crate, is
not decomposed into OmniForge components at all; it's a whole,
engine-owned (or Cargo-owned) project tree the engine/toolchain
understands end to end. Routing it through `omni-core`'s component
resolver would mean inventing a fake component just to satisfy a model
that doesn't fit — so `rai game *` calls a `GameEngineAdapter` directly
instead, entirely independent of `targets:`/the per-component build
orchestrator. See `crates/omni-game-api/src/lib.rs`'s own module
documentation for the complete reasoning.

## Why `GameEngineAdapter` is a separate trait from `Adapter`

For the same reason as above: `Adapter::validate`/`compile` take a
`BuildContext` built from resolved *components*, which doesn't exist
for a game project. `GameEngineAdapter`'s methods take a project
directory and a parsed `GameProjectManifest` directly.

## The honesty primitives

Two small types carry "is this real" information through the whole
system, used consistently by every adapter:

- **`OperationOutcome`** (`supported`/`attempted`/`succeeded` +
  diagnostics) — distinguishes "this adapter never claims to do this"
  from "claimed, but a prerequisite was missing" from "really ran, and
  here's whether it passed."
- **`GameBuildOutput`** — the build/export equivalent, always carrying
  real diagnostics on failure, never a bare `true`/`false`.

Every CLI command prints whatever diagnostics these carry, in full —
`rai game build android` failing with `E-GODOT-TOOLCHAIN-MISSING` is
exactly as visible to a user as a real export succeeding.

## Where real subprocess execution happens

`omni_adapter_api::process::run_tool`/`controlled_env` — the exact
same no-shell/controlled-environment/enforced-timeout mechanism
`android-gradle` uses for Gradle and `windows-desktop` uses for
`rustc`. `omni-godot-adapter` and `omni-bevy-adapter` both call this
directly; `omni-unity-adapter` deliberately never calls it at all
(see that adapter's own module doc for why — an unlicensed Unity
batchmode invocation can hang rather than fail cleanly, so it's never
attempted).

## Where artifact verification happens

`omni_game_api::artifact::inspect` — opens a produced APK as a real
zip archive and checks for a nonempty `AndroidManifest.xml`, or checks
a Windows executable's real `MZ` DOS-header bytes. Shared by both
`omni-godot-adapter` and `omni-bevy-adapter` (moved out of the Godot
adapter into `omni-game-api` specifically so Bevy could reuse it
without duplicating the logic).

## Where this is tested

- Schema: `crates/omni-core/src/schema.rs`.
- Adapter contract/manifest loading: `crates/omni-game-api/src/*`.
- Each adapter's own detection/validation/artifact logic:
  `crates/omni-{godot,unreal,bevy,unity}-adapter/src/*` (unit tests)
  and `tests/compile.rs` (structural + gated real-build integration
  tests).
- CLI: `crates/omni-cli/tests/game_command.rs`.
