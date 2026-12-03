//! JSON Schema validation for the v1 specification documents.
//!
//! Schemas are embedded at compile time from `specs/*.schema.json` so the
//! CLI binary is self-contained and validation can't drift from a file that
//! didn't ship with the binary.

use crate::diagnostics::Diagnostic;
use jsonschema::JSONSchema;
use serde_json::Value;
use std::sync::OnceLock as StdOnceLock;

const PROJECT_SCHEMA_SRC: &str = include_str!("../../../specs/project.schema.json");
const COMPONENT_SCHEMA_SRC: &str = include_str!("../../../specs/component.schema.json");
const ADAPTER_SCHEMA_SRC: &str = include_str!("../../../specs/adapter.schema.json");
const WEBAPP_SCHEMA_SRC: &str = include_str!("../../../specs/webapp.schema.json");
const BUILD_REPORT_SCHEMA_SRC: &str = include_str!("../../../specs/build-report.schema.json");
const TEST_REPORT_SCHEMA_SRC: &str = include_str!("../../../specs/test-report.schema.json");
const API_CONTRACT_SCHEMA_SRC: &str = include_str!("../../../specs/api-contract.schema.json");
const ANDROID_APP_SCHEMA_SRC: &str = include_str!("../../../specs/android-app.schema.json");
const WINDOWS_APP_SCHEMA_SRC: &str = include_str!("../../../specs/windows-app.schema.json");
const GAME_PROJECT_SCHEMA_SRC: &str = include_str!("../../../specs/game-project.schema.json");
const PROJECT_LOCK_SCHEMA_SRC: &str = include_str!("../../../specs/project-lock.schema.json");

pub enum SchemaKind {
    Project,
    Component,
    Adapter,
    WebApp,
    BuildReport,
    TestReport,
    ApiContract,
    AndroidApp,
    WindowsApp,
    GameProject,
    ProjectLock,
}

fn compiled(src: &'static str) -> &'static JSONSchema {
    fn compile_one(
        cell: &'static StdOnceLock<JSONSchema>,
        src: &'static str,
    ) -> &'static JSONSchema {
        cell.get_or_init(|| {
            let value: Value = serde_json::from_str(src).expect("embedded schema is valid JSON");
            JSONSchema::compile(&value).expect("embedded schema is valid JSON Schema")
        })
    }

    static PROJECT: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static COMPONENT: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static ADAPTER: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static WEBAPP: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static BUILD_REPORT: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static TEST_REPORT: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static API_CONTRACT: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static ANDROID_APP: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static WINDOWS_APP: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static GAME_PROJECT: StdOnceLock<JSONSchema> = StdOnceLock::new();
    static PROJECT_LOCK: StdOnceLock<JSONSchema> = StdOnceLock::new();

    if std::ptr::eq(src, PROJECT_LOCK_SCHEMA_SRC) {
        compile_one(&PROJECT_LOCK, src)
    } else if std::ptr::eq(src, GAME_PROJECT_SCHEMA_SRC) {
        compile_one(&GAME_PROJECT, src)
    } else if std::ptr::eq(src, PROJECT_SCHEMA_SRC) {
        compile_one(&PROJECT, src)
    } else if std::ptr::eq(src, COMPONENT_SCHEMA_SRC) {
        compile_one(&COMPONENT, src)
    } else if std::ptr::eq(src, ADAPTER_SCHEMA_SRC) {
        compile_one(&ADAPTER, src)
    } else if std::ptr::eq(src, WEBAPP_SCHEMA_SRC) {
        compile_one(&WEBAPP, src)
    } else if std::ptr::eq(src, API_CONTRACT_SCHEMA_SRC) {
        compile_one(&API_CONTRACT, src)
    } else if std::ptr::eq(src, ANDROID_APP_SCHEMA_SRC) {
        compile_one(&ANDROID_APP, src)
    } else if std::ptr::eq(src, WINDOWS_APP_SCHEMA_SRC) {
        compile_one(&WINDOWS_APP, src)
    } else if std::ptr::eq(src, TEST_REPORT_SCHEMA_SRC) {
        compile_one(&TEST_REPORT, src)
    } else {
        compile_one(&BUILD_REPORT, src)
    }
}

