//! `rai test`: runs a real test command for each enabled target and
//! reports exactly what happened -- it never claims a pass when nothing
//! ran.
//!
//! For each target, the command to run is decided in this order:
//!
//! 1. An explicit `test.targets.<name>` entry in rai.yaml (`command`,
//!    optional `cwd`, optional `timeout_secs`) -- always wins when present,
//!    run exactly as written, no shell.
//! 2. Absent that, the target's adapter's own real `test` operation, for
//!    an adapter that declares it (today: `python-backend`, which looks
//!    for a component's own `<stem>_test.py` sibling file -- a genuine
//!    adapter-protocol capability, not project-level config). If the
//!    adapter declares `test` but finds nothing to run for this specific
//!    component, this falls through to step 3, exactly like an adapter
//!    that doesn't declare `test` at all.
//! 3. Absent that, a documented, adapter-specific convention (see
//!    `docs/testing.md`): `cargo test` for `rust-backend`/`windows-desktop`
//!    when a `Cargo.toml` exists, `go test ./...` for `go-backend` when a
//!    `go.mod` exists, `npm test` for `node-backend`/`typescript-backend`
//!    when `package.json` declares a non-placeholder `scripts.test`, and
//!    `pytest`/`python -m unittest discover` for `python-backend` when a
//!    `tests/` directory exists.
//! 4. Otherwise the target is honestly reported as `NoTestsFound` -- not
//!    silently skipped, not faked as passing.
//!
//! Every command that does run goes through
//! `omni_adapter_api::process::run_tool`: no shell, a controlled
//! environment, and an enforced timeout with kill-on-timeout, exactly like
//! every other external tool invocation in this project.

use crate::diag_print;
use crate::orchestrator;
use crate::registry;
use omni_adapter_api::process::{controlled_env, known_aliases, resolve_executable, run_tool};
use omni_core::loader;
use omni_core::spec::project::TargetTestConfig;
use omni_core::spec::test_report::{ProjectRef, TargetTestResult, TestReport, TestStatus};
use std::path::Path;
use std::time::{Duration, Instant};

const DEFAULT_TIMEOUT_SECS: u64 = 300;
const TAIL_MAX: usize = 4000;

