//! `rai game *` -- game-engine orchestration commands.
//!
//! Deliberately **not** routed through `orchestrator::build_target`/the
//! per-component resolver every other `rai build <target>` command uses:
//! a real Godot/Unreal project is not decomposed into OmniForge
//! components (see `crates/omni-game-api`'s module doc for the full
//! reasoning). These commands instead work directly against a
//! `GameEngineAdapter`, driven by `omni.yaml`'s optional `game.entry`
//! field.
//!
//! Every command here performs real work: real schema validation, real
//! engine detection, and (when the configured engine is actually
//! installed) a real subprocess invocation -- never a placeholder that
//! prints a success message without doing anything.

use crate::diag_print;
use omni_core::loader;
use omni_core::paths::safe_join;
use omni_game_api::manifest::GameProjectManifest;
use omni_game_api::GameEngineAdapter;
use std::path::{Path, PathBuf};

fn engine_adapter(name: &str) -> Option<Box<dyn GameEngineAdapter>> {
    match name {
        "godot" => Some(Box::new(omni_godot_adapter::GodotAdapter::new())),
        "unreal" => Some(Box::new(omni_unreal_adapter::UnrealAdapter::new())),
        "bevy" => Some(Box::new(omni_bevy_adapter::BevyAdapter::new())),
        "unity" => Some(Box::new(omni_unity_adapter::UnityAdapter::new())),
        _ => None,
    }
}

struct GameProject {
    root: PathBuf,
    game_dir: PathBuf,
    manifest: GameProjectManifest,
}

/// Finds the project root, loads `omni.yaml`, resolves its `game.entry`
/// field, and loads+schema-validates the game project manifest it points
/// at. Prints every diagnostic along the way. `Err(code)` means the
/// caller should return that exit code immediately.
fn find_game_project(cwd: &Path) -> Result<GameProject, i32> {
    let root = loader::find_project_root(cwd).map_err(|e| {
        eprintln!("error: {e}");
        1
    })?;

    let (loaded, diags) = match loader::load_project(&root) {
        Ok(ok) => ok,
        Err(omni_core::OmniError::Invalid(items)) => {
            diag_print::print_all(&items);
            return Err(1);
        }
        Err(e) => {
            eprintln!("error: {e}");
            return Err(1);
        }
    };
    diag_print::print_all(diags.items());

    let Some(game_cfg) = &loaded.file.game else {
        eprintln!(
            "error: no 'game' block configured in omni.yaml (expected 'game: {{ entry: <path> }}')"
        );
        eprintln!("  run 'rai game init' to scaffold one");
        return Err(1);
    };

    let entry_path = safe_join(&root, &game_cfg.entry).map_err(|e| {
        eprintln!("error: unsafe 'game.entry' path: {e}");
        1
    })?;

    let manifest = omni_game_api::manifest::load(&entry_path).map_err(|diags| {
        diag_print::print_all(diags.items());
        1
    })?;

    let game_dir = entry_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.clone());

    Ok(GameProject {
        root,
        game_dir,
        manifest,
    })
}

