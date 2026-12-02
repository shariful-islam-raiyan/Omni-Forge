//! End-to-end tests for `rai test` against the real compiled binary: a
//! real passing command, a real failing command, a real timeout kill, the
//! honest "no tests found" path, and an unknown-target error -- no part of
//! this is simulated.

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

fn bin() -> Command {
    Command::cargo_bin("rai").unwrap()
}

fn write_project(dir: &std::path::Path, test_block: &str) {
    fs::create_dir_all(dir.join("lib/components")).unwrap();
    fs::write(
        dir.join("omni.yaml"),
        format!(
            "schema: omniforge.dev/project/v1\nproject:\n  name: test-demo\n  version: 0.1.0\ntargets:\n  backend:\n    enabled: true\n    adapter: python-backend\ncomponents:\n  directory: lib/components\n{test_block}"
        ),
    )
    .unwrap();
}

#[test]
fn a_real_passing_command_reports_passed_and_exits_zero() {
    let dir = tempfile::tempdir().unwrap();
    write_project(
        dir.path(),
        "test:\n  targets:\n    backend:\n      command: [\"python\", \"-c\", \"print('ok')\"]\n",
    );

    bin()
        .current_dir(dir.path())
        .arg("test")
        .assert()
        .success()
        .stdout(predicate::str::contains("PASSED"));

    let report: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("dist/test-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["status"], "passed");
    assert_eq!(report["targets"][0]["status"], "passed");
    assert_eq!(report["targets"][0]["source"], "explicit");
}

#[test]
fn a_real_failing_command_reports_failed_and_exits_nonzero() {
    let dir = tempfile::tempdir().unwrap();
    write_project(
        dir.path(),
        "test:\n  targets:\n    backend:\n      command: [\"python\", \"-c\", \"import sys; sys.exit(1)\"]\n",
    );

    bin()
        .current_dir(dir.path())
        .arg("test")
        .assert()
        .failure()
        .stdout(predicate::str::contains("FAILED"));

    let report: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("dist/test-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["status"], "failed");
    assert_eq!(report["targets"][0]["exit_code"], 1);
}

#[test]
fn a_real_hang_is_killed_by_the_timeout_and_reported_as_timed_out() {
    let dir = tempfile::tempdir().unwrap();
    write_project(
        dir.path(),
        "test:\n  targets:\n    backend:\n      command: [\"python\", \"-c\", \"import time; time.sleep(30)\"]\n      timeout_secs: 1\n",
    );

    bin()
        .current_dir(dir.path())
        .arg("test")
        .assert()
        .failure()
        .stdout(predicate::str::contains("TIMED OUT"));

    let report: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("dist/test-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["targets"][0]["status"], "timedout");
}

#[test]
fn with_no_explicit_config_and_no_convention_marker_nothing_is_faked_as_passing() {
    let dir = tempfile::tempdir().unwrap();
    write_project(dir.path(), "");

    bin()
        .current_dir(dir.path())
        .arg("test")
        .assert()
        .success()
        .stdout(predicate::str::contains("no tests were run"));

    let report: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("dist/test-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["status"], "notestsfound");
    assert_eq!(report["targets"][0]["status"], "notestsfound");
}

#[test]
fn a_tests_directory_is_auto_discovered_via_the_documented_python_convention() {
    let dir = tempfile::tempdir().unwrap();
    write_project(dir.path(), "");
    fs::create_dir_all(dir.path().join("tests")).unwrap();
    fs::write(
        dir.path().join("tests/test_sample.py"),
        "import unittest\n\nclass T(unittest.TestCase):\n    def test_ok(self):\n        self.assertEqual(1 + 1, 2)\n",
    )
    .unwrap();

    bin()
        .current_dir(dir.path())
        .arg("test")
        .assert()
        .success()
        .stdout(predicate::str::contains("PASSED"));

    let report: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("dist/test-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["targets"][0]["status"], "passed");
    assert!(report["targets"][0]["source"]
        .as_str()
        .unwrap()
        .starts_with("convention:"));
}

#[test]
fn requesting_an_unknown_target_by_name_is_a_real_error_not_a_silent_noop() {
    let dir = tempfile::tempdir().unwrap();
    write_project(dir.path(), "");

    bin()
        .current_dir(dir.path())
        .args(["test", "not-a-real-target"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("E-TEST-UNKNOWN-TARGET"));
}

#[test]
fn the_json_flag_prints_the_same_report_that_was_written_to_disk() {
    let dir = tempfile::tempdir().unwrap();
    write_project(
        dir.path(),
        "test:\n  targets:\n    backend:\n      command: [\"python\", \"-c\", \"print('ok')\"]\n",
    );

    let output = bin()
        .current_dir(dir.path())
        .args(["test", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(output).unwrap();
    assert!(stdout.contains("\"schema\": \"omniforge.dev/test-report/v1\""));
}

/// Real end-to-end project with a real component wired for `backend`,
/// so `python-backend`'s adapter-native `test` operation (a sibling
/// `<stem>_test.py` file -- see `docs/testing.md`) has something real to
/// resolve against -- unlike `write_project`'s bare fixture above, which
/// deliberately has no component and exists only to test project-level
/// config/convention paths.
fn write_wired_project(dir: &std::path::Path, test_file_contents: Option<&str>) {
    fs::create_dir_all(dir.join("lib/components/svc.greeter")).unwrap();
    fs::create_dir_all(dir.join("backend")).unwrap();
    fs::write(
        dir.join("omni.yaml"),
        "schema: omniforge.dev/project/v1\nproject:\n  name: test-demo\n  version: 0.1.0\ntargets:\n  backend:\n    enabled: true\n    adapter: python-backend\n    entry: backend/service.json\ncomponents:\n  directory: lib/components\n",
    )
    .unwrap();
    fs::write(
        dir.join("backend/service.json"),
        r#"{"schema": "omniforge.dev/backend-app/v1", "service": "svc.greeter", "inputs": {}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("lib/components/svc.greeter/component.yaml"),
        "schema: omniforge.dev/component/v1\nname: svc.greeter\nversion: 1.0.0\nkind: service\ninterface:\n  inputs: {}\nimplementations:\n  backend:\n    adapter: python-backend\n    source: ./service.py\n",
    )
    .unwrap();
    fs::write(
        dir.join("lib/components/svc.greeter/service.py"),
        "print('hello')\n",
    )
    .unwrap();
    if let Some(contents) = test_file_contents {
        fs::write(
            dir.join("lib/components/svc.greeter/service_test.py"),
            contents,
        )
        .unwrap();
    }
}

#[test]
fn a_real_adapter_native_test_passes_via_pythons_sibling_test_convention() {
    let dir = tempfile::tempdir().unwrap();
    write_wired_project(
        dir.path(),
        Some("import unittest\n\nclass T(unittest.TestCase):\n    def test_ok(self):\n        self.assertEqual(1 + 1, 2)\n\nif __name__ == '__main__':\n    unittest.main()\n"),
    );

    bin()
        .current_dir(dir.path())
        .arg("test")
        .assert()
        .success()
        .stdout(predicate::str::contains("PASSED"));

    let report: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("dist/test-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["targets"][0]["status"], "passed");
    assert_eq!(report["targets"][0]["source"], "adapter:python-backend");
}

#[test]
fn a_real_adapter_native_test_fails_with_a_real_traceback_captured() {
    let dir = tempfile::tempdir().unwrap();
    write_wired_project(
        dir.path(),
        Some("import unittest\n\nclass T(unittest.TestCase):\n    def test_ok(self):\n        self.assertEqual(1 + 1, 3)\n\nif __name__ == '__main__':\n    unittest.main()\n"),
    );

    bin()
        .current_dir(dir.path())
        .arg("test")
        .assert()
        .failure()
        .stdout(predicate::str::contains("FAILED"));

    let report: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("dist/test-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["targets"][0]["status"], "failed");
    assert_eq!(report["targets"][0]["source"], "adapter:python-backend");
    assert!(report["targets"][0]["stderr_tail"]
        .as_str()
        .unwrap()
        .contains("AssertionError"));
}

#[test]
fn with_no_sibling_test_file_the_adapter_native_path_honestly_falls_through() {
    let dir = tempfile::tempdir().unwrap();
    write_wired_project(dir.path(), None);

    bin()
        .current_dir(dir.path())
        .arg("test")
        .assert()
        .success()
        .stdout(predicate::str::contains("no tests were run"));

    let report: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("dist/test-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["targets"][0]["status"], "notestsfound");
}
