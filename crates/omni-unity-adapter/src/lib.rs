//! A real, detection-only Unity adapter -- genuinely useful (`rai game
//! doctor`/`rai game engines` report the truth about this machine's
//! Unity install), but deliberately never attempts a batchmode build.
//!
//! Two independent, real blockers exist on this development machine,
//! discovered this session (see `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`):
//!
//! 1. **No activated license.** Unity (even the free Personal tier)
//!    requires a one-time Unity ID login/activation before *any*
//!    build runs, including a batchmode build with every needed
//!    module present. This is an account action only a human can
//!    perform; this adapter cannot and does not attempt it.
//! 2. **No Android Build Support module installed** (only WebGL and
//!    Windows standalone are present under `PlaybackEngines`).
//!
//! Attempting a real `Unity.exe -batchmode` invocation without a
//! valid license is not just certain to fail -- unlike a missing
//! Gradle/Godot/cargo binary, which fails fast and cleanly, an
//! unlicensed Unity editor can hang waiting for interactive license
//! acquisition. This adapter therefore never spawns the real editor
//! at all; every build-affecting operation reports BLOCKED from pure
//! filesystem evidence (`toolchain::is_licensed`/`has_android_module`)
//! before any subprocess would even be considered.

pub mod toolchain;

use omni_core::diagnostics::{Diagnostic, Diagnostics};
use omni_game_api::{
    artifact, ArtifactInfo, EditorLaunch, EngineDetection, GameBuildOutput, GameEngineAdapter,
    GameEngineCapabilities, GameProjectManifest, OperationOutcome,
};
use std::path::Path;

#[derive(Default)]
pub struct UnityAdapter;

impl UnityAdapter {
    pub fn new() -> Self {
        Self
    }

    fn blocked(&self, operation: &str) -> Diagnostic {
        let reason = match toolchain::find_unity_install() {
            None => "no Unity installation was found on this machine".to_string(),
            Some(install) if !toolchain::is_licensed() => format!(
                "Unity {} is installed but has no activated license (no Unity_lic.ulf found) \
                 -- log into Unity Hub with a Unity ID and activate a license first",
                install.version
            ),
            Some(install) if !toolchain::has_android_module(&install) => format!(
                "Unity {} is installed and licensed, but has no Android Build Support module \
                 (installed modules: {}) -- install it via Unity Hub",
                install.version,
                install.installed_modules.join(", ")
            ),
            Some(_) => "unknown reason".to_string(),
        };
        Diagnostic::error(
            "E-UNITY-BUILD-BLOCKED",
            format!("'{operation}' cannot run: {reason}"),
        )
    }
}

