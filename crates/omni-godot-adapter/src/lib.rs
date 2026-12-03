//! The real `godot` game-engine adapter (see
//! `docs/decisions/0020-game-engine-selection.md` for why Godot was
//! selected). Implements `omni_game_api::GameEngineAdapter` by shelling
//! out to a real, locally-discovered Godot editor executable via
//! `omni_adapter_api::process::run_tool` -- the same no-shell/
//! controlled-env/enforced-timeout discipline `android-gradle` already
//! uses for Gradle.
//!
//! **CLI flags used here, and their source** (not independently verified
//! against a real Godot binary in this session -- Godot is not
//! installed on this machine; see the ADR above):
//! - `godot --version` -- prints the engine version and exits. Documented
//!   Godot CLI behavior.
//! - `godot --headless --path <dir> --import` -- headless asset import.
//!   See <https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html>
//!   and the general Godot command line tutorial.
//! - `godot --headless --path <dir> --quit` -- loads the project and
//!   quits after one iteration; used here as a "does this project even
//!   boot headlessly" validation step.
//! - `godot --headless --path <dir> --export-debug/--export-release
//!   "<preset>" <output_path>` -- real, documented export invocation.
//!   The preset name must exist in the project's own `export_presets.cfg`
//!   -- this adapter expects presets literally named `"Android"` and
//!   `"Windows Desktop"` (Godot's own default preset names for those
//!   platforms), a pinned convention documented here, not independently
//!   configurable in this milestone -- mirroring how `android-gradle`
//!   pins its own AGP/Kotlin/compileSdk versions rather than negotiating
//!   them (ADR 0011).

use omni_game_api::artifact;
pub mod toolchain;

use omni_adapter_api::process::{controlled_env, run_tool};
use omni_core::diagnostics::{Diagnostic, Diagnostics};
use omni_game_api::{
    ArtifactInfo, EditorLaunch, EngineDetection, GameBuildOutput, GameEngineAdapter,
    GameEngineCapabilities, GameProjectManifest, OperationOutcome,
};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

pub const ANDROID_EXPORT_PRESET: &str = "Android";
pub const WINDOWS_EXPORT_PRESET: &str = "Windows Desktop";

const IMPORT_TIMEOUT: Duration = Duration::from_secs(300);
const HEADLESS_VALIDATE_TIMEOUT: Duration = Duration::from_secs(120);
/// Cold Godot exports (first import of all assets) can genuinely take
/// several minutes, mirroring `android-gradle`'s own `GRADLE_TIMEOUT`
/// rationale for the same reason.
const EXPORT_TIMEOUT: Duration = Duration::from_secs(900);

#[derive(Default)]
pub struct GodotAdapter;

impl GodotAdapter {
    pub fn new() -> Self {
        Self
    }

    fn missing_toolchain_diagnostic() -> Diagnostic {
        Diagnostic::error(
            "E-GODOT-TOOLCHAIN-MISSING",
            "no Godot executable found (checked the GODOT_BIN environment variable, PATH, and common per-OS install directories)",
        )
        .with_suggestion(
            "install Godot from https://godotengine.org/download and either put it on PATH or set GODOT_BIN to its full path, then run 'rai game doctor'",
        )
    }
}

