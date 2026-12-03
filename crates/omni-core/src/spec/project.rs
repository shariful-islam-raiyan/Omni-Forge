use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PROJECT_SCHEMA_VERSION: &str = "omniforge.dev/project/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectFile {
    pub schema: String,
    pub project: ProjectInfo,
    pub targets: BTreeMap<String, TargetConfig>,
    #[serde(default)]
    pub components: ComponentsConfig,
    #[serde(default)]
    pub build: BuildConfig,
    #[serde(default)]
    pub security: SecurityConfig,
    #[serde(default)]
    pub test: TestConfig,
    /// Optional: points `rai game *` commands at a game-project entry
    /// file (`omniforge.dev/game-project/v1`, see
    /// `specs/game-project.schema.json`). Deliberately separate from
    /// `targets:` -- a game engine project is not decomposed into
    /// OmniForge components; see `crates/omni-game-api`.
    #[serde(default)]
    pub game: Option<GameConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub entry: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub name: String,
    pub version: String,
    /// Attribution for the OmniForge framework itself (not this project's
    /// own authorship -- see `metadata` below for that). Populated by
    /// `rai create`'s default template; entirely optional and editable --
    /// nothing in the loader or any adapter reads or enforces this field,
    /// it exists only so a generated project's own `omni.yaml` carries a
    /// correct, visible credit to the framework it was built with.
    #[serde(default)]
    pub framework: Option<FrameworkInfo>,
    /// This specific project's own author/description/license -- distinct
    /// from `framework` above, and the field a developer actually edits
    /// to describe *their* application. Entirely optional; nothing in the
    /// loader or any adapter reads or enforces it.
    #[serde(default)]
    pub metadata: Option<ProjectMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkInfo {
    #[serde(default = "default_framework_name")]
    pub name: String,
    #[serde(default)]
    pub creator: Option<String>,
    #[serde(default)]
    pub repository: Option<String>,
}

fn default_framework_name() -> String {
    "OmniForge".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProjectMetadata {
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetConfig {
    pub enabled: bool,
    #[serde(default)]
    pub adapter: Option<String>,
    #[serde(default)]
    pub entry: Option<String>,
    /// Path (relative to the project root) to an API contract document
    /// (`specs/api-contract.schema.json`) this target's backend implements.
    /// When set, `rai build`/`rai check` validate the contract as part
    /// of building this target and its bytes become part of the build
    /// cache key — a real dependency edge from this target to the
    /// contract, not just documentation. Additive, optional; introduced in
    /// the "Unified Application Runtime" milestone (see
    /// `docs/project-format.md`).
    #[serde(default)]
    pub contract: Option<String>,
    /// Development-mode settings for `rai dev`. Additive, optional;
    /// introduced alongside `contract` above.
    #[serde(default)]
    pub dev: Option<TargetDevConfig>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TargetDevConfig {
    /// A fixed port to use for this target's dev server. When absent,
    /// `rai dev` auto-picks a free ephemeral port instead — the default,
    /// conflict-free behavior; set this only when a stable, predictable
    /// port is actually wanted.
    #[serde(default)]
    pub port: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentsConfig {
    #[serde(default = "default_components_dir")]
    pub directory: String,
}

impl Default for ComponentsConfig {
    fn default() -> Self {
        Self {
            directory: default_components_dir(),
        }
    }
}

fn default_components_dir() -> String {
    "lib/components".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfig {
    #[serde(default = "default_output_dir")]
    pub output: String,
    #[serde(default = "default_true")]
    pub cache: bool,
    #[serde(default)]
    pub parallel: bool,
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            output: default_output_dir(),
            cache: true,
            parallel: false,
        }
    }
}

fn default_output_dir() -> String {
    "dist".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    #[serde(default = "default_true")]
    pub strict_adapter_permissions: bool,
    #[serde(default = "default_true")]
    pub audit_dependencies: bool,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            strict_adapter_permissions: true,
            audit_dependencies: true,
        }
    }
}

/// Project-level `rai test` configuration: an explicit, real command per
/// target, executed exactly as written (no shell, no magic) by
/// `rai_cli::commands::test`. Entirely optional -- a target with no entry
/// here falls back to documented, convention-based detection (see
/// `docs/testing.md`) before being honestly reported as having no tests.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TestConfig {
    #[serde(default)]
    pub targets: BTreeMap<String, TargetTestConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetTestConfig {
    /// `[executable, arg1, arg2, ...]` -- run exactly as given via
    /// `Command::new(command[0]).args(&command[1..])`, never through a
    /// shell.
    pub command: Vec<String>,
    /// Working directory for the command, relative to the project root.
    /// Defaults to the project root itself.
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default = "default_test_timeout_secs")]
    pub timeout_secs: u64,
}

fn default_test_timeout_secs() -> u64 {
    300
}

/// The set of target names OmniForge's core vocabulary recognizes, even if
/// no adapter currently implements them. Enabling a recognized-but-
/// unimplemented target is a validation error, not a silent no-op.
pub const KNOWN_TARGETS: &[&str] = &[
    "web", "android", "ios", "windows", "linux", "macos", "backend",
];