impl GameEngineAdapter for UnityAdapter {
    fn engine_name(&self) -> &'static str {
        "unity"
    }

    fn game_capabilities(&self) -> GameEngineCapabilities {
        GameEngineCapabilities {
            detect_engine: true,
            engine_version: true,
            validate_project: true,
            import_assets: false,
            headless_validate: false,
            launch_editor: false,
            build_android: false,
            build_windows: false,
            run_tests: false,
            inspect_artifact: true,
        }
    }

    fn detect(&self) -> EngineDetection {
        match toolchain::find_unity_install() {
            Some(install) => {
                let mut detection =
                    EngineDetection::found_at(install.editor_exe, Some(install.version));
                if !toolchain::is_licensed() {
                    detection.diagnostics.push(Diagnostic::warning(
                        "W-UNITY-NOT-LICENSED",
                        "a Unity editor is installed but has never been activated with a Unity ID",
                    ));
                }
                detection
            }
            None => EngineDetection::not_found(
                Diagnostic::error(
                    "E-UNITY-NOT-INSTALLED",
                    "no Unity installation found (checked UNITY_EDITOR_PATH and Unity Hub's \
                     default editor install root)",
                )
                .with_suggestion("install Unity via Unity Hub: https://unity.com/download"),
            ),
        }
    }

    fn validate_project(&self, project_dir: &Path, _project: &GameProjectManifest) -> Diagnostics {
        let mut diags = Diagnostics::new();
        let assets_dir = project_dir.join("Assets");
        if !assets_dir.is_dir() {
            diags.push(
                Diagnostic::error(
                    "E-UNITY-ASSETS-DIR-MISSING",
                    format!(
                        "expected a real Unity project 'Assets' directory at '{}'",
                        assets_dir.display()
                    ),
                )
                .with_file(assets_dir.display().to_string()),
            );
        }
        let project_version = project_dir
            .join("ProjectSettings")
            .join("ProjectVersion.txt");
        if !project_version.is_file() {
            diags.push(
                Diagnostic::error(
                    "E-UNITY-PROJECT-VERSION-MISSING",
                    format!(
                        "expected '{}' (every real Unity project has one)",
                        project_version.display()
                    ),
                )
                .with_file(project_version.display().to_string()),
            );
        }
        diags
    }

    fn import_assets(&self, _project_dir: &Path) -> OperationOutcome {
        OperationOutcome::blocked(self.blocked("import_assets"))
    }

    fn headless_validate(&self, _project_dir: &Path) -> OperationOutcome {
        OperationOutcome::blocked(self.blocked("headless_validate"))
    }

    fn launch_editor(&self, _project_dir: &Path) -> Result<EditorLaunch, Diagnostic> {
        Err(self.blocked("launch_editor"))
    }

    fn export_android(
        &self,
        _project_dir: &Path,
        _project: &GameProjectManifest,
        _output_dir: &Path,
        _release: bool,
    ) -> GameBuildOutput {
        let mut diagnostics = Diagnostics::new();
        diagnostics.push(self.blocked("export_android"));
        GameBuildOutput {
            succeeded: false,
            artifact_path: None,
            diagnostics,
        }
    }

    fn export_windows(
        &self,
        _project_dir: &Path,
        _project: &GameProjectManifest,
        _output_dir: &Path,
        _release: bool,
    ) -> GameBuildOutput {
        let mut diagnostics = Diagnostics::new();
        diagnostics.push(self.blocked("export_windows"));
        GameBuildOutput {
            succeeded: false,
            artifact_path: None,
            diagnostics,
        }
    }

    fn run_tests(&self, _project_dir: &Path, _project: &GameProjectManifest) -> OperationOutcome {
        OperationOutcome::blocked(self.blocked("run_tests"))
    }

    fn inspect_artifact(&self, artifact_path: &Path) -> ArtifactInfo {
        artifact::inspect(artifact_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_reports_the_real_install_state_of_this_machine() {
        // This machine has Unity 6000.5.7f1 installed via Unity Hub
        // but no activated license -- detect() must still report
        // found: true (the editor genuinely exists), with a warning
        // about the missing license, not a hard failure.
        let adapter = UnityAdapter::new();
        let detection = adapter.detect();
        if let Some(install) = toolchain::find_unity_install() {
            assert!(detection.found);
            assert_eq!(detection.version, Some(install.version));
        } else {
            assert!(!detection.found);
        }
    }

    #[test]
    fn every_build_affecting_operation_reports_blocked_never_attempting_a_real_launch() {
        let adapter = UnityAdapter::new();
        let dir = tempfile::tempdir().unwrap();
        let project = omni_game_api::manifest::GameProjectManifest {
            schema: "omniforge.dev/game-project/v1".to_string(),
            metadata: omni_game_api::manifest::GameMetadata {
                name: "test".to_string(),
                description: None,
            },
            engine: omni_game_api::manifest::EngineRef {
                name: "unity".to_string(),
                version: "6000.5.7f1".to_string(),
            },
            game_type: "3d".to_string(),
            target_platforms: vec!["windows".to_string()],
            main_scene: "Assets/Scenes/Main.unity".to_string(),
            assets: None,
            world: None,
            rendering: None,
            input: None,
            physics: None,
            android: None,
            windows: None,
            build_profiles: None,
            performance_targets: None,
            test: None,
        };
        assert!(adapter.launch_editor(dir.path()).is_err());
        let windows = adapter.export_windows(dir.path(), &project, dir.path(), false);
        assert!(!windows.succeeded);
        let android = adapter.export_android(dir.path(), &project, dir.path(), false);
        assert!(!android.succeeded);
    }

    #[test]
    fn validate_project_reports_a_missing_assets_dir() {
        let adapter = UnityAdapter::new();
        let dir = tempfile::tempdir().unwrap();
        let project = omni_game_api::manifest::GameProjectManifest {
            schema: "omniforge.dev/game-project/v1".to_string(),
            metadata: omni_game_api::manifest::GameMetadata {
                name: "test".to_string(),
                description: None,
            },
            engine: omni_game_api::manifest::EngineRef {
                name: "unity".to_string(),
                version: "6000.5.7f1".to_string(),
            },
            game_type: "3d".to_string(),
            target_platforms: vec!["windows".to_string()],
            main_scene: "Assets/Scenes/Main.unity".to_string(),
            assets: None,
            world: None,
            rendering: None,
            input: None,
            physics: None,
            android: None,
            windows: None,
            build_profiles: None,
            performance_targets: None,
            test: None,
        };
        let diags = adapter.validate_project(dir.path(), &project);
        assert!(diags
            .items()
            .iter()
            .any(|d| d.code == "E-UNITY-ASSETS-DIR-MISSING"));
    }
}
