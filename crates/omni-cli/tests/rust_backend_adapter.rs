//! White-box tests for the `rust-backend` adapter -- mirrors
//! `go_backend_adapter.rs`'s structure. Drives the real, embedded
//! `adapters/rust-backend/adapter.js` directly, against a real Node
//! interpreter and a real `rustc`.
//!
//! `rustc` is already this entire project's own hard dependency (see
//! `rust-toolchain.toml`), so unlike `go_backend_adapter.rs` these tests
//! don't need a toolchain-presence guard around the real-compile paths --
//! `rustc` is assumed present the same way it is for the rest of this
//! workspace's own build.

use omni_adapter_api::process::{execute, resolve_executable};
use omni_adapter_api::protocol::{AdapterRequest, Operation, PROTOCOL_VERSION};
use omni_adapter_api::{Adapter, BuildContext};
use omni_cli::adapters::rust_backend;
use omni_core::paths::OutputDir;
use omni_core::resolver::ResolvedComponent;
use omni_core::spec::adapter::{AdapterCapabilities, AdapterManifest};
use omni_core::spec::component::{ComponentImplementation, ComponentKind};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Duration;
use tempfile::tempdir;

fn node_candidates() -> Vec<String> {
    vec!["node".to_string(), "nodejs".to_string()]
}

const VALID_SERVICE_RS: &str = "use std::env;\nuse std::fs;\nfn extract(json: &str, key: &str) -> Option<String> {\n    let needle = format!(\"\\\"{key}\\\"\");\n    let after = json.split(&needle).nth(1)?;\n    let after_colon = after.split_once(':')?.1.trim_start();\n    let rest = after_colon.strip_prefix('\"')?;\n    let end = rest.find('\"')?;\n    Some(rest[..end].to_string())\n}\nfn main() {\n    let mut greeting = \"default\".to_string();\n    if let Some(p) = env::args().nth(1) {\n        if let Ok(contents) = fs::read_to_string(&p) {\n            if let Some(g) = extract(&contents, \"greeting\") {\n                greeting = g;\n            }\n        }\n    }\n    println!(\"{greeting}\");\n}\n";

/// A real compile error (string assigned to an `i32`) -- not a syntax
/// typo, a genuine type error `rustc` must reject.
const TYPE_BROKEN_SERVICE_RS: &str =
    "fn main() {\n    let broken_type_error: i32 = \"this is a string, not an int\";\n    let _ = broken_type_error;\n}\n";

fn scaffold_greeter(root: &Path, source_rs: &str, greeting: &str, required: bool) {
    let comp_dir = root.join("lib/components/svc.greeter");
    fs::create_dir_all(&comp_dir).unwrap();
    fs::create_dir_all(root.join("backend")).unwrap();

    fs::write(
        comp_dir.join("component.yaml"),
        format!(
            "schema: omniforge.dev/component/v1\nname: svc.greeter\nversion: 1.0.0\nkind: service\ninterface:\n  inputs:\n    greeting:\n      type: string\n      required: {required}\n      default: \"{greeting}\"\nimplementations:\n  backend:\n    adapter: rust-backend\n    source: ./service.rs\n"
        ),
    )
    .unwrap();

    fs::write(comp_dir.join("service.rs"), source_rs).unwrap();

    fs::write(
        root.join("backend/service.json"),
        "{\"schema\": \"omniforge.dev/backend-app/v1\", \"service\": \"svc.greeter\", \"inputs\": {}}",
    )
    .unwrap();
}

fn adapter_manifest() -> AdapterManifest {
    AdapterManifest {
        schema: "omniforge.dev/adapter/v1".into(),
        id: "rust-backend".into(),
        version: "0.1.0".into(),
        protocol: "out-of-process/v1".into(),
        capabilities: AdapterCapabilities {
            languages: vec!["rust".into()],
            component_kinds: vec!["service".into()],
            targets: vec!["backend".into()],
            operations: vec!["validate".into(), "compile".into()],
            requires: vec!["node".into()],
        },
        dev: None,
    }
}

fn make_ctx(root: &Path) -> BuildContext {
    let output = OutputDir::resolve(root, "dist/backend").unwrap();
    let component = ResolvedComponent {
        name: "svc.greeter".into(),
        version: "1.0.0".into(),
        kind: ComponentKind::Service,
        implementation: ComponentImplementation {
            adapter: "rust-backend".into(),
            source: "./service.rs".into(),
        },
        manifest_dir: root.join("lib/components/svc.greeter"),
        adapter: adapter_manifest(),
    };
    BuildContext {
        project_root: root.to_path_buf(),
        target: "backend".into(),
        entry_path: Some(root.join("backend/service.json")),
        output,
        components: vec![component],
    }
}