pub fn validate(cwd: &Path, json: bool) -> i32 {
    let gp = match find_game_project(cwd) {
        Ok(gp) => gp,
        Err(code) => return code,
    };
    let Some(adapter) = engine_adapter(&gp.manifest.engine.name) else {
        eprintln!("error: unknown engine '{}'", gp.manifest.engine.name);
        return 1;
    };
    let diags = adapter.validate_project(&gp.game_dir, &gp.manifest);
    diag_print::print_all(diags.items());
    let ok = !diags.has_errors();
    if json {
        let payload = serde_json::json!({
            "engine": gp.manifest.engine.name,
            "ok": ok,
            "diagnostics": diags.items(),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        );
    } else {
        println!(
            "game project ({}): {}",
            gp.manifest.engine.name,
            if ok { "OK" } else { "FAILED" }
        );
    }
    if ok {
        0
    } else {
        1
    }
}

fn all_engines() -> Vec<Box<dyn GameEngineAdapter>> {
    vec![
        Box::new(omni_godot_adapter::GodotAdapter::new()),
        Box::new(omni_unreal_adapter::UnrealAdapter::new()),
        Box::new(omni_bevy_adapter::BevyAdapter::new()),
        Box::new(omni_unity_adapter::UnityAdapter::new()),
    ]
}

pub fn engines(json: bool) -> i32 {
    let mut rows = Vec::new();
    for adapter in all_engines() {
        let caps = adapter.game_capabilities();
        let detection = adapter.detect();
        rows.push(serde_json::json!({
            "engine": adapter.engine_name(),
            "capabilities": {
                "detect_engine": caps.detect_engine,
                "engine_version": caps.engine_version,
                "validate_project": caps.validate_project,
                "import_assets": caps.import_assets,
                "headless_validate": caps.headless_validate,
                "launch_editor": caps.launch_editor,
                "build_android": caps.build_android,
                "build_windows": caps.build_windows,
                "run_tests": caps.run_tests,
                "inspect_artifact": caps.inspect_artifact,
            },
            "found": detection.found,
            "executable": detection.executable.as_ref().map(|p| p.display().to_string()),
            "version": detection.version,
        }));
        if !json {
            println!("{}:", adapter.engine_name());
            if detection.found {
                println!(
                    "  installation: FOUND ({})",
                    detection
                        .executable
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                );
                if let Some(v) = &detection.version {
                    println!("  version: {v}");
                }
            } else {
                println!("  installation: NOT FOUND");
                diag_print::print_all(detection.diagnostics.items());
            }
            println!(
                "  capabilities: detect={} version={} validate={} import_assets={} headless_validate={} editor={} android={} windows={} tests={} artifact_inspect={}",
                caps.detect_engine, caps.engine_version, caps.validate_project,
                caps.import_assets, caps.headless_validate, caps.launch_editor,
                caps.build_android, caps.build_windows, caps.run_tests, caps.inspect_artifact,
            );
            println!();
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({ "engines": rows }))
                .unwrap_or_default()
        );
    }
    0
}

pub fn doctor(cwd: &Path) -> i32 {
    let gp = match find_game_project(cwd) {
        Ok(gp) => gp,
        Err(_) => {
            println!("No 'game' block configured in this project yet.");
            println!("Showing every compiled-in game engine's detection status instead:\n");
            return engines(false);
        }
    };
    let Some(adapter) = engine_adapter(&gp.manifest.engine.name) else {
        eprintln!("error: unknown engine '{}'", gp.manifest.engine.name);
        return 1;
    };
    let detection = adapter.detect();
    println!("Configured engine: {}", gp.manifest.engine.name);
    if detection.found {
        println!(
            "  installation: OK ({})",
            detection
                .executable
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        );
        if let Some(v) = &detection.version {
            println!("  version: {v}");
        }
        0
    } else {
        println!("  installation: MISSING");
        diag_print::print_all(detection.diagnostics.items());
        1
    }
}

pub fn dev(cwd: &Path) -> i32 {
    let gp = match find_game_project(cwd) {
        Ok(gp) => gp,
        Err(code) => return code,
    };
    let Some(adapter) = engine_adapter(&gp.manifest.engine.name) else {
        eprintln!("error: unknown engine '{}'", gp.manifest.engine.name);
        return 1;
    };
    match adapter.launch_editor(&gp.game_dir) {
        Ok(launch) => {
            println!(
                "Launched the real {} editor (pid {}) for '{}'.",
                gp.manifest.engine.name,
                launch.pid,
                gp.game_dir.display()
            );
            0
        }
        Err(d) => {
            diag_print::print_diagnostic(&d);
            1
        }
    }
}

fn write_build_report(output_dir: &Path, report: &serde_json::Value) {
    if std::fs::create_dir_all(output_dir).is_ok() {
        let path = output_dir.join("build-report.json");
        let _ = std::fs::write(
            &path,
            serde_json::to_string_pretty(report).unwrap_or_default(),
        );
    }
}