impl SchemaKind {
    fn source(&self) -> &'static str {
        match self {
            SchemaKind::Project => PROJECT_SCHEMA_SRC,
            SchemaKind::Component => COMPONENT_SCHEMA_SRC,
            SchemaKind::Adapter => ADAPTER_SCHEMA_SRC,
            SchemaKind::WebApp => WEBAPP_SCHEMA_SRC,
            SchemaKind::BuildReport => BUILD_REPORT_SCHEMA_SRC,
            SchemaKind::TestReport => TEST_REPORT_SCHEMA_SRC,
            SchemaKind::ApiContract => API_CONTRACT_SCHEMA_SRC,
            SchemaKind::AndroidApp => ANDROID_APP_SCHEMA_SRC,
            SchemaKind::WindowsApp => WINDOWS_APP_SCHEMA_SRC,
            SchemaKind::GameProject => GAME_PROJECT_SCHEMA_SRC,
            SchemaKind::ProjectLock => PROJECT_LOCK_SCHEMA_SRC,
        }
    }

    fn error_code(&self) -> &'static str {
        match self {
            SchemaKind::Project => "E-SCHEMA-PROJECT",
            SchemaKind::Component => "E-SCHEMA-COMPONENT",
            SchemaKind::Adapter => "E-SCHEMA-ADAPTER",
            SchemaKind::WebApp => "E-SCHEMA-WEBAPP",
            SchemaKind::BuildReport => "E-SCHEMA-BUILD-REPORT",
            SchemaKind::TestReport => "E-SCHEMA-TEST-REPORT",
            SchemaKind::ApiContract => "E-SCHEMA-API-CONTRACT",
            SchemaKind::AndroidApp => "E-SCHEMA-ANDROID-APP",
            SchemaKind::WindowsApp => "E-SCHEMA-WINDOWS-APP",
            SchemaKind::GameProject => "E-SCHEMA-GAME-PROJECT",
            SchemaKind::ProjectLock => "E-SCHEMA-PROJECT-LOCK",
        }
    }
}

