//! The `game.yaml` entry-file manifest (`omniforge.dev/game-project/v1`,
//! `specs/game-project.schema.json`) and its loader.
//!
//! This is core-validated (same precedent as `android-app.schema.json`,
//! unlike the `backend` target's adapter-owned entry file -- see
//! `docs/component-specification.md`): any game-engine adapter calls
//! [`load`] to get a schema-checked, strongly-typed manifest or a precise
//! list of what's wrong, before ever touching a real engine binary.

use omni_core::diagnostics::{Diagnostic, Diagnostics};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub const GAME_PROJECT_SCHEMA_VERSION: &str = "omniforge.dev/game-project/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameProjectManifest {
    pub schema: String,
    pub metadata: GameMetadata,
    pub engine: EngineRef,
    pub game_type: String,
    pub target_platforms: Vec<String>,
    pub main_scene: String,
    #[serde(default)]
    pub assets: Option<AssetsConfig>,
    #[serde(default)]
    pub world: Option<WorldConfig>,
    #[serde(default)]
    pub rendering: Option<RenderingConfig>,
    #[serde(default)]
    pub input: Option<InputConfig>,
    #[serde(default)]
    pub physics: Option<PhysicsConfig>,
    #[serde(default)]
    pub android: Option<AndroidGameConfig>,
    #[serde(default)]
    pub windows: Option<WindowsGameConfig>,
    #[serde(default)]
    pub build_profiles: Option<BTreeMap<String, BuildProfile>>,
    #[serde(default)]
    pub performance_targets: Option<PerformanceTargets>,
    #[serde(default)]
    pub test: Option<GameTestConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameMetadata {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineRef {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetsConfig {
    #[serde(default)]
    pub directory: Option<String>,
    #[serde(default)]
    pub license_manifest: Option<String>,
    #[serde(default)]
    pub max_size_mb: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorldConfig {
    #[serde(default)]
    pub streaming: Option<String>,
    #[serde(default)]
    pub sector_size_m: Option<f64>,
    #[serde(default)]
    pub max_active_sectors: Option<u32>,
    #[serde(default)]
    pub npc_population_cap: Option<u32>,
    #[serde(default)]
    pub traffic_vehicle_cap: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RenderingConfig {
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub shadow_quality: Option<String>,
    #[serde(default)]
    pub draw_distance_m: Option<f64>,
    #[serde(default)]
    pub renderer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InputConfig {
    #[serde(default)]
    pub touch_controls: Option<bool>,
    #[serde(default)]
    pub virtual_joystick: Option<bool>,
    #[serde(default)]
    pub camera_look_drag: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PhysicsConfig {
    #[serde(default)]
    pub engine: Option<String>,
    #[serde(default)]
    pub vehicle_physics: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidGameConfig {
    pub package: String,
    pub app_label: String,
    #[serde(default)]
    pub version_code: Option<u32>,
    #[serde(default)]
    pub version_name: Option<String>,
    #[serde(default)]
    pub orientation: Option<String>,
    #[serde(default)]
    pub min_sdk: Option<u32>,
    #[serde(default)]
    pub target_sdk: Option<u32>,
    #[serde(default)]
    pub architectures: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WindowsGameConfig {
    #[serde(default)]
    pub architectures: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BuildProfile {
    #[serde(default)]
    pub signing: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PerformanceTargets {
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub target_fps: Option<u32>,
    #[serde(default)]
    pub device_class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameTestConfig {
    pub command: Vec<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
}

/// Loads and fully validates a `game.yaml`-style entry file: real YAML
/// parse, schema validation against `specs/game-project.schema.json`,
/// then strongly-typed deserialization. Returns every problem found
/// (schema errors first) rather than stopping at the first one, same as
/// every other entry-file loader in this project.
pub fn load(entry_path: &Path) -> Result<GameProjectManifest, Diagnostics> {
    let mut diags = Diagnostics::new();

    let raw = match std::fs::read_to_string(entry_path) {
        Ok(r) => r,
        Err(e) => {
            diags.push(
                Diagnostic::error(
                    "E-GAME-ENTRY-IO",
                    format!("could not read game project entry file: {e}"),
                )
                .with_file(entry_path.display().to_string()),
            );
            return Err(diags);
        }
    };

    let yaml_value: serde_yaml::Value = match serde_yaml::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            diags.push(
                Diagnostic::error("E-GAME-ENTRY-YAML", format!("invalid YAML: {e}"))
                    .with_file(entry_path.display().to_string()),
            );
            return Err(diags);
        }
    };

    let json_value: Value = serde_json::to_value(&yaml_value).unwrap_or(Value::Null);
    let schema_errors = omni_core::schema::validate(
        omni_core::schema::SchemaKind::GameProject,
        &json_value,
        &entry_path.display().to_string(),
    );
    if !schema_errors.is_empty() {
        for d in schema_errors {
            diags.push(d);
        }
        return Err(diags);
    }

    let project: GameProjectManifest = match serde_yaml::from_value(yaml_value) {
        Ok(p) => p,
        Err(e) => {
            diags.push(
                Diagnostic::error(
                    "E-GAME-ENTRY-PARSE",
                    format!("failed to parse game project manifest: {e}"),
                )
                .with_file(entry_path.display().to_string()),
            );
            return Err(diags);
        }
    };

    if project.schema != GAME_PROJECT_SCHEMA_VERSION {
        diags.push(
            Diagnostic::error(
                "E-GAME-ENTRY-SCHEMA-VERSION",
                format!(
                    "unsupported game project manifest schema '{}'",
                    project.schema
                ),
            )
            .with_file(entry_path.display().to_string()),
        );
        return Err(diags);
    }

    Ok(project)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_temp(contents: &str) -> tempfile::NamedTempFile {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        f.write_all(contents.as_bytes()).unwrap();
        f
    }

    const MINIMAL_VALID: &str = r#"
schema: omniforge.dev/game-project/v1
metadata:
  name: open-world-android
engine:
  name: godot
  version: "4.7"
game_type: open-world-3d
target_platforms: [android]
main_scene: world/city_district.tscn
"#;

    #[test]
    fn loads_a_minimal_valid_manifest() {
        let f = write_temp(MINIMAL_VALID);
        let project = load(f.path()).expect("should load");
        assert_eq!(project.engine.name, "godot");
        assert_eq!(project.target_platforms, vec!["android".to_string()]);
    }

    #[test]
    fn rejects_an_unknown_engine_name() {
        let contents = MINIMAL_VALID.replace("godot", "cryengine");
        let f = write_temp(&contents);
        let diags = load(f.path()).expect_err("should fail schema validation");
        assert!(diags
            .items()
            .iter()
            .any(|d| d.code == "E-SCHEMA-GAME-PROJECT"));
    }

    #[test]
    fn rejects_missing_required_fields() {
        let f = write_temp("schema: omniforge.dev/game-project/v1\n");
        let diags = load(f.path()).expect_err("should fail schema validation");
        assert!(diags
            .items()
            .iter()
            .any(|d| d.code == "E-SCHEMA-GAME-PROJECT"));
    }

    #[test]
    fn rejects_wrong_schema_version() {
        let contents = MINIMAL_VALID.replace(
            "schema: omniforge.dev/game-project/v1",
            "schema: omniforge.dev/game-project/v2",
        );
        let f = write_temp(&contents);
        let diags = load(f.path()).expect_err("should fail");
        assert!(diags
            .items()
            .iter()
            .any(|d| d.code == "E-SCHEMA-GAME-PROJECT"));
    }

    #[test]
    fn reports_io_error_for_a_missing_file() {
        let diags = load(Path::new("definitely/does/not/exist/game.yaml")).unwrap_err();
        assert!(diags.items().iter().any(|d| d.code == "E-GAME-ENTRY-IO"));
    }

    #[test]
    fn accepts_a_rich_manifest_with_every_optional_block() {
        let contents = r#"
schema: omniforge.dev/game-project/v1
metadata:
  name: open-world-android
  description: An original open-world vertical slice
engine:
  name: godot
  version: "4.7"
game_type: open-world-3d
target_platforms: [android, windows]
main_scene: world/city_district.tscn
assets:
  directory: assets
  license_manifest: assets/LICENSES.md
world:
  streaming: sector-based
  sector_size_m: 250
  max_active_sectors: 9
  npc_population_cap: 40
  traffic_vehicle_cap: 12
rendering:
  profile: balanced
  shadow_quality: medium
  draw_distance_m: 300
  renderer: mobile
input:
  touch_controls: true
  virtual_joystick: true
  camera_look_drag: true
physics:
  engine: godot-physics
  vehicle_physics: true
android:
  package: dev.omniforge.openworld
  app_label: OmniForge Open World
  version_code: 1
  version_name: "0.1.0"
  orientation: landscape
  min_sdk: 24
  target_sdk: 35
  architectures: [arm64-v8a]
windows:
  architectures: [x86_64]
build_profiles:
  debug:
    signing: debug_keystore
  release:
    signing: release_keystore
performance_targets:
  profile: balanced
  target_fps: 30
  device_class: mid-range
test:
  command: ["godot", "--headless", "--check-only"]
  timeout_secs: 120
"#;
        let f = write_temp(contents);
        let project = load(f.path()).expect("should load");
        assert_eq!(
            project.android.as_ref().unwrap().package,
            "dev.omniforge.openworld"
        );
        assert_eq!(project.world.as_ref().unwrap().max_active_sectors, Some(9));
    }
}
