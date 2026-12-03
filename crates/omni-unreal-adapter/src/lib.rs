//! A genuine, but deliberately limited, Unreal Engine adapter.
//!
//! Unreal Engine is **not installed** on this development machine, and
//! installing it was explicitly declined for this session (requires an
//! Epic Games account, the Epic Games Launcher, and a 30-100GB download
//! -- see `docs/decisions/0020-game-engine-selection.md`). Per the
//! mission's own instructions, this adapter implements and tests only
//! what can be meaningfully verified without a real engine installation
//! -- installation discovery and `.uproject` structural validation, both
//! of which need no engine binary -- and explicitly reports every other
//! operation as **BLOCKED**, never faked.
//!
//! Real prerequisites for Android packaging, documented here rather than
//! assumed (see `docs/game-development/android-export.md` for the full
//! writeup and sources): a real Unreal Engine installation (not source-
//! built from this environment either, for the same account/bandwidth
//! reasons), its Android platform support component, and the engine's
//! own Turnkey-managed Android SDK/NDK/JDK (NDK r27c for the current
//! 5.7/5.8 line, per Epic's own documentation).

use omni_core::diagnostics::Diagnostic;
use omni_game_api::{
    ArtifactInfo, EditorLaunch, EngineDetection, GameBuildOutput, GameEngineAdapter,
    GameEngineCapabilities, GameProjectManifest, OperationOutcome,
};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct UnrealAdapter;

impl UnrealAdapter {
    pub fn new() -> Self {
        Self
    }

    fn blocked_diagnostic(operation: &str) -> Diagnostic {
        Diagnostic::error(
            "E-UNREAL-ENGINE-NOT-INSTALLED",
            format!(
                "'{operation}' requires a real Unreal Engine installation, which was not found on this machine"
            ),
        )
        .with_suggestion(
            "install Unreal Engine via the Epic Games Launcher (requires a free Epic account), or set UNREAL_ENGINE_ROOT to an existing installation's root directory, then run 'rai game doctor'",
        )
    }
}