/// Validates `value` against the named schema, returning one [`Diagnostic`]
/// per violation (empty vec means valid).
pub fn validate(kind: SchemaKind, value: &Value, file: &str) -> Vec<Diagnostic> {
    let schema = compiled(kind.source());
    let code = kind.error_code();
    match schema.validate(value) {
        Ok(()) => Vec::new(),
        Err(errors) => errors
            .map(|e| {
                let pointer = e.instance_path.to_string();
                Diagnostic::error(code, format!("{e}"))
                    .with_file(file)
                    .with_explanation(format!("at JSON pointer '{pointer}'"))
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_unknown_schema_version() {
        let value = json!({
            "schema": "omniforge.dev/project/v2",
            "project": {"name": "x", "version": "0.1.0"},
            "targets": {"web": {"enabled": true}}
        });
        let diags = validate(SchemaKind::Project, &value, "omni.yaml");
        assert!(!diags.is_empty());
    }

    #[test]
    fn accepts_minimal_valid_project() {
        let value = json!({
            "schema": "omniforge.dev/project/v1",
            "project": {"name": "hello-web", "version": "0.1.0"},
            "targets": {"web": {"enabled": true, "adapter": "web-static", "entry": "web/app.yaml"}}
        });
        let diags = validate(SchemaKind::Project, &value, "omni.yaml");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn accepts_valid_out_of_process_adapter_manifest() {
        let value = json!({
            "schema": "omniforge.dev/adapter/v1",
            "id": "python-backend",
            "version": "0.1.0",
            "protocol": "out-of-process/v1",
            "capabilities": {
                "languages": ["python"],
                "component_kinds": ["service"],
                "targets": ["backend"],
                "operations": ["validate", "compile"],
                "requires": ["python3"]
            }
        });
        let diags = validate(SchemaKind::Adapter, &value, "adapter.yaml");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn rejects_adapter_manifest_missing_capabilities() {
        let value = json!({
            "schema": "omniforge.dev/adapter/v1",
            "id": "broken-adapter",
            "version": "0.1.0",
            "protocol": "out-of-process/v1"
        });
        let diags = validate(SchemaKind::Adapter, &value, "adapter.yaml");
        assert!(!diags.is_empty());
    }

    #[test]
    fn rejects_adapter_manifest_with_retired_protocol_tag() {
        // "jsonrpc/v1" was the original placeholder tag for out-of-process
        // adapters before any existed; it was renamed to "out-of-process/v1"
        // once a real one (python-backend) was built. Old manifests using
        // the retired tag must fail validation, not be silently accepted.
        let value = json!({
            "schema": "omniforge.dev/adapter/v1",
            "id": "old-style-adapter",
            "version": "0.1.0",
            "protocol": "jsonrpc/v1",
            "capabilities": {
                "languages": [],
                "component_kinds": ["service"],
                "targets": ["backend"],
                "operations": ["compile"]
            }
        });
        let diags = validate(SchemaKind::Adapter, &value, "adapter.yaml");
        assert!(!diags.is_empty());
    }

    #[test]
    fn accepts_adapter_manifest_with_a_dev_block() {
        let value = json!({
            "schema": "omniforge.dev/adapter/v1",
            "id": "python-backend",
            "version": "0.1.0",
            "protocol": "out-of-process/v1",
            "capabilities": {
                "languages": ["python"],
                "component_kinds": ["service"],
                "targets": ["backend"],
                "operations": ["validate", "compile"],
                "requires": ["python3"]
            },
            "dev": {
                "args": ["--serve", "{port}"],
                "ready_stdout_prefix": "LISTENING",
                "ready_timeout_ms": 10000,
                "stop_grace_ms": 3000
            }
        });
        let diags = validate(SchemaKind::Adapter, &value, "adapter.yaml");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn rejects_adapter_manifest_dev_block_missing_required_field() {
        let value = json!({
            "schema": "omniforge.dev/adapter/v1",
            "id": "python-backend",
            "version": "0.1.0",
            "protocol": "out-of-process/v1",
            "capabilities": {
                "languages": ["python"],
                "component_kinds": ["service"],
                "targets": ["backend"],
                "operations": ["validate", "compile"],
                "requires": ["python3"]
            },
            "dev": {
                "args": ["--serve", "{port}"]
            }
        });
        let diags = validate(SchemaKind::Adapter, &value, "adapter.yaml");
        assert!(!diags.is_empty());
    }

    #[test]
    fn rejects_adapter_manifest_with_unknown_operation() {
        let value = json!({
            "schema": "omniforge.dev/adapter/v1",
            "id": "weird-adapter",
            "version": "0.1.0",
            "protocol": "in-process/v1",
            "capabilities": {
                "languages": [],
                "component_kinds": ["ui"],
                "targets": ["web"],
                "operations": ["teleport"]
            }
        });
        let diags = validate(SchemaKind::Adapter, &value, "adapter.yaml");
        assert!(!diags.is_empty());
    }

    #[test]
    fn accepts_minimal_android_app_manifest() {
        let value = json!({
            "schema": "omniforge.dev/android-app/v1",
            "package": "dev.omniforge.hello",
            "app_label": "Hello OmniForge",
            "root": {"component": "ui.home"}
        });
        let diags = validate(SchemaKind::AndroidApp, &value, "android/app.yaml");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn rejects_android_app_manifest_with_invalid_package_name() {
        let value = json!({
            "schema": "omniforge.dev/android-app/v1",
            "package": "NotAValidPackage",
            "app_label": "Hello OmniForge",
            "root": {"component": "ui.home"}
        });
        let diags = validate(SchemaKind::AndroidApp, &value, "android/app.yaml");
        assert!(!diags.is_empty());
    }

    #[test]
    fn accepts_minimal_game_project_manifest() {
        let value = json!({
            "schema": "omniforge.dev/game-project/v1",
            "metadata": {"name": "open-world-android"},
            "engine": {"name": "godot", "version": "4.7"},
            "game_type": "open-world-3d",
            "target_platforms": ["android"],
            "main_scene": "world/city_district.tscn"
        });
        let diags = validate(SchemaKind::GameProject, &value, "game.yaml");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn rejects_game_project_manifest_with_unknown_engine() {
        let value = json!({
            "schema": "omniforge.dev/game-project/v1",
            "metadata": {"name": "open-world-android"},
            "engine": {"name": "cryengine", "version": "1.0"},
            "game_type": "open-world-3d",
            "target_platforms": ["android"],
            "main_scene": "world/city_district.tscn"
        });
        let diags = validate(SchemaKind::GameProject, &value, "game.yaml");
        assert!(!diags.is_empty());
    }

    #[test]
    fn accepts_project_with_a_game_block() {
        let value = json!({
            "schema": "omniforge.dev/project/v1",
            "project": {"name": "hello-game", "version": "0.1.0"},
            "targets": {"web": {"enabled": false}},
            "game": {"entry": "game/game.yaml"}
        });
        let diags = validate(SchemaKind::Project, &value, "omni.yaml");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn accepts_project_with_framework_and_metadata_blocks() {
        let value = json!({
            "schema": "omniforge.dev/project/v1",
            "project": {
                "name": "hello-web",
                "version": "0.1.0",
                "framework": {
                    "name": "OmniForge",
                    "creator": "Shariful Islam Raiyan",
                    "repository": "https://github.com/shariful-islam-raiyan/Omni-Forge"
                },
                "metadata": {
                    "description": "A new application built with OmniForge",
                    "author": "",
                    "email": "",
                    "license": "MIT"
                }
            },
            "targets": {"web": {"enabled": true, "adapter": "web-static", "entry": "web/app.yaml"}}
        });
        let diags = validate(SchemaKind::Project, &value, "omni.yaml");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn a_real_project_lock_instance_validates_against_its_own_schema() {
        let lock = crate::spec::project_lock::ProjectLock::new("demo-site", "Jane Dev");
        let value = serde_json::to_value(&lock).unwrap();
        let diags = validate(SchemaKind::ProjectLock, &value, "omniforge.lock");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn rejects_project_lock_with_unknown_schema_tag() {
        let value = json!({
            "schema": "omniforge.dev/project-lock/v2",
            "framework": "OmniForge",
            "cli": "rai",
            "framework_version": "0.2.0",
            "framework_version_code": 2000,
            "project_schema_version": 1,
            "created_at": "2026-01-01T00:00:00+00:00",
            "project_id": "abcdef0123456789",
            "project_name": "demo-site"
        });
        let diags = validate(SchemaKind::ProjectLock, &value, "omniforge.lock");
        assert!(!diags.is_empty());
    }

    #[test]
    fn a_real_test_report_instance_validates_against_its_own_schema() {
        use crate::spec::test_report::{TargetTestResult, TestReport, TestStatus};
        let report = TestReport::new(
            crate::spec::test_report::ProjectRef {
                name: "demo".to_string(),
                version: "0.1.0".to_string(),
            },
            vec![
                TargetTestResult {
                    target: "backend".to_string(),
                    status: TestStatus::Passed,
                    command: Some(vec!["cargo".to_string(), "test".to_string()]),
                    exit_code: Some(0),
                    duration_ms: 42,
                    source: "convention:cargo".to_string(),
                    stdout_tail: "ok".to_string(),
                    stderr_tail: String::new(),
                    message: None,
                },
                TargetTestResult {
                    target: "web".to_string(),
                    status: TestStatus::NoTestsFound,
                    command: None,
                    exit_code: None,
                    duration_ms: 0,
                    source: "none".to_string(),
                    stdout_tail: String::new(),
                    stderr_tail: String::new(),
                    message: Some("no test convention detected".to_string()),
                },
            ],
        );
        let value = serde_json::to_value(&report).unwrap();
        let diags = validate(SchemaKind::TestReport, &value, "dist/test-report.json");
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn a_test_report_with_a_failed_target_reports_overall_failed() {
        use crate::spec::test_report::{
            OverallTestStatus, TargetTestResult, TestReport, TestStatus,
        };
        let report = TestReport::new(
            crate::spec::test_report::ProjectRef {
                name: "demo".to_string(),
                version: "0.1.0".to_string(),
            },
            vec![TargetTestResult {
                target: "backend".to_string(),
                status: TestStatus::Failed,
                command: Some(vec!["pytest".to_string()]),
                exit_code: Some(1),
                duration_ms: 10,
                source: "explicit".to_string(),
                stdout_tail: String::new(),
                stderr_tail: "AssertionError".to_string(),
                message: None,
            }],
        );
        assert_eq!(report.status, OverallTestStatus::Failed);
    }
}