pub fn run(
    cwd: &Path,
    requested_targets: &[String],
    json: bool,
    timeout_override: Option<u64>,
) -> i32 {
    let root = match loader::find_project_root(cwd) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };

    let (loaded, diags) = match loader::load_project(&root) {
        Ok(ok) => ok,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    diag_print::print_all(diags.items());

    let (components, comp_diags) = match omni_core::components::discover_components(
        &root,
        &loaded.file.components.directory,
    ) {
        Ok(ok) => ok,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    diag_print::print_all(comp_diags.items());
    if comp_diags.has_errors() {
        return 1;
    }
    let adapters = registry::built_in_adapters();

    let enabled: Vec<String> = loaded
        .file
        .targets
        .iter()
        .filter(|(_, c)| c.enabled)
        .map(|(n, _)| n.clone())
        .collect();

    let target_names: Vec<String> = if requested_targets.is_empty() {
        enabled.clone()
    } else {
        for t in requested_targets {
            if !enabled.contains(t) {
                eprintln!(
                    "error: E-TEST-UNKNOWN-TARGET: '{t}' is not an enabled target in rai.yaml (enabled: {})",
                    enabled.join(", ")
                );
                return 1;
            }
        }
        requested_targets.to_vec()
    };

    if target_names.is_empty() {
        println!("No enabled targets; nothing to test.");
        return 0;
    }

    let mut results = Vec::new();

    for t in &target_names {
        let cfg = loaded.file.targets.get(t);
        let adapter_id = cfg.and_then(|c| c.adapter.clone());

        let explicit = loaded.file.test.targets.get(t).cloned();

        if explicit.is_none() {
            let supports_adapter_test = adapter_id.as_deref().is_some_and(|id| {
                adapters.iter().any(|a| {
                    a.manifest().id == id && a.manifest().capabilities.supports_operation("test")
                })
            });
            if supports_adapter_test {
                let outcome = orchestrator::test_target(&loaded, t, &components, &adapters);
                if outcome.ran {
                    let diag_items = outcome.diagnostics.items();
                    let stderr_tail = diag_items
                        .iter()
                        .filter_map(|d| d.explanation.as_deref())
                        .collect::<Vec<_>>()
                        .join("\n");
                    let message = diag_items
                        .iter()
                        .map(|d| format!("{}: {}", d.code, d.message))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let adapter_label = adapter_id.clone().unwrap_or_default();
                    let status = if outcome.passed {
                        println!("==> testing target '{t}' (adapter:{adapter_label}): PASSED");
                        TestStatus::Passed
                    } else {
                        println!("    target '{t}': FAILED (adapter:{adapter_label})");
                        if !message.is_empty() {
                            eprintln!("    {}", indent(&message));
                        }
                        TestStatus::Failed
                    };
                    results.push(TargetTestResult {
                        target: t.clone(),
                        status,
                        command: None,
                        exit_code: None,
                        duration_ms: 0,
                        source: format!("adapter:{adapter_label}"),
                        stdout_tail: String::new(),
                        stderr_tail: tail(&stderr_tail),
                        message: if message.is_empty() {
                            None
                        } else {
                            Some(message)
                        },
                    });
                    continue;
                }
                // Adapter declares `test` but found nothing to run for
                // this component -- fall through exactly like an
                // adapter without the capability at all.
            }
        }

        let (command, cwd_rel, timeout_secs, source): (Vec<String>, Option<String>, u64, String) =
            if let Some(TargetTestConfig {
                command,
                cwd,
                timeout_secs,
            }) = explicit
            {
                (command, cwd, timeout_secs, "explicit".to_string())
            } else if let Some((command, label)) = detect_convention(&root, adapter_id.as_deref()) {
                (command, None, DEFAULT_TIMEOUT_SECS, label.to_string())
            } else {
                results.push(TargetTestResult {
                    target: t.clone(),
                    status: TestStatus::NoTestsFound,
                    command: None,
                    exit_code: None,
                    duration_ms: 0,
                    source: "none".to_string(),
                    stdout_tail: String::new(),
                    stderr_tail: String::new(),
                    message: Some(format!(
                        "no explicit test.targets.{t} command in rai.yaml and no recognized test convention for adapter {:?} -- see docs/testing.md",
                        adapter_id.as_deref().unwrap_or("<none>")
                    )),
                });
                continue;
            };

        let timeout = Duration::from_secs(timeout_override.unwrap_or(timeout_secs));
        let work_dir = match &cwd_rel {
            Some(rel) => match omni_core::paths::safe_join(&root, rel) {
                Ok(p) => p,
                Err(e) => {
                    results.push(TargetTestResult {
                        target: t.clone(),
                        status: TestStatus::Error,
                        command: Some(command.clone()),
                        exit_code: None,
                        duration_ms: 0,
                        source: source.clone(),
                        stdout_tail: String::new(),
                        stderr_tail: String::new(),
                        message: Some(format!("invalid test cwd '{rel}': {e}")),
                    });
                    continue;
                }
            },
            None => root.clone(),
        };

        println!("==> testing target '{t}' ({source}): {}", command.join(" "));

        let executable =
            resolve_executable(&known_aliases(&command[0])).unwrap_or_else(|| command[0].clone());
        let start = Instant::now();
        let result = run_tool(
            &executable,
            &command[1..],
            &work_dir,
            &controlled_env(),
            timeout,
        );
        let duration_ms = start.elapsed().as_millis() as u64;

        let test_result = match result {
            Ok(out) => TargetTestResult {
                target: t.clone(),
                status: if out.success {
                    TestStatus::Passed
                } else {
                    TestStatus::Failed
                },
                command: Some(command.clone()),
                exit_code: Some(if out.success { 0 } else { 1 }),
                duration_ms,
                source: source.clone(),
                stdout_tail: tail(&out.stdout),
                stderr_tail: tail(&out.stderr),
                message: None,
            },
            Err(diag) => TargetTestResult {
                target: t.clone(),
                status: if diag.code == "E-TOOL-TIMEOUT" {
                    TestStatus::TimedOut
                } else {
                    TestStatus::Error
                },
                command: Some(command.clone()),
                exit_code: None,
                duration_ms,
                source: source.clone(),
                stdout_tail: String::new(),
                stderr_tail: String::new(),
                message: Some(diag.message),
            },
        };

        match test_result.status {
            TestStatus::Passed => println!("    target '{t}': PASSED"),
            TestStatus::Failed => {
                println!(
                    "    target '{t}': FAILED (exit code {:?})",
                    test_result.exit_code
                );
                if !test_result.stderr_tail.is_empty() {
                    eprintln!("    stderr:\n{}", indent(&test_result.stderr_tail));
                }
            }
            TestStatus::TimedOut => {
                println!("    target '{t}': TIMED OUT after {}s", timeout.as_secs())
            }
            TestStatus::Error => println!(
                "    target '{t}': ERROR: {}",
                test_result.message.as_deref().unwrap_or("unknown error")
            ),
            TestStatus::NoTestsFound => unreachable!(),
        }

        results.push(test_result);
    }

    let report = TestReport::new(
        ProjectRef {
            name: loaded.file.project.name.clone(),
            version: loaded.file.project.version.clone(),
        },
        results,
    );

    let report_path = root
        .join(&loaded.file.build.output)
        .join("test-report.json");
    if let Some(parent) = report_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match serde_json::to_string_pretty(&report) {
        Ok(text) => {
            if let Err(e) = std::fs::write(&report_path, &text) {
                eprintln!(
                    "warning: could not write test report to '{}': {e}",
                    report_path.display()
                );
            } else {
                println!("\ntest report written to {}", report_path.display());
            }
            if json {
                println!("{text}");
            }
        }
        Err(e) => eprintln!("warning: could not serialize test report: {e}"),
    }

    use omni_core::spec::test_report::OverallTestStatus;
    match report.status {
        OverallTestStatus::Passed => {
            println!("\ntest PASSED");
            0
        }
        OverallTestStatus::NoTestsFound => {
            println!("\nno tests were run: no target had an explicit test command or a recognized test convention (see docs/testing.md)");
            0
        }
        OverallTestStatus::Failed => {
            println!("\ntest FAILED");
            1
        }
    }
}

/// Adapter-specific, documented test-runner conventions -- never a guess,
/// never applied unless the real marker file this convention depends on
/// is actually present. Returns `(argv, source_label)`.
fn detect_convention(root: &Path, adapter_id: Option<&str>) -> Option<(Vec<String>, &'static str)> {
    match adapter_id {
        Some("rust-backend") | Some("windows-desktop") => {
            if root.join("Cargo.toml").is_file() {
                Some((
                    vec!["cargo".to_string(), "test".to_string()],
                    "convention:cargo-test",
                ))
            } else {
                None
            }
        }
        Some("go-backend") => {
            if root.join("go.mod").is_file() {
                Some((
                    vec!["go".to_string(), "test".to_string(), "./...".to_string()],
                    "convention:go-test",
                ))
            } else {
                None
            }
        }
        Some("node-backend") | Some("typescript-backend") => {
            let pkg = root.join("package.json");
            if package_json_has_real_test_script(&pkg) {
                Some((
                    vec!["npm".to_string(), "test".to_string()],
                    "convention:npm-test",
                ))
            } else {
                None
            }
        }
        Some("python-backend") => {
            if root.join("tests").is_dir() {
                if resolve_executable(&["pytest".to_string()]).is_some() {
                    Some((
                        vec!["pytest".to_string(), "tests".to_string()],
                        "convention:pytest",
                    ))
                } else {
                    // Explicit `-s tests` rather than relying on
                    // discover's default "." start dir: without
                    // `__init__.py`, discover's default recursion into a
                    // subdirectory silently finds nothing on this
                    // project's own Python (3.14) -- a real, reproduced
                    // quirk, not a hypothetical one. Passing the test
                    // directory as the start dir directly avoids it.
                    let python = resolve_executable(&known_aliases("python3"))?;
                    Some((
                        vec![
                            python,
                            "-m".to_string(),
                            "unittest".to_string(),
                            "discover".to_string(),
                            "-s".to_string(),
                            "tests".to_string(),
                        ],
                        "convention:unittest",
                    ))
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

fn package_json_has_real_test_script(path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return false;
    };
    let Some(script) = value
        .get("scripts")
        .and_then(|s| s.get("test"))
        .and_then(|t| t.as_str())
    else {
        return false;
    };
    // npm's own `npm init` default placeholder: present but not real.
    !script.contains("Error: no test specified")
}

fn tail(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.len() <= TAIL_MAX {
        trimmed.to_string()
    } else {
        format!("...{}", &trimmed[trimmed.len() - TAIL_MAX..])
    }
}

fn indent(s: &str) -> String {
    s.lines()
        .map(|l| format!("      {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}
