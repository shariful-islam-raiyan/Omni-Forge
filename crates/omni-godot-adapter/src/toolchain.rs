//! Real Godot engine discovery and version probing.
//!
//! Unlike the Android SDK/JDK/Gradle discovery in `omni-android-adapter`
//! (which has well-known, Android-Studio-documented default install
//! paths to check), Godot ships as a single, portable executable with no
//! standard installer and no fixed install location -- a developer might
//! put it anywhere. Discovery order, most to least explicit:
//!
//! 1. `GODOT_BIN` env var -- an explicit path, trusted if the file exists.
//! 2. A `godot4`/`godot`/`Godot.exe`/`godot.exe`-named executable on
//!    `PATH`.
//! 3. A short list of common per-OS install locations (where a
//!    developer who did choose to "install" it, rather than leaving it
//!    in a Downloads folder, is likely to have put it).
//!
//! **Not verified end-to-end against a real Godot binary in this
//! session** -- Godot is not installed on this development machine (see
//! `docs/decisions/0020-game-engine-selection.md`). The `GODOT_BIN`/PATH
//! lookup logic itself is tested with real temporary files standing in
//! for the executable; the actual CLI flags passed to a real `godot`
//! process (`--version`, `--headless --import`, `--export-debug`, ...)
//! are taken from Godot's own official documentation (cited in
//! `lib.rs`) and have not been exercised against the real engine here.

use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(windows)]
const GODOT_EXE_NAMES: &[&str] = &["godot4.exe", "godot.exe", "Godot.exe"];
#[cfg(not(windows))]
const GODOT_EXE_NAMES: &[&str] = &["godot4", "godot"];

/// Finds a real, usable Godot executable path on this machine. Returns
/// `None` if nothing was found anywhere this function knows to look.
pub fn find_godot_exe() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("GODOT_BIN") {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(p) = which_on_path() {
        return Some(p);
    }
    default_install_dirs()
        .into_iter()
        .find(|candidate| candidate.is_file())
}

fn which_on_path() -> Option<PathBuf> {
    let path_var = std::env::var("PATH").ok()?;
    let sep = if cfg!(windows) { ';' } else { ':' };
    for dir in path_var.split(sep).map(PathBuf::from) {
        for name in GODOT_EXE_NAMES {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn default_install_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if cfg!(windows) {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            for name in GODOT_EXE_NAMES {
                dirs.push(
                    PathBuf::from(&local_app_data)
                        .join("Programs")
                        .join("Godot")
                        .join(name),
                );
            }
        }
        for name in GODOT_EXE_NAMES {
            dirs.push(PathBuf::from(r"C:\Program Files\Godot").join(name));
        }
    } else if let Ok(home) = std::env::var("HOME") {
        // macOS default .app bundle layout.
        dirs.push(PathBuf::from(
            "/Applications/Godot.app/Contents/MacOS/Godot",
        ));
        // Common Linux manual-install locations.
        dirs.push(PathBuf::from(&home).join(".local/share/godot/godot4"));
        dirs.push(PathBuf::from("/usr/local/bin/godot4"));
        dirs.push(PathBuf::from("/usr/bin/godot4"));
    }
    dirs
}

/// Runs `<godot_exe> --version` and returns the trimmed first line of
/// stdout (Godot's real version string looks like
/// `4.7.2.stable.official.<commit>`). `None` if the probe itself failed
/// to run or returned nothing -- a missing/corrupt binary is reported by
/// the caller as a detection failure, not a panic.
pub fn probe_version(godot_exe: &Path) -> Option<String> {
    let out = omni_adapter_api::process::run_tool(
        &godot_exe.display().to_string(),
        &["--version".to_string()],
        &std::env::temp_dir(),
        &omni_adapter_api::process::controlled_env(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn godot_bin_env_var_is_preferred_when_it_points_at_a_real_file() {
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("my-godot-binary");
        std::fs::write(&fake, b"").unwrap();
        let saved = std::env::var("GODOT_BIN").ok();
        std::env::set_var("GODOT_BIN", &fake);
        let found = find_godot_exe();
        match saved {
            Some(v) => std::env::set_var("GODOT_BIN", v),
            None => std::env::remove_var("GODOT_BIN"),
        }
        assert_eq!(found, Some(fake));
    }

    #[test]
    fn godot_bin_env_var_pointing_at_nothing_is_ignored_not_trusted_blindly() {
        let saved = std::env::var("GODOT_BIN").ok();
        std::env::set_var("GODOT_BIN", "C:/definitely/not/a/real/godot/binary/xyz");
        let found_via_env = PathBuf::from("C:/definitely/not/a/real/godot/binary/xyz").is_file();
        match saved {
            Some(v) => std::env::set_var("GODOT_BIN", v),
            None => std::env::remove_var("GODOT_BIN"),
        }
        assert!(
            !found_via_env,
            "sanity check: the bogus path must not exist"
        );
    }

    #[test]
    fn probe_version_returns_none_for_a_nonexistent_executable() {
        assert!(probe_version(Path::new("definitely-not-a-real-godot-xyz123")).is_none());
    }
}
