//! Black-box tests for `rai game *` against the real compiled CLI.
//!
//! Godot/Unreal are not installed on this test machine (see
//! `docs/decisions/0020-game-engine-selection.md`), so this suite proves
//! what's genuinely verifiable without them: schema/structural
//! validation, honest "toolchain missing" failures (never a faked
//! success), and the full `init` -> `validate` round trip. A real
//! engine-build test is in `crates/omni-godot-adapter`, gated behind
//! `OMNIFORGE_RUN_GODOT_E2E=1`.

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::PathBuf;

fn bin() -> Command {
    Command::cargo_bin("rai").unwrap()
}

/// `CARGO_MANIFEST_DIR` is this crate's own directory (`crates/omni-cli`),
/// not the workspace root where `examples/` actually lives.
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn the_real_open_world_android_example_validates_cleanly() {
    // Ties the shipped vertical-slice example directly to this test
    // suite: if a future schema or adapter change breaks it, this
    // fails here instead of only being discovered by a human running
    // `rai game validate` by hand.
    bin()
        .current_dir(workspace_root().join("examples/open-world-android"))
        .args(["game", "validate"])
        .assert()
        .success()
        .stdout(predicate::str::contains("OK"));
}

fn scaffold_game_project(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    bin()
        .current_dir(dir)
        .args(["create", name])
        .assert()
        .success();
    let project_dir = dir.join(name);

    bin()
        .current_dir(&project_dir)
        .args(["game", "init"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Scaffolded a minimal Godot game project",
        ));

    let omni_yaml = project_dir.join("omni.yaml");
    let mut contents = fs::read_to_string(&omni_yaml).unwrap();
    contents.push_str("\ngame:\n  entry: game/game.yaml\n");
    fs::write(&omni_yaml, contents).unwrap();

    project_dir
}

#[test]
fn game_init_scaffolds_a_real_project_and_refuses_to_run_twice() {
    let dir = tempfile::tempdir().unwrap();
    let project_dir = scaffold_game_project(dir.path(), "demo-game-a");

    assert!(project_dir.join("game/game.yaml").is_file());
    assert!(project_dir.join("game/project.godot").is_file());
    assert!(project_dir.join("game/world/main.tscn").is_file());
    assert!(project_dir.join("game/export_presets.cfg").is_file());

    // Running init again on an already-configured project must fail
    // loudly, not silently overwrite or duplicate the game block.
    bin()
        .current_dir(&project_dir)
        .args(["game", "init"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("already has a 'game' block"));
}

#[test]
fn game_validate_passes_on_the_freshly_scaffolded_project() {
    let dir = tempfile::tempdir().unwrap();
    let project_dir = scaffold_game_project(dir.path(), "demo-game-b");

    bin()
        .current_dir(&project_dir)
        .args(["game", "validate"])
        .assert()
        .success()
        .stdout(predicate::str::contains("OK"));
}

#[test]
fn game_validate_reports_a_missing_main_scene_with_an_actionable_error() {
    let dir = tempfile::tempdir().unwrap();
    let project_dir = scaffold_game_project(dir.path(), "demo-game-c");
    fs::remove_file(project_dir.join("game/world/main.tscn")).unwrap();

    bin()
        .current_dir(&project_dir)
        .args(["game", "validate"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("E-GODOT-MAIN-SCENE-MISSING"));
}

#[test]
fn game_engines_always_succeeds_from_any_directory() {
    let dir = tempfile::tempdir().unwrap();
    bin()
        .current_dir(dir.path())
        .args(["game", "engines"])
        .assert()
        .success()
        .stdout(predicate::str::contains("godot:"))
        .stdout(predicate::str::contains("unreal:"));
}

#[test]
fn game_build_fails_honestly_when_the_engine_is_not_installed() {
    // This asserts the current, real state of this development machine
    // (no Godot installed anywhere `find_godot_exe` looks -- see ADR
    // 0020). If Godot is installed later, this test's premise no longer
    // holds and it should be updated, not treated as a flake.
    if omni_godot_adapter::toolchain::find_godot_exe().is_some() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let project_dir = scaffold_game_project(dir.path(), "demo-game-d");

    bin()
        .current_dir(&project_dir)
        .args(["game", "build", "android"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("E-GODOT-TOOLCHAIN-MISSING"));
}

#[test]
fn game_build_rejects_a_platform_not_in_target_platforms() {
    let dir = tempfile::tempdir().unwrap();
    let project_dir = scaffold_game_project(dir.path(), "demo-game-e");

    bin()
        .current_dir(&project_dir)
        .args(["game", "build", "windows"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "not in this game project's target_platforms",
        ));
}

#[test]
fn game_test_reports_no_test_configured_as_a_clean_success() {
    let dir = tempfile::tempdir().unwrap();
    let project_dir = scaffold_game_project(dir.path(), "demo-game-f");

    bin()
        .current_dir(&project_dir)
        .args(["game", "test"])
        .assert()
        .success()
        .stderr(predicate::str::contains("I-GAME-NO-TEST-CONFIGURED"));
}

#[test]
fn game_commands_fail_clearly_without_a_configured_game_block() {
    let dir = tempfile::tempdir().unwrap();
    bin()
        .current_dir(dir.path())
        .args(["create", "no-game-project"])
        .assert()
        .success();
    let project_dir = dir.path().join("no-game-project");

    bin()
        .current_dir(&project_dir)
        .args(["game", "validate"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("no 'game' block configured"));
}

#[test]
fn game_info_summarizes_the_real_open_world_android_example() {
    bin()
        .current_dir(workspace_root().join("examples/open-world-android"))
        .args(["game", "info"])
        .assert()
        .success()
        .stdout(predicate::str::contains("engine: godot"))
        .stdout(predicate::str::contains("dev.omniforge.openworld"));
}

#[test]
fn game_assets_reports_real_file_count_and_size_for_the_example() {
    bin()
        .current_dir(workspace_root().join("examples/open-world-android"))
        .args(["game", "assets", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"exists\": true"));
}

#[test]
fn game_engines_lists_all_four_compiled_in_engines() {
    bin()
        .args(["game", "engines"])
        .assert()
        .success()
        .stdout(predicate::str::contains("godot:"))
        .stdout(predicate::str::contains("unreal:"))
        .stdout(predicate::str::contains("bevy:"))
        .stdout(predicate::str::contains("unity:"));
}

#[test]
fn bevy_example_validates_and_reports_doctor_ok() {
    let dir = workspace_root().join("examples/bevy-2d-platformer");
    bin()
        .current_dir(&dir)
        .args(["game", "validate"])
        .assert()
        .success()
        .stdout(predicate::str::contains("OK"));
    bin()
        .current_dir(&dir)
        .args(["game", "doctor"])
        .assert()
        .success()
        .stdout(predicate::str::contains("installation: OK"));
}

#[test]
fn bevy_3d_thirdperson_example_validates() {
    bin()
        .current_dir(workspace_root().join("examples/bevy-3d-thirdperson"))
        .args(["game", "validate"])
        .assert()
        .success()
        .stdout(predicate::str::contains("OK"));
}

#[test]
fn game_templates_lists_all_three_shipped_starters() {
    bin()
        .args(["game", "templates"])
        .assert()
        .success()
        .stdout(predicate::str::contains("godot-open-world-android"))
        .stdout(predicate::str::contains("bevy-2d-platformer"))
        .stdout(predicate::str::contains("bevy-3d-thirdperson"));
}