pub fn build(cwd: &Path, platform: &str, release: bool) -> i32 {
    if platform != "android" && platform != "windows" {
        eprintln!(
            "error: unsupported game platform '{platform}' (expected 'android' or 'windows')"
        );
        return 1;
    }
    let gp = match find_game_project(cwd) {
        Ok(gp) => gp,
        Err(code) => return code,
    };
    if !gp.manifest.target_platforms.iter().any(|p| p == platform) {
        eprintln!(
            "error: '{platform}' is not in this game project's target_platforms ({:?})",
            gp.manifest.target_platforms
        );
        return 1;
    }
    let Some(adapter) = engine_adapter(&gp.manifest.engine.name) else {
        eprintln!("error: unknown engine '{}'", gp.manifest.engine.name);
        return 1;
    };

    let validation = adapter.validate_project(&gp.game_dir, &gp.manifest);
    diag_print::print_all(validation.items());
    if validation.has_errors() {
        eprintln!("\nproject validation failed; run 'rai game validate' for details");
        return 1;
    }

    let detection = adapter.detect();
    if !detection.found {
        diag_print::print_all(detection.diagnostics.items());
        return 1;
    }

    println!("Importing assets ({})...", gp.manifest.engine.name);
    let import = adapter.import_assets(&gp.game_dir);
    diag_print::print_all(import.diagnostics.items());

    println!("Running headless project validation...");
    let headless = adapter.headless_validate(&gp.game_dir);
    diag_print::print_all(headless.diagnostics.items());

    let output_dir = gp.root.join("dist").join("game").join(platform);
    println!(
        "Exporting {platform} ({})...",
        if release { "release" } else { "debug" }
    );
    let result = if platform == "android" {
        adapter.export_android(&gp.game_dir, &gp.manifest, &output_dir, release)
    } else {
        adapter.export_windows(&gp.game_dir, &gp.manifest, &output_dir, release)
    };
    diag_print::print_all(result.diagnostics.items());

    write_build_report(
        &output_dir,
        &serde_json::json!({
            "engine": gp.manifest.engine.name,
            "platform": platform,
            "release": release,
            "succeeded": result.succeeded,
            "artifact": result.artifact_path.as_ref().map(|p| p.display().to_string()),
        }),
    );

    if result.succeeded {
        println!(
            "Build succeeded: {}",
            result
                .artifact_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        );
        0
    } else {
        eprintln!("Build failed.");
        1
    }
}

pub fn test(cwd: &Path) -> i32 {
    let gp = match find_game_project(cwd) {
        Ok(gp) => gp,
        Err(code) => return code,
    };
    let Some(adapter) = engine_adapter(&gp.manifest.engine.name) else {
        eprintln!("error: unknown engine '{}'", gp.manifest.engine.name);
        return 1;
    };
    let outcome = adapter.run_tests(&gp.game_dir, &gp.manifest);
    diag_print::print_all(outcome.diagnostics.items());
    if !outcome.supported {
        println!(
            "'{}' does not support running tests.",
            gp.manifest.engine.name
        );
        return 0;
    }
    if !outcome.attempted {
        // Either nothing was configured (informational) or a real
        // prerequisite was missing (an error diagnostic was already
        // printed above) -- tell those two cases apart by severity.
        return if outcome.diagnostics.has_errors() {
            1
        } else {
            0
        };
    }
    if outcome.succeeded {
        println!("tests passed");
        0
    } else {
        println!("tests failed");
        1
    }
}

const MINIMAL_PROJECT_GODOT: &str = "config_version=5\n\n[application]\n\nconfig/name=\"OmniForge Game Project\"\nrun/main_scene=\"res://world/main.tscn\"\nconfig/features=PackedStringArray(\"4.7\")\n";

const MINIMAL_SCENE_TSCN: &str =
    "[gd_scene load_steps=1 format=3]\n\n[node name=\"Main\" type=\"Node3D\"]\n";

const MINIMAL_EXPORT_PRESETS: &str = "[preset.0]\n\nname=\"Android\"\nplatform=\"Android\"\nrunnable=true\nexport_filter=\"all_resources\"\n\n[preset.1]\n\nname=\"Windows Desktop\"\nplatform=\"Windows Desktop\"\nrunnable=true\nexport_filter=\"all_resources\"\n";

