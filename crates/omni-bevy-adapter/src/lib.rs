//! A real `bevy` game-engine adapter -- the one engine integration in
//! this ecosystem that is genuinely buildable, runnable, and testable
//! **today**, with zero new installs: Bevy is a pure-Rust ECS game
//! engine distributed as a crate (`bevy` on crates.io), not a separate
//! executable to detect/install/activate like Godot/Unreal/Unity.
//!
//! A "Bevy game project" (per `game.yaml`'s `engine.name: bevy`) is a
//! normal Rust binary crate with `bevy` declared as a dependency;
//! `main_scene` is repurposed to mean the crate's entry Rust file
//! (e.g. `src/main.rs`) since Bevy has no engine-native scene file
//! format the way Godot/Unity do. Every real operation below shells
//! out to a real, already-present `cargo` through the same
//! `omni_adapter_api::process::run_tool`/`controlled_env` discipline
//! every other adapter in this project uses -- `cargo check`/`build`/
//! `test`/`run`, nothing invented.
//!
//! **Honest scope**: Bevy has no first-party asset-import step
//! (`import_assets` is `unsupported`) and no bundled editor separate
//! from the game itself (`launch_editor` genuinely runs `cargo run` --
//! documented as the real equivalent, not a workaround). Android
//! export needs `cargo-apk`/`cargo-ndk` and the Android NDK, which is
//! not installed on this machine this session (declined, same as the
//! Godot NDK question) -- `export_android` reports BLOCKED, same
//! honesty bar as every other engine adapter here. `export_windows`
//! is the one **fully real, verified-today** build path: a real
//! `cargo build` producing a real, `MZ`-header-verified native `.exe`.

pub mod toolchain;

use omni_adapter_api::process::{controlled_env, run_tool};
use omni_core::diagnostics::{Diagnostic, Diagnostics};
use omni_game_api::{
    artifact, ArtifactInfo, EditorLaunch, EngineDetection, GameBuildOutput, GameEngineAdapter,
    GameEngineCapabilities, GameProjectManifest, OperationOutcome,
};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const CHECK_TIMEOUT: Duration = Duration::from_secs(120);
const TEST_TIMEOUT: Duration = Duration::from_secs(300);
/// A cold `cargo build` (first build, downloading/compiling every
/// Bevy dependency) can genuinely take several minutes -- the same
/// "cold invocation is slow, bound generously rather than risk a false
/// timeout" rationale `android-gradle`'s `GRADLE_TIMEOUT` documents.
const BUILD_TIMEOUT: Duration = Duration::from_secs(1800);

#[derive(Default)]
pub struct BevyAdapter;

impl BevyAdapter {
    pub fn new() -> Self {
        Self
    }

    fn missing_toolchain_diagnostic() -> Diagnostic {
        Diagnostic::error(
            "E-BEVY-TOOLCHAIN-MISSING",
            "no working 'cargo' found on PATH",
        )
        .with_suggestion(
            "install Rust via https://rustup.rs, then run 'rai game doctor' -- this is the \
             same Rust toolchain this whole project (rai itself) is built with",
        )
    }

    fn cargo_toml_declares_bevy(cargo_toml: &Path) -> bool {
        let Ok(contents) = std::fs::read_to_string(cargo_toml) else {
            return false;
        };
        contents.lines().any(|line| {
            let line = line.trim();
            line.starts_with("bevy") && (line.contains('=') || line.contains('.'))
        })
    }
}

