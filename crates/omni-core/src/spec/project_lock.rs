//! `omniforge.lock`: machine-readable provenance for a generated project --
//! which OmniForge version created it, and which project-schema generation
//! it targets. Written once by `rai create`; read (never silently
//! rewritten) by `rai project info`/`doctor`/`upgrade`. See
//! `docs/versioning.md#framework-version-vs-project-version`.

use crate::version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};

pub const PROJECT_LOCK_SCHEMA_VERSION: &str = "omniforge.dev/project-lock/v1";
pub const PROJECT_LOCK_FILE_NAME: &str = "omniforge.lock";

/// The project schema generation `rai create` targets today -- the
/// numeric counterpart of `omni.yaml`'s own `omniforge.dev/project/v1`
/// string tag, kept here so compatibility can be checked with a plain
/// integer comparison instead of parsing that tag.
pub const CURRENT_PROJECT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectLock {
    pub schema: String,
    pub framework: String,
    pub cli: String,
    pub framework_version: String,
    pub framework_version_code: u64,
    pub project_schema_version: u32,
    pub created_at: String,
    pub project_id: String,
    pub project_name: String,
    #[serde(default)]
    pub project_author: String,
}

impl ProjectLock {
    /// Builds the lock record for a brand-new project, stamping the
    /// OmniForge version that is creating it right now.
    pub fn new(project_name: &str, project_author: &str) -> Self {
        let created_at = chrono::Utc::now().to_rfc3339();
        Self {
            schema: PROJECT_LOCK_SCHEMA_VERSION.to_string(),
            framework: version::FRAMEWORK_NAME.to_string(),
            cli: version::CLI_NAME.to_string(),
            framework_version: version::FRAMEWORK_VERSION.to_string(),
            framework_version_code: version::framework_version_code(),
            project_schema_version: CURRENT_PROJECT_SCHEMA_VERSION,
            project_id: generate_project_id(project_name, &created_at),
            created_at,
            project_name: project_name.to_string(),
            project_author: project_author.to_string(),
        }
    }

    /// Whether this CLI build understands a project whose lock file
    /// reports `project_schema_version`. A newer schema generation than
    /// this CLI knows about must fail safely rather than be silently
    /// misinterpreted (see `docs/versioning.md#schema-compatibility`).
    pub fn is_schema_supported(&self) -> bool {
        self.project_schema_version <= CURRENT_PROJECT_SCHEMA_VERSION
    }
}

/// Derives a stable-looking per-project identifier without pulling in a
/// UUID dependency: a SHA-256 of the project name, creation timestamp,
/// process id, current time, and an in-process call counter, truncated to
/// 16 hex characters. Good enough to tell projects apart locally; not a
/// security token.
fn generate_project_id(name: &str, created_at: &str) -> String {
    static CALL_COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = CALL_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let seed = format!("{name}|{created_at}|{}|{nanos}|{seq}", std::process::id());
    Sha256::digest(seed.as_bytes())
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_lock_is_self_consistent() {
        let lock = ProjectLock::new("demo-site", "Jane Dev");
        assert_eq!(lock.schema, PROJECT_LOCK_SCHEMA_VERSION);
        assert_eq!(lock.framework, "OmniForge");
        assert_eq!(lock.cli, "rai");
        assert_eq!(lock.project_schema_version, CURRENT_PROJECT_SCHEMA_VERSION);
        assert!(lock.is_schema_supported());
        assert_eq!(lock.project_id.len(), 16);
        assert_eq!(lock.project_author, "Jane Dev");
    }

    #[test]
    fn two_locks_for_the_same_name_get_different_ids() {
        let a = ProjectLock::new("demo-site", "");
        let b = ProjectLock::new("demo-site", "");
        assert_ne!(a.project_id, b.project_id);
    }

    #[test]
    fn future_schema_version_is_reported_unsupported() {
        let mut lock = ProjectLock::new("demo-site", "");
        lock.project_schema_version = CURRENT_PROJECT_SCHEMA_VERSION + 1;
        assert!(!lock.is_schema_supported());
    }

    #[test]
    fn round_trips_through_json() {
        let lock = ProjectLock::new("demo-site", "Jane Dev");
        let json = serde_json::to_string(&lock).unwrap();
        let back: ProjectLock = serde_json::from_str(&json).unwrap();
        assert_eq!(back.project_id, lock.project_id);
        assert_eq!(back.framework_version, lock.framework_version);
    }

    #[test]
    fn project_author_defaults_to_empty_string_when_absent_in_json() {
        let json = r#"{
            "schema": "omniforge.dev/project-lock/v1",
            "framework": "OmniForge",
            "cli": "rai",
            "framework_version": "0.2.0",
            "framework_version_code": 2000,
            "project_schema_version": 1,
            "created_at": "2026-01-01T00:00:00+00:00",
            "project_id": "abcdef0123456789",
            "project_name": "demo-site"
        }"#;
        let lock: ProjectLock = serde_json::from_str(json).unwrap();
        assert_eq!(lock.project_author, "");
    }
}