pub fn init(cwd: &Path) -> i32 {
    let root = match loader::find_project_root(cwd) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let (loaded, _diags) = match loader::load_project(&root) {
        Ok(ok) => ok,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    if let Some(existing) = &loaded.file.game {
        eprintln!(
            "error: this project already has a 'game' block (entry: '{}')",
            existing.entry
        );
        return 1;
    }

    let game_dir = root.join("game");
    let world_dir = game_dir.join("world");
    if let Err(e) = std::fs::create_dir_all(&world_dir) {
        eprintln!("error: could not create '{}': {e}", world_dir.display());
        return 1;
    }

    let game_yaml = format!(
        "schema: omniforge.dev/game-project/v1\nmetadata:\n  name: {name}\nengine:\n  name: godot\n  version: \"4.7\"\ngame_type: open-world-3d\ntarget_platforms: [android]\nmain_scene: world/main.tscn\nandroid:\n  package: dev.omniforge.{pkg}\n  app_label: \"{name}\"\n  min_sdk: 24\n  target_sdk: 35\n  architectures: [arm64-v8a]\n",
        name = loaded.file.project.name,
        pkg = loaded.file.project.name.replace('-', "_"),
    );

    let writes: [(PathBuf, &str); 4] = [
        (game_dir.join("game.yaml"), game_yaml.as_str()),
        (game_dir.join("project.godot"), MINIMAL_PROJECT_GODOT),
        (world_dir.join("main.tscn"), MINIMAL_SCENE_TSCN),
        (game_dir.join("export_presets.cfg"), MINIMAL_EXPORT_PRESETS),
    ];
    for (path, contents) in &writes {
        if path.exists() {
            continue;
        }
        if let Err(e) = std::fs::write(path, contents) {
            eprintln!("error: could not write '{}': {e}", path.display());
            return 1;
        }
    }

    println!(
        "Scaffolded a minimal Godot game project at '{}'.",
        game_dir.display()
    );
    println!("Add this to your omni.yaml to finish wiring it up:\n");
    println!("game:");
    println!("  entry: game/game.yaml");
    println!("\nThen run 'rai game validate'.");
    println!(
        "\nNote: the scaffolded project.godot/main.tscn/export_presets.cfg are real but minimal \
         (an empty scene, a placeholder Android/Windows export preset) -- open the project in \
         the real Godot editor to configure real export settings (keystore, package name, icons) \
         before a release build."
    );
    0
}

/// A real, concise summary of the loaded game project -- no engine
/// binary needed, just the already-validated `game.yaml`.
pub fn info(cwd: &Path, json: bool) -> i32 {
    let gp = match find_game_project(cwd) {
        Ok(gp) => gp,
        Err(code) => return code,
    };
    let m = &gp.manifest;

    if json {
        let payload = serde_json::json!({
            "name": m.metadata.name,
            "description": m.metadata.description,
            "engine": { "name": m.engine.name, "version": m.engine.version },
            "game_type": m.game_type,
            "target_platforms": m.target_platforms,
            "main_scene": m.main_scene,
            "project_dir": gp.game_dir.display().to_string(),
            "android": m.android.as_ref().map(|a| serde_json::json!({
                "package": a.package,
                "app_label": a.app_label,
            })),
            "rendering_profile": m.rendering.as_ref().and_then(|r| r.profile.clone()),
            "performance_target_fps": m.performance_targets.as_ref().and_then(|p| p.target_fps),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        );
        return 0;
    }

    println!("{} ({})", m.metadata.name, m.game_type);
    if let Some(desc) = &m.metadata.description {
        println!("  {desc}");
    }
    println!("  engine: {} {}", m.engine.name, m.engine.version);
    println!("  target platforms: {}", m.target_platforms.join(", "));
    println!("  main scene/entry: {}", m.main_scene);
    println!("  project directory: {}", gp.game_dir.display());
    if let Some(android) = &m.android {
        println!(
            "  android: package={} app_label=\"{}\"",
            android.package, android.app_label
        );
    }
    if let Some(rendering) = &m.rendering {
        if let Some(profile) = &rendering.profile {
            println!("  rendering profile: {profile}");
        }
    }
    if let Some(perf) = &m.performance_targets {
        if let Some(fps) = perf.target_fps {
            println!(
                "  performance target: {fps} fps ({})",
                perf.device_class.clone().unwrap_or_default()
            );
        }
    }
    0
}

/// Real filesystem inspection of the declared assets directory: file
/// count, total size, and a check against any configured
/// `assets.max_size_mb` budget. No engine binary needed.
pub fn assets(cwd: &Path, json: bool) -> i32 {
    let gp = match find_game_project(cwd) {
        Ok(gp) => gp,
        Err(code) => return code,
    };

    let relative_dir = gp
        .manifest
        .assets
        .as_ref()
        .and_then(|a| a.directory.clone())
        .unwrap_or_else(|| "assets".to_string());
    let max_size_mb = gp.manifest.assets.as_ref().and_then(|a| a.max_size_mb);

    let assets_dir = match safe_join(&gp.game_dir, &relative_dir) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: unsafe assets directory path: {e}");
            return 1;
        }
    };

    if !assets_dir.is_dir() {
        if json {
            println!(
                "{}",
                serde_json::json!({ "directory": relative_dir, "exists": false, "file_count": 0, "total_bytes": 0 })
            );
        } else {
            println!(
                "assets directory '{}' does not exist yet (declared as '{relative_dir}')",
                assets_dir.display()
            );
        }
        return 0;
    }

    let mut file_count: u64 = 0;
    let mut total_bytes: u64 = 0;
    for entry in walkdir::WalkDir::new(&assets_dir)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            file_count += 1;
            total_bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    let total_mb = total_bytes as f64 / (1024.0 * 1024.0);
    let over_budget = max_size_mb.is_some_and(|budget| total_mb > budget);

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "directory": relative_dir,
                "exists": true,
                "file_count": file_count,
                "total_bytes": total_bytes,
                "total_mb": total_mb,
                "max_size_mb": max_size_mb,
                "over_budget": over_budget,
            }))
            .unwrap_or_default()
        );
    } else {
        println!("assets ('{relative_dir}'): {file_count} file(s), {total_mb:.2} MB");
        if let Some(budget) = max_size_mb {
            if over_budget {
                println!("  OVER BUDGET: declared max_size_mb is {budget:.2} MB");
            } else {
                println!("  within declared budget ({budget:.2} MB)");
            }
        }
    }
    if over_budget {
        1
    } else {
        0
    }
}