impl GameEngineAdapter for BevyAdapter {
    fn engine_name(&self) -> &'static str {
        "bevy"
    }

    fn game_capabilities(&self) -> GameEngineCapabilities {
        GameEngineCapabilities {
            detect_engine: true,
            engine_version: true,
            validate_project: true,
            import_assets: false,
            headless_validate: true,
            launch_editor: true,
            build_android: false,
            build_windows: true,
            run_tests: true,
            inspect_artifact: true,
        }
    }

    fn detect(&self) -> EngineDetection {
        let Some(cargo) = toolchain::find_cargo() else {
            return EngineDetection::not_found(Self::missing_toolchain_diagnostic());
        };
        let version = toolchain::probe_version(&cargo);
        EngineDetection::found_at(PathBuf::from(cargo), version)
    }

    fn validate_project(&self, project_dir: &Path, project: &GameProjectManifest) -> Diagnostics {
        let mut diags = Diagnostics::new();

        let cargo_toml = project_dir.join("Cargo.toml");
        if !cargo_toml.is_file() {
            diags.push(
                Diagnostic::error(
                    "E-BEVY-CARGO-TOML-MISSING",
                    format!(
                        "expected a Rust 'Cargo.toml' at '{}' (a Bevy project is a normal Rust crate)",
                        cargo_toml.display()
                    ),
                )
                .with_file(cargo_toml.display().to_string()),
            );
            return diags;
        }

        if !Self::cargo_toml_declares_bevy(&cargo_toml) {
            diags.push(
                Diagnostic::error(
                    "E-BEVY-DEPENDENCY-MISSING",
                    format!(
                        "'{}' does not appear to declare a 'bevy' dependency",
                        cargo_toml.display()
                    ),
                )
                .with_file(cargo_toml.display().to_string())
                .with_suggestion("add 'bevy = \"...\"' under [dependencies]"),
            );
        }

        match omni_core::paths::safe_join(project_dir, &project.main_scene) {
            Ok(entry_path) => {
                if !entry_path.is_file() {
                    diags.push(
                        Diagnostic::error(
                            "E-BEVY-ENTRY-FILE-MISSING",
                            format!(
                                "main_scene (Bevy's entry Rust file) '{}' does not exist at '{}'",
                                project.main_scene,
                                entry_path.display()
                            ),
                        )
                        .with_file(entry_path.display().to_string()),
                    );
                }
            }
            Err(e) => {
                diags.push(Diagnostic::error(
                    "E-BEVY-UNSAFE-ENTRY-PATH",
                    format!("main_scene path is not safe: {e}"),
                ));
            }
        }

        diags
    }

    fn import_assets(&self, _project_dir: &Path) -> OperationOutcome {
        OperationOutcome::unsupported("import_assets", "bevy")
    }

    fn headless_validate(&self, project_dir: &Path) -> OperationOutcome {
        let Some(cargo) = toolchain::find_cargo() else {
            return OperationOutcome::blocked(Self::missing_toolchain_diagnostic());
        };
        run_cargo(&cargo, &["check".to_string()], project_dir, CHECK_TIMEOUT)
    }

    fn launch_editor(&self, project_dir: &Path) -> Result<EditorLaunch, Diagnostic> {
        let cargo = toolchain::find_cargo().ok_or_else(Self::missing_toolchain_diagnostic)?;
        // Bevy has no separate editor binary -- running the game
        // itself via `cargo run` genuinely is the real dev workflow
        // this engine offers, documented honestly rather than faked
        // as something closer to Godot/Unity's editor launch.
        let mut child = Command::new(&cargo)
            .arg("run")
            .current_dir(project_dir)
            .env_clear()
            .envs(controlled_env())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                Diagnostic::error(
                    "E-BEVY-RUN-SPAWN-FAILED",
                    format!("failed to start 'cargo run': {e}"),
                )
            })?;

        std::thread::sleep(Duration::from_millis(300));
        if let Ok(Some(status)) = child.try_wait() {
            return Err(Diagnostic::error(
                "E-BEVY-RUN-EXITED-IMMEDIATELY",
                format!("'cargo run' exited immediately with status {status}"),
            ));
        }
        Ok(EditorLaunch { pid: child.id() })
    }

    fn export_android(
        &self,
        _project_dir: &Path,
        _project: &GameProjectManifest,
        _output_dir: &Path,
        _release: bool,
    ) -> GameBuildOutput {
        let mut diagnostics = Diagnostics::new();
        diagnostics.push(
            Diagnostic::error(
                "E-BEVY-ANDROID-TOOLCHAIN-MISSING",
                "Bevy Android export needs cargo-apk/cargo-ndk and the Android NDK, none of \
                 which are installed on this machine (declined this session, same as the Godot \
                 NDK question)",
            )
            .with_suggestion(
                "install the Android NDK and 'cargo install cargo-apk', then re-run 'rai game doctor'",
            ),
        );
        GameBuildOutput {
            succeeded: false,
            artifact_path: None,
            diagnostics,
        }
    }

    fn export_windows(
        &self,
        project_dir: &Path,
        project: &GameProjectManifest,
        output_dir: &Path,
        release: bool,
    ) -> GameBuildOutput {
        let Some(cargo) = toolchain::find_cargo() else {
            return failed(Self::missing_toolchain_diagnostic());
        };
        let cargo_toml = project_dir.join("Cargo.toml");
        let Some(package_name) = toolchain::read_package_name(&cargo_toml) else {
            return failed(Diagnostic::error(
                "E-BEVY-PACKAGE-NAME-UNKNOWN",
                format!(
                    "could not read '[package] name' from '{}'",
                    cargo_toml.display()
                ),
            ));
        };

        let mut args = vec!["build".to_string()];
        if release {
            args.push("--release".to_string());
        }
        let out = match run_tool(&cargo, &args, project_dir, &controlled_env(), BUILD_TIMEOUT) {
            Ok(o) => o,
            Err(d) => return failed(d),
        };
        if !out.success {
            return failed(
                Diagnostic::error("E-BEVY-BUILD-FAILED", "'cargo build' exited non-zero")
                    .with_explanation(tail(&out.stderr, 2000)),
            );
        }

        let profile_dir = if release { "release" } else { "debug" };
        let built_exe = project_dir
            .join("target")
            .join(profile_dir)
            .join(format!("{package_name}.exe"));
        if !built_exe.is_file() {
            return failed(Diagnostic::error(
                "E-BEVY-ARTIFACT-MISSING",
                format!(
                    "'cargo build' reported success but '{}' does not exist",
                    built_exe.display()
                ),
            ));
        }

        if let Err(e) = std::fs::create_dir_all(output_dir) {
            return failed(Diagnostic::error(
                "E-GAME-OUTPUT-DIR",
                format!("could not create output directory: {e}"),
            ));
        }
        let suffix = if release { "release" } else { "debug" };
        let copied_path = output_dir.join(format!("{}-{suffix}.exe", project.metadata.name));
        if let Err(e) = std::fs::copy(&built_exe, &copied_path) {
            return failed(Diagnostic::error(
                "E-GAME-OUTPUT-DIR",
                format!("could not copy built executable into the output directory: {e}"),
            ));
        }

        let info = artifact::inspect(&copied_path);
        if !info.verified {
            return GameBuildOutput {
                succeeded: false,
                artifact_path: Some(copied_path),
                diagnostics: info.diagnostics,
            };
        }
        GameBuildOutput {
            succeeded: true,
            artifact_path: Some(copied_path),
            diagnostics: Diagnostics::new(),
        }
    }

    fn run_tests(&self, project_dir: &Path, project: &GameProjectManifest) -> OperationOutcome {
        let Some(cargo) = toolchain::find_cargo() else {
            return OperationOutcome::blocked(Self::missing_toolchain_diagnostic());
        };
        // Unlike Godot (no implicit test runner), Rust/Cargo has a
        // universal, well-known test convention -- `cargo test` --
        // used as the real default when no explicit `test.command` is
        // configured, the same "a documented convention beats an
        // honest 'nothing to run'" principle `rai test` itself already
        // applies to other Rust-based targets (see docs/testing.md).
        match &project.test {
            Some(cfg) => {
                let cwd = match &cfg.cwd {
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
                let timeout = Duration::from_secs(cfg.timeout_secs.unwrap_or(300));
                let Some((program, rest)) = cfg.command.split_first() else {
                    return OperationOutcome::blocked(Diagnostic::error(
                        "E-GAME-EMPTY-TEST-COMMAND",
                        "'test.command' is empty",
                    ));
                };
                run_outcome(program, rest, &cwd, timeout)
            }
            None => run_cargo(&cargo, &["test".to_string()], project_dir, TEST_TIMEOUT),
        }
    }

    fn inspect_artifact(&self, artifact_path: &Path) -> ArtifactInfo {
        artifact::inspect(artifact_path)
    }
}

