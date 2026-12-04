# Adding a new game-engine adapter

Game engines are a **deliberately separate contract** from the
`Adapter` trait covered in [ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md).
A real Godot/Unreal/Bevy/Unity project is a whole engine-owned project
tree, not a set of OmniForge components — see
[docs/architecture.md](architecture.md) and
[docs/game-development/overview.md](game-development/overview.md) for
why `rai game *` is a separate CLI surface from `rai build <target>`.

## The real trait (`crates/omni-game-api/src/lib.rs`)

```rust
pub trait GameEngineAdapter {
    fn engine_name(&self) -> &'static str;
    fn game_capabilities(&self) -> GameEngineCapabilities;
    fn detect(&self) -> EngineDetection;
    fn validate_project(&self, project_dir: &Path, project: &GameProjectManifest) -> Diagnostics;
    fn import_assets(&self, project_dir: &Path) -> OperationOutcome;
    fn headless_validate(&self, project_dir: &Path) -> OperationOutcome;
    fn launch_editor(&self, project_dir: &Path) -> Result<EditorLaunch, Diagnostic>;
    fn export_android(&self, project_dir: &Path, project: &GameProjectManifest, output_dir: &Path, release: bool) -> GameBuildOutput;
    fn export_windows(&self, project_dir: &Path, project: &GameProjectManifest, output_dir: &Path, release: bool) -> GameBuildOutput;
    fn run_tests(&self, project_dir: &Path, project: &GameProjectManifest) -> OperationOutcome;
    fn inspect_artifact(&self, artifact_path: &Path) -> ArtifactInfo;
}
```

Eleven methods, not one — significantly more surface than the plain
`Adapter` trait, because a game engine adapter has to model each engine's
own editor, headless CLI, and per-platform export separately, rather
than a single generic `compile`.

## What each of the four existing adapters actually implements, and why

Read [ADR 0020](decisions/0020-game-engine-selection.md) (the full,
sourced evidence behind these choices) before writing a fifth. In
summary:

- **Godot** (`crates/omni-godot-adapter`) — every method is real,
  calling a real `godot` CLI binary via `process::run_tool` for anything
  that needs the engine itself. Chosen for the first verified slice
  because it's MIT-licensed, installs without an account, and has a
  genuinely first-class headless CLI (`--headless --export-*`/
  `--check-only`/`--import`) — exactly the shape `rai game *` needs.
  Status today: implemented and unit-tested; real engine invocation is
  **Blocked** in the reference development environment (Godot isn't
  installed there) — `detect()` correctly reports it missing rather
  than faking success.
- **Unreal** (`crates/omni-unreal-adapter`) — `detect()` and
  `validate_project()` (installation/`.uproject`/UAT discovery) are
  real and need no engine binary; every build-affecting method
  (`export_android`, `export_windows`, `headless_validate`, `run_tests`)
  returns a `BLOCKED` outcome, documented, not hidden — Unreal needs an
  Epic account and a 30-100GB install not available in the reference
  environment.
- **Bevy** (`crates/omni-bevy-adapter`) — the only engine **implemented
  and verified end to end**, because a Bevy "project" is a normal Rust
  crate: `headless_validate` is `cargo check`, `run_tests` is
  `cargo test`, `export_windows` is `cargo build` followed by genuinely
  launching the resulting `.exe`. No separate editor binary exists for
  Bevy, so `launch_editor` is the closest real equivalent (`cargo run`).
- **Unity** (`crates/omni-unity-adapter`) — `detect()` finds the real
  installed Unity Hub version and inventories installed modules/license
  files; every build-affecting method is `BLOCKED` because the real
  install here has no activated license and no Android module — the
  adapter deliberately never attempts an unlicensed batchmode build
  (real risk of hanging rather than failing cleanly).

## Steps for a new engine

1. **Confirm the engine has a real, scriptable headless/CLI surface.**
   This is the single biggest practical requirement — Godot's
   `--headless` flags and Unreal's UAT/UBT both qualify; an engine with
   no non-interactive build path at all would need a fundamentally
   different adapter shape (or wouldn't fit this architecture).
2. **Implement `detect()` first**, with real on-disk/registry probing
   (env var, `PATH`, common install directories) — this is the one
   method every other method depends on being accurate, and it needs no
   engine binary to test.
3. **Implement `validate_project()`** against `GameProjectManifest`
   (from `game.yaml`, schema `specs/game-project.schema.json`) —
   structural checks only (files exist, fields are sane), still no
   engine binary required.
4. **Implement the remaining methods**, each returning a `BLOCKED`
   `OperationOutcome`/`GameBuildOutput` honestly if the real engine
   genuinely isn't available on the machine running the code — never a
   fabricated success. This is the project's own hard, enforced norm
   (see [docs/game-development/overview.md](game-development/overview.md)'s
   "Status, honestly" table for the exact pattern to follow).
5. **The real engine installation is almost always the hard,
   environment-dependent part — not the adapter code.** Writing
   `detect`/`validate_project` is a bounded, testable task; getting a
   real `export_android`/`export_windows` genuinely verified requires
   an actual local engine install, which may not exist on your
   development machine (exactly the situation Unreal/Unity/Godot are in
   here) — plan your contribution's scope around that reality rather
   than assuming you can claim "Implemented" for a build path you
   cannot actually run.
6. **Register and wire into `rai game *`.** `crates/omni-cli/src/commands/game.rs`
   dispatches to the configured engine's adapter based on `game.yaml`'s
   `engine` field — add your engine to the enum/match there.
7. **Tests.** Mirror `crates/omni-godot-adapter/tests/compile.rs` or
   `crates/omni-bevy-adapter/tests/compile.rs` for the split between
   fast structural tests and a real (possibly env-var-gated) end-to-end
   test — see [TESTING_NEW_INTEGRATIONS.md](TESTING_NEW_INTEGRATIONS.md).
8. **Documentation.** `docs/cli-reference.md`'s per-engine capability
   table, `README.md`'s game-engine status table, and
   `docs/roadmap.md`'s "Game development" section each need a new,
   honestly-worded row — follow the exact wording style used for the
   other four engines (Implemented / Implemented+verified / Blocked,
   never "supported" as a vague catch-all).
