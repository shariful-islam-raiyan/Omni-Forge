// Mirrors omni-adapter-api's lib.rs: `Diagnostic` (~184 bytes) is
// returned by value in `Err` for ergonomic `?` use at call sites across
// this crate and its concrete adapters; boxing it would add noise with
// no measurable benefit here.
#![allow(clippy::result_large_err)]

//! The game-engine adapter contract: `GameEngineAdapter` is a small,
//! standalone trait (deliberately *not* `omni_adapter_api::Adapter`) for
//! the operations a real 3D game engine needs -- engine detection,
//! version probing, headless project validation, asset import,
//! editor/dev launch, per-platform export, test execution, and
//! build-artifact inspection.
//!
//! **Why not the existing `Adapter` trait.** Every existing adapter
//! (`web-static`, `android-gradle`, `windows-desktop`, ...) ultimately
//! renders or compiles OmniForge's own *components* (`component.yaml` +
//! a template/source file OmniForge resolves and feeds to a toolchain).
//! A real Godot or Unreal project is not decomposed into OmniForge
//! components at all -- it is a whole, engine-owned project tree
//! (`project.godot` + scenes + scripts, or a `.uproject` + its own
//! Content/Source trees) that the engine itself understands end to end.
//! Forcing that through `omni-core`'s component resolver (which expects
//! at least a notion of "root component" per target) would mean
//! inventing a fake component just to satisfy a model that doesn't fit --
//! exactly the kind of dishonest fit this project avoids elsewhere. So
//! `rai game *` commands call a `GameEngineAdapter` directly, driven by
//! `omni.yaml`'s new optional `game.entry` field (see
//! `docs/project-format.md`) pointing at a `game.yaml`
//! (`specs/game-project.schema.json`) -- additive to the existing
//! project schema, not a competing, disconnected manifest, and not
//! routed through `targets:`/the per-component build orchestrator.
//!
//! Design goals, mirroring every other adapter mechanism in this
//! repository (see `docs/adapter-protocol.md`):
//!
//! - **Capabilities are explicit, not assumed.** [`GameEngineCapabilities`]
//!   is what an adapter *declares* it can attempt; a caller must check it
//!   before calling an operation, the same discipline the existing
//!   `Adapter::manifest().capabilities` already enforces for `test`/`dev`.
//! - **"Not supported" and "supported but blocked" are different, both
//!   honest, outcomes.** [`OperationOutcome`] distinguishes a capability
//!   this adapter never claims to have (`supported: false`) from one it
//!   claims but could not actually run this time -- missing toolchain,
//!   missing engine install -- (`supported: true, attempted: true,
//!   succeeded: false`), from a real success. Nothing in this crate
//!   fabricates a success to make an engine look more complete than it
//!   is.
//! - **Real subprocess execution reuses the existing, audited mechanism.**
//!   Concrete adapters (`omni-godot-adapter`) call
//!   `omni_adapter_api::process::run_tool`/`controlled_env_with` exactly
//!   like `android-gradle`/`windows-desktop` do -- no shell, controlled
//!   cwd/env, enforced timeout. This crate does not invent a second
//!   subprocess mechanism.

pub mod artifact;
pub mod manifest;

use omni_core::diagnostics::{Diagnostic, Diagnostics};
use std::path::{Path, PathBuf};

pub use manifest::{AndroidGameConfig, EngineRef, GameProjectManifest, WorldConfig};

/// What an engine adapter *claims* it can attempt, independent of whether
/// the real toolchain happens to be present on this machine right now.
/// Declared once per adapter (a constant fact about the adapter's own
/// implementation), not probed per call.
#[derive(Debug, Clone, Copy, Default)]
pub struct GameEngineCapabilities {
    pub detect_engine: bool,
    pub engine_version: bool,
    pub validate_project: bool,
    pub import_assets: bool,
    pub headless_validate: bool,
    pub launch_editor: bool,
    pub build_android: bool,
    pub build_windows: bool,
    pub run_tests: bool,
    pub inspect_artifact: bool,
}

/// Result of trying to locate a real engine executable on this machine.
#[derive(Debug, Clone)]
pub struct EngineDetection {
    pub found: bool,
    pub executable: Option<PathBuf>,
    pub version: Option<String>,
    pub diagnostics: Diagnostics,
}

impl EngineDetection {
    pub fn not_found(diagnostic: Diagnostic) -> Self {
        let mut diagnostics = Diagnostics::new();
        diagnostics.push(diagnostic);
        Self {
            found: false,
            executable: None,
            version: None,
            diagnostics,
        }
    }

    pub fn found_at(executable: PathBuf, version: Option<String>) -> Self {
        Self {
            found: true,
            executable: Some(executable),
            version,
            diagnostics: Diagnostics::new(),
        }
    }
}

/// The outcome of one `GameEngineAdapter` operation that isn't part of the
/// standard `Adapter::validate`/`compile` pair. Three distinct states a
/// caller (today: `rai game` commands) must be able to tell apart:
///
/// - `supported: false` -- this adapter never claims to do this at all.
/// - `supported: true, attempted: false` -- claimed, but a prerequisite
///   (usually the engine binary itself) was missing, so nothing was
///   actually run.
/// - `supported: true, attempted: true` -- a real subprocess/operation
///   ran; `succeeded` says whether it reported success.
#[derive(Debug, Clone)]
pub struct OperationOutcome {
    pub supported: bool,
    pub attempted: bool,
    pub succeeded: bool,
    pub diagnostics: Diagnostics,
}

