//! A genuinely real end-to-end test: loads the real
//! `examples/open-world-android/game` project and runs it through the
//! real Godot adapter -- structural validation (always), then asset
//! import, headless validation, and a real Android debug export
//! (gated behind `OMNIFORGE_RUN_GODOT_E2E=1`, mirroring the
//! `OMNIFORGE_RUN_ANDROID_E2E` precedent in
//! `crates/omni-android-adapter/tests/compile.rs` -- see ADR 0011/0020
//! for why this is gated rather than run unconditionally).
//!
//! Skips (not fails) when Godot isn't installed -- a real environment
//! limitation, not a test bug. On this project's own development
//! machine as of this writing, Godot is not installed, so this test
//! has never actually run the real export; it exists so the very next
//! person (or session) with Godot installed gets real, immediate
//! verification for free.

use omni_game_api::GameEngineAdapter;
use std::path::PathBuf;

/// `CARGO_MANIFEST_DIR` is this crate's own directory
/// (`crates/omni-godot-adapter`), not the workspace root where
/// `examples/` actually lives.
fn example_project_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("examples/open-world-android/game")
}

#[test]
fn validates_the_real_example_project_structurally_without_any_engine_binary() {
    let project_dir = example_project_dir();
    let manifest = omni_game_api::manifest::load(&project_dir.join("game.yaml"))
        .expect("the shipped example's game.yaml must load and schema-validate");

    let adapter = omni_godot_adapter::GodotAdapter::new();
    let diags = adapter.validate_project(&project_dir, &manifest);
    assert!(
        !diags.has_errors(),
        "the shipped example project should validate cleanly: {diags:?}"
    );
}

#[test]
fn builds_a_real_android_export_end_to_end() {
    if std::env::var("OMNIFORGE_RUN_GODOT_E2E").is_err() {
        eprintln!(
            "SKIPPING builds_a_real_android_export_end_to_end: set OMNIFORGE_RUN_GODOT_E2E=1 \
             to run the real Godot export (see docs/decisions/0020-game-engine-selection.md)."
        );
        return;
    }
    if omni_godot_adapter::toolchain::find_godot_exe().is_none() {
        eprintln!(
            "SKIPPING builds_a_real_android_export_end_to_end: no Godot executable found on \
             this machine. This is an environment limitation, not a test failure -- see \
             docs/decisions/0020-game-engine-selection.md."
        );
        return;
    }

    let project_dir = example_project_dir();
    let manifest = omni_game_api::manifest::load(&project_dir.join("game.yaml"))
        .expect("the shipped example's game.yaml must load and schema-validate");
    let adapter = omni_godot_adapter::GodotAdapter::new();

    let validation = adapter.validate_project(&project_dir, &manifest);
    assert!(!validation.has_errors(), "{validation:?}");

    let import = adapter.import_assets(&project_dir);
    assert!(import.succeeded, "{:?}", import.diagnostics);

    let headless = adapter.headless_validate(&project_dir);
    assert!(headless.succeeded, "{:?}", headless.diagnostics);

    let out_dir = tempfile::tempdir().unwrap();
    let result = adapter.export_android(&project_dir, &manifest, out_dir.path(), false);
    assert!(result.succeeded, "{:?}", result.diagnostics);
    let apk_path = result
        .artifact_path
        .expect("a succeeded export must report its artifact path");
    assert!(apk_path.is_file());

    let info = adapter.inspect_artifact(&apk_path);
    assert!(info.verified, "{info:?}");
}
