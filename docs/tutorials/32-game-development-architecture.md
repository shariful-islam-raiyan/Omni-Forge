# 32. Understanding OmniForge game development architecture

## Purpose and expected outcome

Understand why `rai game *` is a separate CLI surface from `rai build
<target>`, what `GameEngineAdapter` actually requires an engine
integration to implement, and how `game.yaml` relates to `omni.yaml`.

## Prerequisites

- [09. Understanding the OmniForge architecture](09-omniforge-architecture.md)
- [12. Language and platform adapters](12-language-and-platform-adapters.md)

## Why `rai game *` doesn't go through `rai build <target>`

Every adapter behind `rai build <target>` (`web-static`,
`android-gradle`, `windows-desktop`, the backend adapters) ultimately
compiles or renders one of OmniForge's own *components*
(`component.yaml` plus a template or source file OmniForge itself
resolves). A real Godot, Unreal, Bevy, or Unity project is not
decomposed into OmniForge components at all — it's a whole, engine-
owned project tree the engine understands end to end. Routing it
through the component resolver (which expects a notion of a "root
component" per target) would mean inventing a fake component just to
satisfy a model that doesn't fit — the project's own stated engineering
value is to avoid exactly that kind of dishonest architectural fit. See
[docs/game-development/overview.md](../game-development/overview.md#why-rai-game--doesnt-go-through-rai-build-target).

Instead, `rai game *` commands call a `GameEngineAdapter` directly,
driven by `omni.yaml`'s additive, optional `game.entry` field pointing
at a separate, core-validated `game.yaml` (schema
`omniforge.dev/game-project/v1`). A project using `rai game *` doesn't
need any `targets:` entry enabled at all — see
[31. Platform-specific project configuration](31-platform-specific-project-configuration.md)
for how `game:` sits alongside `targets:` in `omni.yaml`.

## The `GameEngineAdapter` contract

Every engine adapter (`crates/omni-game-api`) implements the same
trait:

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

This is a standalone trait — deliberately **not**
`omni_adapter_api::Adapter` — but built on the same foundations every
other adapter in this project uses:

- **Explicit, declared capabilities.** `GameEngineCapabilities` is a set
  of booleans an adapter declares; a caller checks it before calling an
  operation.
- **Three honestly distinct outcomes** via `OperationOutcome`:
  - `supported: false` — this adapter never claims to do this at all.
  - `supported: true, attempted: false` — claimed, but a real
    prerequisite (almost always the engine binary) was missing.
  - `supported: true, attempted: true` — a real subprocess ran;
    `succeeded` reflects its real result.
  No code path fabricates success to look more complete than it is.
- **The same safe subprocess mechanism** every other adapter uses
  (`omni_adapter_api::process::run_tool`): no shell, controlled cwd/env,
  enforced timeout.
- **Never trust a claimed success without re-reading the artifact.**
  `inspect_artifact` opens an exported APK as a real zip archive, or
  checks a Windows executable's real `MZ` DOS-header magic bytes.

## The CLI surface

```sh
rai game init|validate|engines|doctor|dev|build <android|windows>|export <android|windows>|test|info|assets|templates
```

Not every engine supports every operation — capabilities are declared
per adapter and checked by `rai game engines`, never assumed. See
[docs/cli-reference.md](../cli-reference.md#rai-game-initvalidateenginesdoctordevbuildexporttestinfoassetstemplates)
for the complete per-command reference and the full per-engine
capability matrix.

## The four engines, at a glance

| Engine | Adapter | Status |
|---|---|---|
| Bevy | `crates/omni-bevy-adapter` | **Implemented and verified end to end** — the only one with a real, launched artifact; see [34. The Bevy adapter](34-the-bevy-adapter.md) |
| Godot | `crates/omni-godot-adapter` | Implemented; engine-invocation Blocked (not installed in the reference environment); see [33. The Godot adapter](33-the-godot-adapter.md) |
| Unity | `crates/omni-unity-adapter` | Implemented (detection/module/license-aware only); every build-affecting operation Blocked; see [35. The Unity adapter](35-the-unity-adapter.md) |
| Unreal | `crates/omni-unreal-adapter` | Implemented (detection/`.uproject` validation only); every build-affecting operation Blocked; see [36. The Unreal adapter](36-the-unreal-adapter.md) |

See [docs/game-development/ENGINE-COMPARISON.md](../game-development/ENGINE-COMPARISON.md)
for the full general-capability comparison (rendering, open-world
tooling, vehicle physics, licensing) alongside this project's own
integration status, and
[ADR 0020](../decisions/0020-game-engine-selection.md) for the sourced
rationale behind choosing Godot for the first vertical slice.

## Common errors

- **Running `rai game *` without a `game.entry` configured** — every
  command except `engines` and `templates` fails with a clear message
  telling you to run `rai game init` first.
- **Assuming any engine integration here replaces the engine itself** —
  it doesn't. OmniForge orchestrates; it does not render a frame, step
  physics, or play audio.

## Related tutorials

- [33. The Godot adapter](33-the-godot-adapter.md)
- [34. The Bevy adapter](34-the-bevy-adapter.md)
- [35. The Unity adapter](35-the-unity-adapter.md)
- [36. The Unreal adapter](36-the-unreal-adapter.md)
- [docs/game-development/README.md](../game-development/README.md) — the full game-development documentation set.