impl OperationOutcome {
    pub fn unsupported(operation: &str, engine: &str) -> Self {
        let mut diagnostics = Diagnostics::new();
        diagnostics.push(Diagnostic::info(
            "I-GAME-OPERATION-UNSUPPORTED",
            format!("the '{engine}' adapter does not support '{operation}'"),
        ));
        Self {
            supported: false,
            attempted: false,
            succeeded: false,
            diagnostics,
        }
    }

    pub fn blocked(diagnostic: Diagnostic) -> Self {
        let mut diagnostics = Diagnostics::new();
        diagnostics.push(diagnostic);
        Self {
            supported: true,
            attempted: false,
            succeeded: false,
            diagnostics,
        }
    }

    pub fn ran(succeeded: bool, diagnostics: Diagnostics) -> Self {
        Self {
            supported: true,
            attempted: true,
            succeeded,
            diagnostics,
        }
    }
}

/// Result of inspecting an already-produced build artifact (an APK, a
/// Windows executable, ...). Mirrors the "never trust a claimed success
/// without re-reading the real artifact" philosophy `android-gradle`
/// already applies to its own APK (zip-opening it and checking for a real
/// `AndroidManifest.xml` entry) -- generalized here so any engine adapter
/// reports the same shape.
#[derive(Debug, Clone)]
pub struct ArtifactInfo {
    pub path: PathBuf,
    pub exists: bool,
    pub kind: String,
    pub verified: bool,
    pub details: Vec<String>,
    pub diagnostics: Diagnostics,
}

/// A real editor process that was genuinely started (spawn succeeded, and
/// it did not exit immediately with an error). Deliberately not reusing
/// `DevServePlan`/`ManagedProcess`'s readiness-line convention: that
/// mechanism's `ReadyCheck` assumes a server prints a recognizable "I'm
/// ready" line, which a GUI editor has no such convention for -- honestly
/// modeled as its own, simpler spawn-and-confirm-alive result instead of
/// forcing a fit that doesn't exist.
#[derive(Debug)]
pub struct EditorLaunch {
    pub pid: u32,
}

/// Outcome of a real per-platform export/build attempt -- the
/// game-engine equivalent of `omni_adapter_api::CompileOutput`, kept as
/// its own type (rather than reusing `CompileOutput` directly) since a
/// game export isn't produced through `BuildContext`/the component
/// resolver.
#[derive(Debug, Clone)]
pub struct GameBuildOutput {
    pub succeeded: bool,
    pub artifact_path: Option<PathBuf>,
    pub diagnostics: Diagnostics,
}

/// A game-engine adapter. Implemented by `omni-godot-adapter` (real) and
/// `omni-unreal-adapter` (detection/design only -- every build-affecting
/// method reports `OperationOutcome::blocked`/a non-succeeding
/// `GameBuildOutput` with a clear diagnostic in this environment, never a
/// faked success).
pub trait GameEngineAdapter {
    fn engine_name(&self) -> &'static str;

    fn game_capabilities(&self) -> GameEngineCapabilities;

    /// Looks for a real engine executable on this machine (env var, PATH,
    /// common install directories) and, if found, probes its version.
    fn detect(&self) -> EngineDetection;

    /// Validates `project`'s structural assumptions against the real
    /// on-disk project directory (e.g. `main_scene` exists, the engine's
    /// own project file exists) without requiring the engine binary.
    fn validate_project(&self, project_dir: &Path, project: &GameProjectManifest) -> Diagnostics;

    /// Runs the engine's own headless asset-import step, if it has one.
    fn import_assets(&self, project_dir: &Path) -> OperationOutcome;

    /// Runs the engine's own headless project-validation/check step
    /// (distinct from [`GameEngineAdapter::validate_project`] above, which
    /// is OmniForge's own structural check and needs no engine binary).
    fn headless_validate(&self, project_dir: &Path) -> OperationOutcome;

    /// Launches the real engine editor against `project_dir` (for `rai
    /// game dev`) as a genuine, detached GUI process, confirming it did
    /// not exit immediately with an error before returning.
    fn launch_editor(&self, project_dir: &Path) -> Result<EditorLaunch, Diagnostic>;

    /// Exports a real Android build (debug unless `release` is set) for
    /// `project` living at `project_dir`, writing into `output_dir`.
    fn export_android(
        &self,
        project_dir: &Path,
        project: &GameProjectManifest,
        output_dir: &Path,
        release: bool,
    ) -> GameBuildOutput;

    /// Exports a real Windows build, same shape as `export_android`.
    fn export_windows(
        &self,
        project_dir: &Path,
        project: &GameProjectManifest,
        output_dir: &Path,
        release: bool,
    ) -> GameBuildOutput;

    /// Runs the project's configured test command (`game.yaml`'s `test`
    /// block), if any.
    fn run_tests(&self, project_dir: &Path, project: &GameProjectManifest) -> OperationOutcome;

    /// Inspects an already-produced build artifact.
    fn inspect_artifact(&self, artifact_path: &Path) -> ArtifactInfo;
}
