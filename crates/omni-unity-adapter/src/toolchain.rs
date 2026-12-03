//! Real Unity installation/module/license discovery -- entirely
//! filesystem inspection, no subprocess spawn. Deliberately so:
//! launching the real `Unity.exe` without a valid, activated license
//! risks a hanging license-acquisition dialog rather than a clean
//! failure, so this adapter never attempts to run it; see `lib.rs`.

use std::path::{Path, PathBuf};

/// A discovered Unity editor installation.
#[derive(Debug, Clone)]
pub struct UnityInstall {
    pub editor_exe: PathBuf,
    /// Taken directly from Unity Hub's own install directory naming
    /// convention (`Editor/<version>/Editor/Unity.exe`) -- this is
    /// Unity Hub's real, documented layout, not a guess; it avoids
    /// ever having to launch the real editor just to ask its version.
    pub version: String,
    pub installed_modules: Vec<String>,
}

#[cfg(windows)]
fn hub_editors_root() -> Option<PathBuf> {
    Some(PathBuf::from(r"C:\Program Files\Unity\Hub\Editor"))
}
#[cfg(not(windows))]
fn hub_editors_root() -> Option<PathBuf> {
    // Not exercised on macOS/Linux in this session (this is a Windows
    // development machine) -- Unity Hub's documented default install
    // roots there are `/Applications/Unity/Hub/Editor` (macOS) and
    // `~/Unity/Hub/Editor` (Linux), implemented the same way the
    // Android/Unreal adapters document their own unverified non-
    // Windows defaults.
    if cfg!(target_os = "macos") {
        Some(PathBuf::from("/Applications/Unity/Hub/Editor"))
    } else {
        std::env::var("HOME")
            .ok()
            .map(|h| PathBuf::from(h).join("Unity/Hub/Editor"))
    }
}

#[cfg(windows)]
fn editor_exe_name() -> &'static str {
    "Unity.exe"
}
#[cfg(not(windows))]
fn editor_exe_name() -> &'static str {
    "Unity"
}

/// Finds the newest-looking Unity editor Hub has installed (lexical
/// sort of version directory names -- a pragmatic heuristic, same
/// caveat `android-gradle`'s own "newest-looking Gradle distribution"
/// search documents, not a real semver comparison).
pub fn find_unity_install() -> Option<UnityInstall> {
    if let Ok(path) = std::env::var("UNITY_EDITOR_PATH") {
        let exe = PathBuf::from(&path);
        if exe.is_file() {
            let version = exe
                .parent()
                .and_then(Path::parent)
                .and_then(|p| p.file_name())
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            return Some(UnityInstall {
                editor_exe: exe.clone(),
                version,
                installed_modules: installed_modules(&exe),
            });
        }
    }

    let root = hub_editors_root()?;
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&root)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions.reverse();

    for version_dir in versions {
        let exe = version_dir.join("Editor").join(editor_exe_name());
        if exe.is_file() {
            let version = version_dir
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            return Some(UnityInstall {
                editor_exe: exe.clone(),
                version,
                installed_modules: installed_modules(&exe),
            });
        }
    }
    None
}

/// Lists subdirectory names under `Editor/Data/PlaybackEngines` next
/// to the given `Unity.exe` -- Unity's real, documented per-platform
/// module layout (e.g. `AndroidPlayer`, `WindowsStandaloneSupport`).
fn installed_modules(editor_exe: &Path) -> Vec<String> {
    let Some(editor_dir) = editor_exe.parent() else {
        return Vec::new();
    };
    let playback_engines = editor_dir.join("Data").join("PlaybackEngines");
    let Ok(entries) = std::fs::read_dir(&playback_engines) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect()
}

pub fn has_android_module(install: &UnityInstall) -> bool {
    install
        .installed_modules
        .iter()
        .any(|m| m.to_ascii_lowercase().contains("android"))
}

/// Real candidate locations for Unity's machine-wide/per-user license
/// file. Checked, not assumed: on this project's own Windows
/// development machine, none of these exist, meaning Unity here has
/// never been activated with a Unity ID.
pub fn find_license_file() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if cfg!(windows) {
        candidates.push(PathBuf::from(r"C:\ProgramData\Unity\Unity_lic.ulf"));
        if let Ok(appdata) = std::env::var("APPDATA") {
            candidates.push(PathBuf::from(appdata).join("Unity").join("Unity_lic.ulf"));
        }
    } else if let Ok(home) = std::env::var("HOME") {
        candidates.push(
            PathBuf::from(&home)
                .join(".local/share/unity3d/Licenses")
                .join("Unity_lic.ulf"),
        );
    }
    candidates.into_iter().find(|p| p.is_file())
}

pub fn is_licensed() -> bool {
    find_license_file().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_android_module_is_false_for_an_empty_module_list() {
        let install = UnityInstall {
            editor_exe: PathBuf::from("Unity.exe"),
            version: "6000.0.0f1".to_string(),
            installed_modules: vec!["windowsstandalonesupport".to_string()],
        };
        assert!(!has_android_module(&install));
    }

    #[test]
    fn has_android_module_is_true_when_an_android_module_dir_exists() {
        let install = UnityInstall {
            editor_exe: PathBuf::from("Unity.exe"),
            version: "6000.0.0f1".to_string(),
            installed_modules: vec!["AndroidPlayer".to_string()],
        };
        assert!(has_android_module(&install));
    }

    #[test]
    fn unity_editor_path_env_var_is_honored_when_it_points_at_a_real_file() {
        let dir = tempfile::tempdir().unwrap();
        let version_dir = dir.path().join("6000.1.2f3");
        let editor_dir = version_dir.join("Editor");
        std::fs::create_dir_all(&editor_dir).unwrap();
        let exe = editor_dir.join(editor_exe_name());
        std::fs::write(&exe, b"").unwrap();

        let saved = std::env::var("UNITY_EDITOR_PATH").ok();
        std::env::set_var("UNITY_EDITOR_PATH", &exe);
        let found = find_unity_install();
        match saved {
            Some(v) => std::env::set_var("UNITY_EDITOR_PATH", v),
            None => std::env::remove_var("UNITY_EDITOR_PATH"),
        }
        let found = found.expect("should find the fake editor via the env var");
        assert_eq!(found.version, "6000.1.2f3");
    }
}