#[test]
fn full_round_trip_compiles_and_executes_a_real_native_binary() {
    let dir = tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    scaffold_greeter(
        &root,
        VALID_SERVICE_RS,
        "hello from the white-box test",
        true,
    );
    fs::write(
        root.join("backend/service.json"),
        "{\"schema\": \"omniforge.dev/backend-app/v1\", \"service\": \"svc.greeter\", \"inputs\": {\"greeting\": \"white-box greeting\"}}",
    )
    .unwrap();

    let ctx = make_ctx(&root);
    let adapter = rust_backend::build();

    let validate_diags = adapter.validate(&ctx);
    assert!(!validate_diags.has_errors(), "{:?}", validate_diags.items());

    let result = adapter.compile(&ctx);
    assert!(
        !result.diagnostics.has_errors(),
        "{:?}",
        result.diagnostics.items()
    );
    assert!(result
        .artifacts
        .iter()
        .any(|a| a.relative_path == "output.txt"));
    assert!(result
        .artifacts
        .iter()
        .any(|a| a.relative_path.starts_with("app/service")));

    for artifact in &result.artifacts {
        assert!(
            artifact.absolute_path.is_file(),
            "artifact {} missing on disk",
            artifact.relative_path
        );
    }

    let output = fs::read_to_string(root.join("dist/backend/output.txt")).unwrap();
    assert_eq!(output.trim(), "white-box greeting");
}

/// The crux of this adapter: a real type error must fail the build with a
/// genuine `rustc` diagnostic, proving real compilation happens.
#[test]
fn a_genuine_type_error_fails_both_validate_and_compile() {
    let dir = tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    scaffold_greeter(&root, TYPE_BROKEN_SERVICE_RS, "unused", false);
    let ctx = make_ctx(&root);
    let adapter = rust_backend::build();

    let validate_diags = adapter.validate(&ctx);
    assert!(validate_diags.has_errors());
    assert!(validate_diags
        .items()
        .iter()
        .any(|d| d.code == "E-RUSTADAPTER-BUILD-FAILED"));

    let result = adapter.compile(&ctx);
    assert!(result.diagnostics.has_errors());
    assert!(result
        .diagnostics
        .items()
        .iter()
        .any(|d| d.code == "E-RUSTADAPTER-BUILD-FAILED"));
    assert!(result.artifacts.is_empty());
    assert!(!root.join("dist/backend/output.txt").exists());
}

#[test]
fn non_rust_source_is_rejected() {
    let dir = tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let comp_dir = root.join("lib/components/svc.greeter");
    fs::create_dir_all(&comp_dir).unwrap();
    fs::create_dir_all(root.join("backend")).unwrap();
    fs::write(
        comp_dir.join("component.yaml"),
        "schema: omniforge.dev/component/v1\nname: svc.greeter\nversion: 1.0.0\nkind: service\ninterface:\n  inputs: {}\nimplementations:\n  backend:\n    adapter: rust-backend\n    source: ./service.js\n",
    )
    .unwrap();
    fs::write(comp_dir.join("service.js"), "console.log('plain js');\n").unwrap();
    fs::write(
        root.join("backend/service.json"),
        "{\"schema\": \"omniforge.dev/backend-app/v1\", \"service\": \"svc.greeter\", \"inputs\": {}}",
    )
    .unwrap();

    let output = OutputDir::resolve(&root, "dist/backend").unwrap();
    let component = ResolvedComponent {
        name: "svc.greeter".into(),
        version: "1.0.0".into(),
        kind: ComponentKind::Service,
        implementation: ComponentImplementation {
            adapter: "rust-backend".into(),
            source: "./service.js".into(),
        },
        manifest_dir: root.join("lib/components/svc.greeter"),
        adapter: adapter_manifest(),
    };
    let ctx = BuildContext {
        project_root: root.clone(),
        target: "backend".into(),
        entry_path: Some(root.join("backend/service.json")),
        output,
        components: vec![component],
    };

    let adapter = rust_backend::build();
    let diags = adapter.validate(&ctx);
    assert!(diags.has_errors());
    assert!(diags
        .items()
        .iter()
        .any(|d| d.code == "E-RUSTADAPTER-NOT-RUST-SOURCE"));
}

#[test]
fn missing_toolchain_is_reported_without_panicking() {
    let dir = tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    scaffold_greeter(&root, VALID_SERVICE_RS, "unused", true);
    let ctx = make_ctx(&root);

    let adapter =
        rust_backend::build_with_candidates(vec!["definitely-not-a-real-node-xyz123".to_string()]);
    let diags = adapter.validate(&ctx);
    assert!(diags.has_errors());
    assert!(diags
        .items()
        .iter()
        .any(|d| d.code == "E-ADAPTER-TOOLCHAIN-MISSING"));
}

