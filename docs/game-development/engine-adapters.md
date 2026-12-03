# Game engine adapters

## The contract: `GameEngineAdapter` (`crates/omni-game-api`)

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

This is a standalone trait, **not** `omni_adapter_api::Adapter` — see
[overview.md](overview.md#why-rai-game--doesnt-go-through-rai-build-target)
for why. It is still built on the same foundations as every other
adapter in this project:

- **Explicit capabilities, not assumed ones.** `GameEngineCapabilities`
  is a set of booleans an adapter *declares*; a caller checks it before
  calling an operation — the same discipline `Adapter::manifest()
  .capabilities` already enforces for `test`/`dev` on the existing
  adapters.
- **Three honestly distinct outcomes**, via `OperationOutcome`:
  - `supported: false` — this adapter never claims to do this.
  - `supported: true, attempted: false` — claimed, but a prerequisite
    (almost always the engine binary itself) was missing.
  - `supported: true, attempted: true` — a real subprocess ran;
    `succeeded` reflects its real result.
  No code path in either adapter fabricates a success to look more
  complete than it is.
- **The same safe subprocess mechanism.** `omni-godot-adapter` calls
  `omni_adapter_api::process::run_tool`/`controlled_env_with` — no
  shell, controlled cwd/env, enforced timeout — exactly like
  `android-gradle` shells out to Gradle and `windows-desktop` shells
  out to `rustc`.
- **Never trust a claimed success without re-reading the artifact.**
  `inspect_artifact` opens an exported APK as a real zip archive and
  checks for a nonempty `AndroidManifest.xml` entry (mirroring
  `android-gradle`'s own `verify_apk`), or checks a Windows executable's
  real `MZ` DOS-header magic bytes.

## The Godot adapter (`crates/omni-godot-adapter`)

Real, in-process Rust that discovers and shells out to a real `godot`
executable:

- **Detection** (`toolchain::find_godot_exe`): `GODOT_BIN` env var
  first, then `godot4`/`godot` on `PATH`, then a short list of common
  per-OS install directories. Godot ships as a single portable
  executable with no fixed install location (unlike the Android SDK,
  which Android Studio documents a default path for), so this is
  necessarily a best-effort search, not a guaranteed one.
- **Version probing**: `godot --version`, trimmed first stdout line.
- **Structural validation** (`validate_project`, no engine binary
  needed): confirms `project.godot` and the declared `main_scene`
  exist, that an `android`/`windows` config block exists when that
  platform is targeted, and that `export_presets.cfg` exists when any
  export-needing platform is targeted.
- **Engine-backed operations** (`import_assets`, `headless_validate`,
  `export_android`, `export_windows`): real `run_tool` invocations of
  `godot --headless --path <dir> --import`, `--quit`, and
  `--export-debug`/`--export-release "<preset>" <output>`. The preset
  names are pinned literals (`"Android"`, `"Windows Desktop"`) —
  Godot's own default preset names for those platforms — the same kind
  of deliberate, documented pin `android-gradle` uses for its AGP/
  Kotlin/compileSdk versions (ADR 0011), not independently
  configurable in this milestone.
- **Editor launch** (`launch_editor`): spawns `godot --editor --path
  <dir>` as a real, detached process and confirms it didn't exit
  immediately. Deliberately *not* built on `DevServePlan`/
  `ManagedProcess`'s readiness-line convention — a GUI editor has no
  "I'm ready" stdout line to watch for, and forcing that fit would be
  dishonest; see `crates/omni-game-api/src/lib.rs`'s `EditorLaunch` doc
  comment.

**Verification status**: every piece not requiring the real binary
(detection logic against fake paths, structural validation, artifact
inspection against hand-crafted zip/PE files) is unit-tested and
passing. Every piece requiring the real binary has not been exercised
end to end in this session — Godot is not installed on this
development machine. See ADR 0020.

## The Unreal adapter (`crates/omni-unreal-adapter`)

Deliberately limited to what's verifiable without an engine install:

- **Installation discovery** (`find_engine_root`): `UNREAL_ENGINE_ROOT`
  env var, then common Epic Games Launcher Windows install paths for
  recent versions (5.5–5.8).
- **`.uproject` validation** (`validate_uproject`): real structural
  JSON checks (`FileVersion`, `EngineAssociation` present) — no engine
  binary needed.
- **UAT discovery** (`find_uat`): looks for
  `Engine/Build/BatchFiles/RunUAT.bat`/`.sh` relative to a discovered
  engine root.
- **Every build-affecting operation** (`import_assets`,
  `headless_validate`, `launch_editor`, `export_android`,
  `export_windows`, `run_tests`) returns a clearly-coded BLOCKED result
  (`E-UNREAL-ENGINE-NOT-INSTALLED`) with an actionable suggestion —
  never an attempt, never a faked success.

Real prerequisites for Android packaging with Unreal, documented here
rather than assumed (see [android-export.md](android-export.md) for
sources): a real Unreal Engine installation (via the Epic Games
Launcher — requires a free Epic account, 30–100GB), its Android
platform support component, and the engine's own Turnkey-managed
Android SDK/NDK/JDK (NDK r27c for the current 5.7/5.8 line).

## Adding a third engine later

A future engine adapter implements `GameEngineAdapter` the same way:
real detection, structural validation independent of the binary, real
subprocess calls through `run_tool` for anything that needs the
binary, and honest `OperationOutcome`/`GameBuildOutput` results. No
change to `crates/omni-game-api` or the CLI dispatch in
`crates/omni-cli/src/commands/game.rs::engine_adapter` should be needed
beyond adding one more match arm and updating
`specs/game-project.schema.json`'s `engine.name` enum.