impl GameEngineAdapter for GodotAdapter {
    fn engine_name(&self) -> &'static str {
        "godot"
    }

    fn game_capabilities(&self) -> GameEngineCapabilities {
        GameEngineCapabilities {
            detect_engine: true,
            engine_version: true,
            validate_project: true,
            import_assets: true,
            headless_validate: true,
            launch_editor: true,
            build_android: true,
            build_windows: true,
            run_tests: true,
            inspect_artifact: true,
        }
    }

    fn detect(&self) -> EngineDetection {
        let Some(exe) = toolchain::find_godot_exe() else {
            return EngineDetection::not_found(Self::missing_toolchain_diagnostic());
        };
        let version = toolchain::probe_version(&exe);
        EngineDetection::found_at(exe, version)
    }

    fn validate_project(&self, project_dir: &Path, project: &GameProjectManifest) -> Diagnostics {
        let mut diags = Diagnostics::new();

        let project_file = project_dir.join("project.godot");
        if !project_file.is_file() {
            diags.push(
                Diagnostic::error(
                    "E-GODOT-PROJECT-FILE-MISSING",
                    format!(
                        "expected a Godot project file at '{}' (every Godot project must have one)",
                        project_file.display()
                    ),
                )
                .with_file(project_file.display().to_string()),
            );
        }

        match omni_core::paths::safe_join(project_dir, &project.main_scene) {
            Ok(scene_path) => {
                if !scene_path.is_file() {
                    diags.push(
                        Diagnostic::error(
                            "E-GODOT-MAIN-SCENE-MISSING",
                            format!(
                                "main_scene '{}' does not exist at '{}'",
                                project.main_scene,
                                scene_path.display()
                            ),
                        )
                        .with_file(scene_path.display().to_string()),
                    );
                }
            }
            Err(e) => {
                diags.push(Diagnostic::error(
                    "E-GODOT-UNSAFE-MAIN-SCENE",
                    format!("main_scene path is not safe: {e}"),
                ));
            }
        }

        if project.target_platforms.iter().any(|p| p == "android") && project.android.is_none() {
            diags.push(Diagnostic::error(
                "E-GAME-ANDROID-CONFIG-MISSING",
                "target_platforms includes 'android' but no 'android' block is configured in the game project manifest",
            ));
        }

        let needs_export = project
            .target_platforms
            .iter()
            .any(|p| p == "android" || p == "windows");
        if needs_export {
            let presets_file = project_dir.join("export_presets.cfg");
            if !presets_file.is_file() {
                diags.push(
                    Diagnostic::error(
                        "E-GODOT-EXPORT-PRESETS-MISSING",
                        format!(
                            "no 'export_presets.cfg' found at '{}'; an export preset named '{ANDROID_EXPORT_PRESET}' and/or '{WINDOWS_EXPORT_PRESET}' must be configured in the Godot editor first",
                            presets_file.display()
                        ),
                    )
                    .with_file(presets_file.display().to_string())
                    .with_suggestion(
                        "open the project in the real Godot editor, configure Project > Export, and commit the generated export_presets.cfg",
                    ),
                );
            }
        }

        diags
    }

    fn import_assets(&self, project_dir: &Path) -> OperationOutcome {
        let Some(exe) = toolchain::find_godot_exe() else {
            return OperationOutcome::blocked(Self::missing_toolchain_diagnostic());
        };
        run_headless(&exe, project_dir, &["--import".to_string()], IMPORT_TIMEOUT)
    }

    fn headless_validate(&self, project_dir: &Path) -> OperationOutcome {
        let Some(exe) = toolchain::find_godot_exe() else {
            return OperationOutcome::blocked(Self::missing_toolchain_diagnostic());
        };
        run_headless(
            &exe,
            project_dir,
            &["--quit".to_string()],
            HEADLESS_VALIDATE_TIMEOUT,
        )
    }

    fn launch_editor(&self, project_dir: &Path) -> Result<EditorLaunch, Diagnostic> {
        let exe = toolchain::find_godot_exe().ok_or_else(Self::missing_toolchain_diagnostic)?;
        let mut child = Command::new(&exe)
            .arg("--editor")
            .arg("--path")
            .arg(project_dir)
            .current_dir(project_dir)
            .env_clear()
            .envs(controlled_env())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                Diagnostic::error(
                    "E-GODOT-EDITOR-SPAWN-FAILED",
                    format!(
                        "failed to start the Godot editor ('{}'): {e}",
                        exe.display()
                    ),
                )
            })?;

        // A quick, non-blocking check that it didn't immediately die
        // (e.g. a corrupt binary, or a project the editor refuses to
        // open) before reporting it as genuinely launched.
        std::thread::sleep(Duration::from_millis(300));
        if let Ok(Some(status)) = child.try_wait() {
            return Err(Diagnostic::error(
                "E-GODOT-EDITOR-EXITED-IMMEDIATELY",
                format!("the Godot editor process exited immediately with status {status}"),
            ));
        }
        Ok(EditorLaunch { pid: child.id() })
    }

    fn export_android(
        &self,
        project_dir: &Path,
        project: &GameProjectManifest,
        output_dir: &Path,
        release: bool,
    ) -> GameBuildOutput {
        if project.android.is_none() {
            return failed(Diagnostic::error(
                "E-GAME-ANDROID-CONFIG-MISSING",
                "cannot export Android: no 'android' block in the game project manifest",
            ));
        }
        let Some(exe) = toolchain::find_godot_exe() else {
            return failed(Self::missing_toolchain_diagnostic());
        };
        if let Err(e) = std::fs::create_dir_all(output_dir) {
            return failed(Diagnostic::error(
                "E-GAME-OUTPUT-DIR",
                format!("could not create output directory: {e}"),
            ));
        }
        let suffix = if release { "release" } else { "debug" };
        let apk_path = output_dir.join(format!("{}-{suffix}.apk", project.metadata.name));
        let flag = if release {
            "--export-release"
        } else {
            "--export-debug"
        };
        let args = vec![
            "--headless".to_string(),
            "--path".to_string(),
            project_dir.display().to_string(),
            flag.to_string(),
            ANDROID_EXPORT_PRESET.to_string(),
            apk_path.display().to_string(),
        ];
        let out = match run_tool(
            &exe.display().to_string(),
            &args,
            project_dir,
            &controlled_env(),
            EXPORT_TIMEOUT,
        ) {
            Ok(o) => o,
            Err(d) => return failed(d),
        };
        if !out.success {
            return failed(
                Diagnostic::error(
                    "E-GODOT-EXPORT-FAILED",
                    format!("Godot Android export failed (preset '{ANDROID_EXPORT_PRESET}')"),
                )
                .with_explanation(tail(&out.stderr, 2000)),
            );
        }
        let info = artifact::inspect(&apk_path);
        if !info.verified {
            return GameBuildOutput {
                succeeded: false,
                artifact_path: Some(apk_path),
                diagnostics: info.diagnostics,
            };
        }
        GameBuildOutput {
            succeeded: true,
            artifact_path: Some(apk_path),
            diagnostics: Diagnostics::new(),
        }
    }

    fn export_windows(
        &self,
        project_dir: &Path,
        project: &GameProjectManifest,
        output_dir: &Path,
        release: bool,
    ) -> GameBuildOutput {
        let Some(exe) = toolchain::find_godot_exe() else {
            return failed(Self::missing_toolchain_diagnostic());
        };
        if let Err(e) = std::fs::create_dir_all(output_dir) {
            return failed(Diagnostic::error(
                "E-GAME-OUTPUT-DIR",
                format!("could not create output directory: {e}"),
            ));
        }
        let suffix = if release { "release" } else { "debug" };
        let exe_path = output_dir.join(format!("{}-{suffix}.exe", project.metadata.name));
        let flag = if release {
            "--export-release"
        } else {
            "--export-debug"
        };
        let args = vec![
            "--headless".to_string(),
            "--path".to_string(),
            project_dir.display().to_string(),
            flag.to_string(),
            WINDOWS_EXPORT_PRESET.to_string(),
            exe_path.display().to_string(),
        ];
        let out = match run_tool(
            &exe.display().to_string(),
            &args,
            project_dir,
            &controlled_env(),
            EXPORT_TIMEOUT,
        ) {
            Ok(o) => o,
            Err(d) => return failed(d),
        };
        if !out.success {
            return failed(
                Diagnostic::error(
                    "E-GODOT-EXPORT-FAILED",
                    format!("Godot Windows export failed (preset '{WINDOWS_EXPORT_PRESET}')"),
                )
                .with_explanation(tail(&out.stderr, 2000)),
            );
        }
        let info = artifact::inspect(&exe_path);
        if !info.verified {
            return GameBuildOutput {
                succeeded: false,
                artifact_path: Some(exe_path),
                diagnostics: info.diagnostics,
            };
        }
        GameBuildOutput {
            succeeded: true,
            artifact_path: Some(exe_path),
            diagnostics: Diagnostics::new(),
        }
    }

    fn run_tests(&self, project_dir: &Path, project: &GameProjectManifest) -> OperationOutcome {
        let Some(test_cfg) = &project.test else {
            let mut diagnostics = Diagnostics::new();
            diagnostics.push(Diagnostic::info(
                "I-GAME-NO-TEST-CONFIGURED",
                "no 'test' block configured in the game project manifest",
            ));
            return OperationOutcome {
                supported: true,
                attempted: false,
                succeeded: false,
                diagnostics,
            };
        };
        let cwd = match &test_cfg.cwd {
            Some(c) => match omni_core::paths::safe_join(project_dir, c) {
                Ok(p) => p,
                Err(e) => {
                    return OperationOutcome::blocked(Diagnostic::error(
                        "E-GAME-UNSAFE-TEST-CWD",
                        format!("unsafe test cwd: {e}"),
                    ));
                }
            },
            None => project_dir.to_path_buf(),
        };
        let timeout = Duration::from_secs(test_cfg.timeout_secs.unwrap_or(300));
        let Some((program, rest)) = test_cfg.command.split_first() else {
            return OperationOutcome::blocked(Diagnostic::error(
                "E-GAME-EMPTY-TEST-COMMAND",
                "'test.command' is empty",
            ));
        };
        match run_tool(program, rest, &cwd, &controlled_env(), timeout) {
            Ok(out) => {
                let mut diagnostics = Diagnostics::new();
                if !out.success {
                    diagnostics.push(
                        Diagnostic::error(
                            "E-GAME-TEST-FAILED",
                            "game test command exited non-zero",
                        )
                        .with_explanation(tail(&out.stderr, 2000)),
                    );
                }
                OperationOutcome::ran(out.success, diagnostics)
            }
            Err(d) => OperationOutcome::blocked(d),
        }
    }

    fn inspect_artifact(&self, artifact_path: &Path) -> ArtifactInfo {
        artifact::inspect(artifact_path)
    }
}

