//! Bevy toolchain discovery. Unlike Godot/Unreal (a separate installed
//! engine binary), Bevy is a pure Rust library crate -- a "Bevy
//! project" is just a Rust binary crate with `bevy` in its
//! `Cargo.toml`. "Detecting the engine" here really means "is there a
//! working `cargo`/`rustc`" -- which, for this specific project, is
//! always true: Rust is OmniForge's own hard build dependency (the
//! same precedent `rust-backend`'s adapter already documents in
//! ADR 0017). This is the one real, immediately-verifiable advantage
//! this adapter has over `godot`/`unreal`: no new install, no account,
//! no multi-gigabyte download -- just the compiler already building
//! `rai` itself.

use omni_adapter_api::process::{controlled_env, resolve_executable, run_tool};
use std::path::Path;
use std::time::Duration;

/// Finds a real `cargo` executable the same way every other adapter in
/// this project resolves a toolchain binary -- a real spawn probe
/// (`cargo --version`), not just a `PATH` string match.
pub fn find_cargo() -> Option<String> {
    resolve_executable(&["cargo".to_string()])
}

/// Runs `cargo --version` and returns the trimmed stdout line.
pub fn probe_version(cargo_exe: &str) -> Option<String> {
    let out = run_tool(
        cargo_exe,
        &["--version".to_string()],
        &std::env::temp_dir(),
        &controlled_env(),
        Duration::from_secs(10),
    )
    .ok()?;
    let line = out.stdout.lines().next()?.trim();
    if line.is_empty() {
        None
    } else {
        Some(line.to_string())
    }
}

/// A minimal, deliberately hand-rolled `[package] name = "..."` reader
/// for a project's `Cargo.toml` -- avoids pulling in a full TOML parser
/// for one field, the same "stay dependency-free for a narrow, well-
/// understood format" choice `rust-backend`'s adapter already makes
/// for its own component script (ADR 0017). Returns `None` if the file
/// can't be read or no `name` is found inside a `[package]` section.
pub fn read_package_name(cargo_toml_path: &Path) -> Option<String> {
    let contents = std::fs::read_to_string(cargo_toml_path).ok()?;
    let mut in_package_section = false;
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.starts_with('[') {
            in_package_section = line == "[package]";
            continue;
        }
        if !in_package_section {
            continue;
        }
        if let Some(rest) = line.strip_prefix("name") {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('=') {
                let value = rest.trim().trim_matches('"').trim_matches('\'');
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_real_working_cargo() {
        // This asserts the real environment this project itself needs
        // to build at all -- true on this development machine and on
        // every CI runner, since `cargo` is this whole repository's
        // own hard build dependency.
        assert!(find_cargo().is_some());
    }

    #[test]
    fn probe_version_returns_a_real_cargo_version_string() {
        let Some(cargo) = find_cargo() else {
            return;
        };
        let version = probe_version(&cargo).expect("a real cargo should report its version");
        assert!(version.to_lowercase().starts_with("cargo"));
    }

    #[test]
    fn read_package_name_finds_the_name_under_package_section() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Cargo.toml");
        std::fs::write(
            &path,
            "[package]\nname = \"my-bevy-game\"\nversion = \"0.1.0\"\n\n[dependencies]\nbevy = \"0.14\"\n",
        )
        .unwrap();
        assert_eq!(read_package_name(&path), Some("my-bevy-game".to_string()));
    }

    #[test]
    fn read_package_name_does_not_confuse_a_dependency_named_name_field() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Cargo.toml");
        std::fs::write(
            &path,
            "[package]\nname = \"real-name\"\n\n[dependencies.something]\nname = \"not-the-package-name\"\n",
        )
        .unwrap();
        assert_eq!(read_package_name(&path), Some("real-name".to_string()));
    }

    #[test]
    fn read_package_name_returns_none_for_a_missing_file() {
        assert_eq!(
            read_package_name(Path::new("definitely/not/a/real/Cargo.toml")),
            None
        );
    }
}
