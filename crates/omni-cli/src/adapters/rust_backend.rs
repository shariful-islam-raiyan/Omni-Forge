//! Wires the `rust-backend` adapter (`adapters/rust-backend/`) into a
//! `ProcessAdapter` — mirrors `go_backend.rs`. See
//! docs/decisions/0017-rust-backend-adapter.md.

use omni_adapter_api::ProcessAdapter;
use omni_core::spec::adapter::AdapterManifest;
use std::time::Duration;

const ADAPTER_MANIFEST_SRC: &str = include_str!("../../../../adapters/rust-backend/adapter.yaml");
const ADAPTER_SCRIPT_SRC: &str = include_str!("../../../../adapters/rust-backend/adapter.js");
const SCRIPT_FILENAME: &str = "adapter.js";

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

pub fn manifest() -> AdapterManifest {
    let yaml: serde_yaml::Value = serde_yaml::from_str(ADAPTER_MANIFEST_SRC)
        .expect("embedded rust-backend adapter.yaml is valid YAML");
    let json: serde_json::Value =
        serde_json::to_value(&yaml).expect("yaml->json for rust-backend manifest");
    let errors = omni_core::schema::validate(
        omni_core::schema::SchemaKind::Adapter,
        &json,
        "adapters/rust-backend/adapter.yaml",
    );
    assert!(
        errors.is_empty(),
        "embedded rust-backend adapter manifest failed schema validation: {errors:?}"
    );
    serde_yaml::from_str(ADAPTER_MANIFEST_SRC)
        .expect("embedded rust-backend adapter.yaml parses into AdapterManifest")
}

pub fn build() -> ProcessAdapter {
    build_with_candidates(omni_adapter_api::known_aliases("node"))
}

/// Exposed so tests can force toolchain-resolution failure deterministically
/// without relying on the test machine actually lacking Node.
pub fn build_with_candidates(launcher_candidates: Vec<String>) -> ProcessAdapter {
    ProcessAdapter::new(
        manifest(),
        launcher_candidates,
        SCRIPT_FILENAME,
        ADAPTER_SCRIPT_SRC,
        DEFAULT_TIMEOUT,
    )
}

pub fn script_source() -> &'static str {
    ADAPTER_SCRIPT_SRC
}

pub fn script_filename() -> &'static str {
    SCRIPT_FILENAME
}