fn run_headless(
    exe: &Path,
    project_dir: &Path,
    extra_args: &[String],
    timeout: Duration,
) -> OperationOutcome {
    let mut args = vec![
        "--headless".to_string(),
        "--path".to_string(),
        project_dir.display().to_string(),
    ];
    args.extend_from_slice(extra_args);
    match run_tool(
        &exe.display().to_string(),
        &args,
        project_dir,
        &controlled_env(),
        timeout,
    ) {
        Ok(out) => {
            let mut diagnostics = Diagnostics::new();
            if !out.success {
                diagnostics.push(
                    Diagnostic::error(
                        "E-GODOT-HEADLESS-OPERATION-FAILED",
                        "the headless Godot invocation exited non-zero",
                    )
                    .with_explanation(tail(&out.stderr, 2000)),
                );
            }
            OperationOutcome::ran(out.success, diagnostics)
        }
        Err(d) => OperationOutcome::blocked(d),
    }
}

fn failed(d: Diagnostic) -> GameBuildOutput {
    let mut diagnostics = Diagnostics::new();
    diagnostics.push(d);
    GameBuildOutput {
        succeeded: false,
        artifact_path: None,
        diagnostics,
    }
}

fn tail(s: &str, max: usize) -> String {
    let trimmed = s.trim();
    if trimmed.len() <= max {
        trimmed.to_string()
    } else {
        format!("...{}", &trimmed[trimmed.len() - max..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use omni_game_api::manifest::{EngineRef, GameMetadata};

    fn minimal_project(main_scene: &str) -> GameProjectManifest {
        GameProjectManifest {
            schema: "omniforge.dev/game-project/v1".to_string(),
            metadata: GameMetadata {
                name: "test-game".to_string(),
                description: None,
            },
            engine: EngineRef {
                name: "godot".to_string(),
                version: "4.7".to_string(),
            },
            game_type: "open-world-3d".to_string(),
            target_platforms: vec!["android".to_string()],
            main_scene: main_scene.to_string(),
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
        }
    }

    #[test]
    fn validate_project_reports_every_missing_piece_without_an_engine_binary() {
        let dir = tempfile::tempdir().unwrap();
        let adapter = GodotAdapter::new();
        let project = minimal_project("world/does_not_exist.tscn");
        let diags = adapter.validate_project(dir.path(), &project);
        let codes: Vec<&str> = diags.items().iter().map(|d| d.code.as_str()).collect();
        assert!(codes.contains(&"E-GODOT-PROJECT-FILE-MISSING"));
        assert!(codes.contains(&"E-GODOT-MAIN-SCENE-MISSING"));
        assert!(codes.contains(&"E-GAME-ANDROID-CONFIG-MISSING"));
        assert!(codes.contains(&"E-GODOT-EXPORT-PRESETS-MISSING"));
    }

    #[test]
    fn validate_project_passes_when_every_real_file_exists() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("project.godot"), b"").unwrap();
        std::fs::create_dir_all(dir.path().join("world")).unwrap();
        std::fs::write(dir.path().join("world/city.tscn"), b"").unwrap();
        std::fs::write(dir.path().join("export_presets.cfg"), b"").unwrap();
        let adapter = GodotAdapter::new();
        let mut project = minimal_project("world/city.tscn");
        project.android = Some(omni_game_api::manifest::AndroidGameConfig {
            package: "dev.omniforge.test".to_string(),
            app_label: "Test".to_string(),
            version_code: None,
            version_name: None,
            orientation: None,
            min_sdk: None,
            target_sdk: None,
            architectures: None,
        });
        let diags = adapter.validate_project(dir.path(), &project);
        assert!(!diags.has_errors(), "{diags:?}");
    }

    #[test]
    fn export_android_is_blocked_without_an_android_config() {
        let dir = tempfile::tempdir().unwrap();
        let out_dir = tempfile::tempdir().unwrap();
        let adapter = GodotAdapter::new();
        let project = minimal_project("world/city.tscn");
        let result = adapter.export_android(dir.path(), &project, out_dir.path(), false);
        assert!(!result.succeeded);
        assert!(result
            .diagnostics
            .items()
            .iter()
            .any(|d| d.code == "E-GAME-ANDROID-CONFIG-MISSING"));
    }

    #[test]
    fn capabilities_declares_every_implemented_operation() {
        let adapter = GodotAdapter::new();
        let caps = adapter.game_capabilities();
        assert!(caps.detect_engine);
        assert!(caps.build_android);
        assert!(caps.build_windows);
    }
}