#[test]
fn missing_required_input_fails_cleanly_with_no_artifacts() {
    let dir = tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let comp_dir = root.join("lib/components/svc.greeter");
    fs::create_dir_all(&comp_dir).unwrap();
    fs::create_dir_all(root.join("backend")).unwrap();
    fs::write(
        comp_dir.join("component.yaml"),
        "schema: omniforge.dev/component/v1\nname: svc.greeter\nversion: 1.0.0\nkind: service\ninterface:\n  inputs:\n    greeting:\n      type: string\n      required: true\nimplementations:\n  backend:\n    adapter: rust-backend\n    source: ./service.rs\n",
    )
    .unwrap();
    fs::write(comp_dir.join("service.rs"), VALID_SERVICE_RS).unwrap();
    fs::write(
        root.join("backend/service.json"),
        "{\"schema\": \"omniforge.dev/backend-app/v1\", \"service\": \"svc.greeter\", \"inputs\": {}}",
    )
    .unwrap();
    let ctx = make_ctx(&root);

    let adapter = rust_backend::build();
    let result = adapter.compile(&ctx);
    assert!(result.diagnostics.has_errors());
    assert!(result
        .diagnostics
        .items()
        .iter()
        .any(|d| d.code == "E-RUSTADAPTER-MISSING-INPUT"));
    assert!(result.artifacts.is_empty());
}

fn build_raw_request(
    project_root: &Path,
    output_dir: &Path,
    entry_path: Option<&Path>,
    components: serde_json::Value,
    operation: Operation,
    timeout_ms: u64,
) -> AdapterRequest {
    let mut config = BTreeMap::new();
    config.insert("components".to_string(), components);
    AdapterRequest {
        protocol: PROTOCOL_VERSION.to_string(),
        request_id: "white-box-test".to_string(),
        operation,
        project_root: project_root.display().to_string(),
        target: "backend".to_string(),
        component: None,
        source_files: vec![],
        entry_path: entry_path.map(|p| p.display().to_string()),
        output_dir: output_dir.display().to_string(),
        config,
        timeout_ms,
    }
}

fn real_adapter_invocation(workdir: &Path) -> (String, std::path::PathBuf) {
    let launcher =
        resolve_executable(&node_candidates()).expect("a usable Node.js must exist for this test");
    let script_path = workdir.join(rust_backend::script_filename());
    fs::write(&script_path, rust_backend::script_source()).unwrap();
    (launcher, script_path)
}

#[test]
fn unsupported_operation_is_rejected_by_the_real_adapter() {
    let dir = tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let (launcher, script_path) = real_adapter_invocation(&root);

    let request = build_raw_request(
        &root,
        &root,
        None,
        serde_json::json!([]),
        Operation::Package,
        5000,
    );
    let response = execute(
        &launcher,
        &script_path,
        &root,
        &request,
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(
        response.status,
        omni_adapter_api::protocol::ResponseStatus::Error
    );
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.code == "E-RUSTADAPTER-UNSUPPORTED-OPERATION"));
}

#[test]
fn unsafe_component_source_path_is_rejected() {
    let project_dir = tempdir().unwrap();
    let project_root = fs::canonicalize(project_dir.path()).unwrap();
    let (launcher, script_path) = real_adapter_invocation(&project_root);
    let outside_dir = tempdir().unwrap();
    let outside_root = fs::canonicalize(outside_dir.path()).unwrap();
    let evil_script = outside_root.join("evil.rs");
    fs::write(&evil_script, "fn main() {}\n").unwrap();

    let components = serde_json::json!([{
        "name": "svc.evil",
        "version": "1.0.0",
        "kind": "service",
        "interface": {"inputs": {}, "outputs": {}, "events": {}},
        "source_path": evil_script.display().to_string(),
    }]);
    let request = build_raw_request(
        &project_root,
        &project_root,
        None,
        components,
        Operation::Validate,
        5000,
    );
    let response = execute(
        &launcher,
        &script_path,
        &project_root,
        &request,
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(
        response.status,
        omni_adapter_api::protocol::ResponseStatus::Error
    );
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.code == "E-RUSTADAPTER-UNSAFE-PATH"));
}

#[test]
fn adapter_manifest_is_conformant() {
    let adapter = rust_backend::build();
    let violations = omni_adapter_api::conformance::check_manifest_invariants(&adapter);
    assert!(violations.is_empty(), "{violations:?}");
}