struct TemplateInfo {
    id: &'static str,
    engine: &'static str,
    genre: &'static str,
    path: &'static str,
    verified: &'static str,
}

const TEMPLATES: &[TemplateInfo] = &[
    TemplateInfo {
        id: "godot-open-world-android",
        engine: "godot",
        genre: "open-world-3d (GTA-inspired)",
        path: "examples/open-world-android",
        verified: "Schema/CLI-validated; engine execution Blocked (Godot not installed)",
    },
    TemplateInfo {
        id: "bevy-2d-platformer",
        engine: "bevy",
        genre: "2d-platformer",
        path: "examples/bevy-2d-platformer",
        verified: "Real 'cargo build' + launch, covered by a repeatable gated E2E test (OMNIFORGE_RUN_BEVY_E2E=1, crates/omni-bevy-adapter/tests/compile.rs) -- not run on every default 'cargo test'",
    },
    TemplateInfo {
        id: "bevy-3d-thirdperson",
        engine: "bevy",
        genre: "3d-third-person",
        path: "examples/bevy-3d-thirdperson",
        verified: "Real 'cargo build' + launch verified once, manually, when this template was added (see its own README) -- not yet covered by an automated E2E test the way bevy-2d-platformer is",
    },
];

/// Lists the real starter templates shipped in this repository's own
/// `examples/` tree, with an honest, per-template verification status
/// -- never implying every template has actually been run.
pub fn templates(json: bool) -> i32 {
    if json {
        let rows: Vec<serde_json::Value> = TEMPLATES
            .iter()
            .map(|t| {
                serde_json::json!({
                    "id": t.id,
                    "engine": t.engine,
                    "genre": t.genre,
                    "path": t.path,
                    "verified": t.verified,
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({ "templates": rows }))
                .unwrap_or_default()
        );
        return 0;
    }
    println!("Available starter templates (see docs/game-development/README.md):\n");
    for t in TEMPLATES {
        println!("{} -- engine: {}, genre: {}", t.id, t.engine, t.genre);
        println!("  path: {}", t.path);
        println!("  status: {}", t.verified);
        println!();
    }
    println!(
        "Note: 'rai game templates' only lists templates; it does not yet copy one into a new \
         project directory (tracked as a known gap -- see docs/game-development/README.md)."
    );
    0
}