fn run_cargo(cargo: &str, args: &[String], cwd: &Path, timeout: Duration) -> OperationOutcome {
    run_outcome(cargo, args, cwd, timeout)
}

fn run_outcome(program: &str, args: &[String], cwd: &Path, timeout: Duration) -> OperationOutcome {
    match run_tool(program, args, cwd, &controlled_env(), timeout) {
        Ok(out) => {
            let mut diagnostics = Diagnostics::new();
            if !out.success {
                diagnostics.push(
                    Diagnostic::error(
                        "E-BEVY-COMMAND-FAILED",
                        format!("'{program} {}' exited non-zero", args.join(" ")),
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
                name: "test-bevy-game".to_string(),
                description: None,
            },
            engine: EngineRef {
                name: "bevy".to_string(),
                version: "0.14".to_string(),
            },
            game_type: "3d".to_string(),
            target_platforms: vec!["windows".to_string()],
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
    fn validate_project_reports_a_missing_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let adapter = BevyAdapter::new();
        let project = minimal_project("src/main.rs");
        let diags = adapter.validate_project(dir.path(), &project);
        assert!(diags
            .items()
            .iter()
            .any(|d| d.code == "E-BEVY-CARGO-TOML-MISSING"));
    }

    #[test]
    fn validate_project_reports_a_cargo_toml_with_no_bevy_dependency() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nname = \"not-a-bevy-game\"\n\n[dependencies]\nserde = \"1\"\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("src_main_placeholder"), b"").unwrap();
        let adapter = BevyAdapter::new();
        let project = minimal_project("src_main_placeholder");
        let diags = adapter.validate_project(dir.path(), &project);
        assert!(diags
            .items()
            .iter()
            .any(|d| d.code == "E-BEVY-DEPENDENCY-MISSING"));
    }

    #[test]
    fn validate_project_passes_for_a_real_bevy_shaped_project() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nname = \"demo\"\n\n[dependencies]\nbevy = \"0.14\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
        let adapter = BevyAdapter::new();
        let project = minimal_project("src/main.rs");
        let diags = adapter.validate_project(dir.path(), &project);
        assert!(!diags.has_errors(), "{diags:?}");
    }

    #[test]
    fn export_android_is_always_blocked() {
        let dir = tempfile::tempdir().unwrap();
        let out_dir = tempfile::tempdir().unwrap();
        let adapter = BevyAdapter::new();
        let project = minimal_project("src/main.rs");
        let result = adapter.export_android(dir.path(), &project, out_dir.path(), false);
        assert!(!result.succeeded);
        assert!(result
            .diagnostics
            .items()
            .iter()
            .any(|d| d.code == "E-BEVY-ANDROID-TOOLCHAIN-MISSING"));
    }

    #[test]
    fn capabilities_are_honest_about_what_this_adapter_does_not_do() {
        let adapter = BevyAdapter::new();
        let caps = adapter.game_capabilities();
        assert!(caps.build_windows);
        assert!(!caps.build_android);
        assert!(!caps.import_assets);
    }
}