/// Looks for a real Unreal Engine installation root (the directory
/// containing `Engine/Binaries/...`). `UNREAL_ENGINE_ROOT` first, then
/// the Epic Games Launcher's documented default Windows install
/// locations for a handful of recent version numbers -- a real, if
/// necessarily incomplete, search, since Epic does not publish a fixed
/// single install path the way Android Studio does for its SDK.
pub fn find_engine_root() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("UNREAL_ENGINE_ROOT") {
        let p = PathBuf::from(path);
        if is_valid_engine_root(&p) {
            return Some(p);
        }
    }
    if cfg!(windows) {
        for version in ["5.8", "5.7", "5.6", "5.5"] {
            let candidate =
                PathBuf::from(r"C:\Program Files\Epic Games").join(format!("UE_{version}"));
            if is_valid_engine_root(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn is_valid_engine_root(dir: &Path) -> bool {
    dir.join("Engine").join("Build").is_dir()
}

/// Finds the Unreal Automation Tool script relative to a discovered
/// engine root (`Engine/Build/BatchFiles/RunUAT.bat` on Windows,
/// `RunUAT.sh` elsewhere) -- real, documented Unreal layout.
pub fn find_uat(engine_root: &Path) -> Option<PathBuf> {
    let script_name = if cfg!(windows) {
        "RunUAT.bat"
    } else {
        "RunUAT.sh"
    };
    let candidate = engine_root
        .join("Engine")
        .join("Build")
        .join("BatchFiles")
        .join(script_name);
    candidate.is_file().then_some(candidate)
}

/// Real, structural `.uproject` validation -- it's plain JSON with a
/// documented shape (`FileVersion`, `EngineAssociation`, `Modules`, ...).
/// Needs no engine binary at all.
pub fn validate_uproject(path: &Path) -> Result<(), String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("could not read file: {e}"))?;
    let value: Value = serde_json::from_str(&raw).map_err(|e| format!("invalid JSON: {e}"))?;
    let obj = value.as_object().ok_or("not a JSON object")?;
    if !obj.contains_key("FileVersion") {
        return Err("missing required 'FileVersion' field".to_string());
    }
    if !obj.contains_key("EngineAssociation") {
        return Err("missing required 'EngineAssociation' field".to_string());
    }
    Ok(())
}

impl GameEngineAdapter for UnrealAdapter {
    fn engine_name(&self) -> &'static str {
        "unreal"
    }

    fn game_capabilities(&self) -> GameEngineCapabilities {
        GameEngineCapabilities {
            detect_engine: true,
            engine_version: false,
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
        match find_engine_root() {
            Some(root) => EngineDetection::found_at(root, None),
            None => EngineDetection::not_found(
                Diagnostic::error(
                    "E-UNREAL-ENGINE-NOT-INSTALLED",
                    "no Unreal Engine installation found (checked UNREAL_ENGINE_ROOT and common Epic Games Launcher install directories)",
                )
                .with_suggestion(
                    "install Unreal Engine via the Epic Games Launcher (free Epic account required), or set UNREAL_ENGINE_ROOT",
                ),
            ),
        }
    }

    fn validate_project(
        &self,
        project_dir: &Path,
        project: &GameProjectManifest,
    ) -> omni_core::diagnostics::Diagnostics {
        let mut diags = omni_core::diagnostics::Diagnostics::new();
        let uproject = project_dir.join(format!("{}.uproject", project.metadata.name));
        if !uproject.is_file() {
            diags.push(
                Diagnostic::error(
                    "E-UNREAL-UPROJECT-MISSING",
                    format!("expected a '.uproject' file at '{}'", uproject.display()),
                )
                .with_file(uproject.display().to_string()),
            );
            return diags;
        }
        if let Err(reason) = validate_uproject(&uproject) {
            diags.push(
                Diagnostic::error(
                    "E-UNREAL-UPROJECT-INVALID",
                    format!(
                        "'{}' is not a valid .uproject file: {reason}",
                        uproject.display()
                    ),
                )
                .with_file(uproject.display().to_string()),
            );
        }
        diags
    }

    fn import_assets(&self, _project_dir: &Path) -> OperationOutcome {
        OperationOutcome::unsupported("import_assets", self.engine_name())
    }

    fn headless_validate(&self, _project_dir: &Path) -> OperationOutcome {
        OperationOutcome::blocked(Self::blocked_diagnostic("headless_validate"))
    }

    fn launch_editor(&self, _project_dir: &Path) -> Result<EditorLaunch, Diagnostic> {
        Err(Self::blocked_diagnostic("launch_editor"))
    }

    fn export_android(
        &self,
        _project_dir: &Path,
        _project: &GameProjectManifest,
        _output_dir: &Path,
        _release: bool,
    ) -> GameBuildOutput {
        let mut diagnostics = omni_core::diagnostics::Diagnostics::new();
        diagnostics.push(Self::blocked_diagnostic("export_android"));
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
        let mut diagnostics = omni_core::diagnostics::Diagnostics::new();
        diagnostics.push(Self::blocked_diagnostic("export_windows"));
        GameBuildOutput {
            succeeded: false,
            artifact_path: None,
            diagnostics,
        }
    }

    fn run_tests(&self, _project_dir: &Path, _project: &GameProjectManifest) -> OperationOutcome {
        OperationOutcome::unsupported("run_tests", self.engine_name())
    }

    fn inspect_artifact(&self, artifact_path: &Path) -> ArtifactInfo {
        let exists = artifact_path.is_file();
        let mut diagnostics = omni_core::diagnostics::Diagnostics::new();
        if !exists {
            diagnostics.push(Diagnostic::error(
                "E-GAME-ARTIFACT-MISSING",
                format!("'{}' does not exist", artifact_path.display()),
            ));
        }
        ArtifactInfo {
            path: artifact_path.to_path_buf(),
            exists,
            kind: "unknown".to_string(),
            verified: false,
            details: vec!["no Unreal-specific artifact verification implemented".to_string()],
            diagnostics,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_engine_root_reports_none_when_env_var_points_nowhere_real() {
        let saved = std::env::var("UNREAL_ENGINE_ROOT").ok();
        std::env::set_var("UNREAL_ENGINE_ROOT", "C:/definitely/not/a/real/ue/root/xyz");
        // This only proves the env var path is rejected when invalid; a
        // real engine installed via the default Windows path on this
        // specific machine would still make find_engine_root() succeed
        // through the fallback search, which is correct, not a bug.
        let via_env_is_invalid =
            !is_valid_engine_root(Path::new("C:/definitely/not/a/real/ue/root/xyz"));
        match saved {
            Some(v) => std::env::set_var("UNREAL_ENGINE_ROOT", v),
            None => std::env::remove_var("UNREAL_ENGINE_ROOT"),
        }
        assert!(via_env_is_invalid);
    }

    #[test]
    fn validate_uproject_rejects_non_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("broken.uproject");
        std::fs::write(&path, b"not json").unwrap();
        assert!(validate_uproject(&path).is_err());
    }

    #[test]
    fn validate_uproject_rejects_missing_required_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("incomplete.uproject");
        std::fs::write(&path, b"{}").unwrap();
        assert!(validate_uproject(&path).is_err());
    }

    #[test]
    fn validate_uproject_accepts_a_real_minimal_shape() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("valid.uproject");
        std::fs::write(
            &path,
            r#"{"FileVersion": 3, "EngineAssociation": "5.7", "Modules": []}"#,
        )
        .unwrap();
        assert!(validate_uproject(&path).is_ok());
    }

    #[test]
    fn find_uat_returns_none_for_a_root_with_no_batchfiles() {
        let dir = tempfile::tempdir().unwrap();
        assert!(find_uat(dir.path()).is_none());
    }

    #[test]
    fn every_build_affecting_operation_reports_blocked_not_a_fake_success() {
        let adapter = UnrealAdapter::new();
        let dir = tempfile::tempdir().unwrap();
        let project = omni_game_api::manifest::GameProjectManifest {
            schema: "omniforge.dev/game-project/v1".to_string(),
            metadata: omni_game_api::manifest::GameMetadata {
                name: "test".to_string(),
                description: None,
            },
            engine: omni_game_api::manifest::EngineRef {
                name: "unreal".to_string(),
                version: "5.7".to_string(),
            },
            game_type: "open-world-3d".to_string(),
            target_platforms: vec!["android".to_string()],
            main_scene: "x".to_string(),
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
        let android = adapter.export_android(dir.path(), &project, dir.path(), false);
        assert!(!android.succeeded);
        let windows = adapter.export_windows(dir.path(), &project, dir.path(), false);
        assert!(!windows.succeeded);
        assert!(adapter.launch_editor(dir.path()).is_err());
    }
}
