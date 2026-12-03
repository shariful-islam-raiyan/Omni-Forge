//! Real artifact inspection, shared by every `GameEngineAdapter` that
//! produces an APK or a native Windows executable (today: `godot` and
//! `bevy`) -- never trust a claimed export success without re-reading
//! the produced file, the same philosophy `android-gradle` already
//! applies to its own APK output.

use crate::ArtifactInfo;
use omni_core::diagnostics::{Diagnostic, Diagnostics};
use std::fs;
use std::io::Read;
use std::path::Path;

pub fn inspect(path: &Path) -> ArtifactInfo {
    let mut diagnostics = Diagnostics::new();
    let exists = path.is_file();
    if !exists {
        diagnostics.push(
            Diagnostic::error(
                "E-GAME-ARTIFACT-MISSING",
                format!(
                    "expected build artifact '{}' does not exist",
                    path.display()
                ),
            )
            .with_file(path.display().to_string()),
        );
        return ArtifactInfo {
            path: path.to_path_buf(),
            exists: false,
            kind: "unknown".to_string(),
            verified: false,
            details: Vec::new(),
            diagnostics,
        };
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match ext.as_str() {
        "apk" => inspect_apk(path),
        "exe" => inspect_windows_exe(path),
        other => ArtifactInfo {
            path: path.to_path_buf(),
            exists: true,
            kind: other.to_string(),
            verified: false,
            details: vec!["no specific verification implemented for this file type".to_string()],
            diagnostics,
        },
    }
}

/// Opens the artifact as a real zip archive and confirms it contains a
/// nonempty `AndroidManifest.xml` entry -- the same minimum real check
/// `android-gradle`'s `verify_apk` already does, generalized here so a
/// different engine-produced APK is held to the same bar.
fn inspect_apk(path: &Path) -> ArtifactInfo {
    let mut diagnostics = Diagnostics::new();
    let mut details = Vec::new();

    let verified = (|| -> Result<(), String> {
        let file = fs::File::open(path).map_err(|e| format!("could not open APK: {e}"))?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(|e| format!("not a valid zip archive: {e}"))?;
        let mut manifest_entry = archive
            .by_name("AndroidManifest.xml")
            .map_err(|_| "APK does not contain AndroidManifest.xml".to_string())?;
        let mut buf = Vec::new();
        manifest_entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("could not read AndroidManifest.xml: {e}"))?;
        if buf.is_empty() {
            return Err("AndroidManifest.xml is empty".to_string());
        }
        details.push(format!("AndroidManifest.xml: {} bytes", buf.len()));
        Ok(())
    })()
    .is_ok();

    if !verified {
        diagnostics.push(
            Diagnostic::error(
                "E-GAME-ARTIFACT-VERIFY",
                format!("'{}' does not look like a real, valid APK", path.display()),
            )
            .with_file(path.display().to_string()),
        );
    }

    ArtifactInfo {
        path: path.to_path_buf(),
        exists: true,
        kind: "android-apk".to_string(),
        verified,
        details,
        diagnostics,
    }
}

/// Checks the Windows "MZ" DOS header magic bytes -- a lightweight, real
/// check that the file is at least a genuine PE-family executable, not a
/// zero-byte stub or an unrelated file that happened to be named `.exe`.
fn inspect_windows_exe(path: &Path) -> ArtifactInfo {
    let mut diagnostics = Diagnostics::new();
    let mut details = Vec::new();
    let verified = (|| -> Result<(), String> {
        let mut file = fs::File::open(path).map_err(|e| format!("could not open file: {e}"))?;
        let mut header = [0u8; 2];
        file.read_exact(&mut header)
            .map_err(|e| format!("could not read header: {e}"))?;
        if &header != b"MZ" {
            return Err("missing MZ DOS header magic bytes".to_string());
        }
        details.push("MZ DOS header present".to_string());
        Ok(())
    })()
    .is_ok();

    if !verified {
        diagnostics.push(
            Diagnostic::error(
                "E-GAME-ARTIFACT-VERIFY",
                format!(
                    "'{}' does not look like a real Windows executable",
                    path.display()
                ),
            )
            .with_file(path.display().to_string()),
        );
    }

    ArtifactInfo {
        path: path.to_path_buf(),
        exists: true,
        kind: "windows-exe".to_string(),
        verified,
        details,
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_reported_clearly() {
        let info = inspect(Path::new("definitely/does/not/exist.apk"));
        assert!(!info.exists);
        assert!(!info.verified);
        assert!(info
            .diagnostics
            .items()
            .iter()
            .any(|d| d.code == "E-GAME-ARTIFACT-MISSING"));
    }

    #[test]
    fn a_plain_text_file_named_apk_fails_zip_verification() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fake.apk");
        fs::write(&path, b"not a zip file at all").unwrap();
        let info = inspect(&path);
        assert!(info.exists);
        assert!(!info.verified);
        assert!(info
            .diagnostics
            .items()
            .iter()
            .any(|d| d.code == "E-GAME-ARTIFACT-VERIFY"));
    }

    #[test]
    fn a_real_zip_with_a_nonempty_android_manifest_entry_verifies() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("real.apk");
        {
            let file = fs::File::create(&path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer
                .start_file(
                    "AndroidManifest.xml",
                    zip::write::SimpleFileOptions::default(),
                )
                .unwrap();
            use std::io::Write;
            writer.write_all(b"<manifest/>").unwrap();
            writer.finish().unwrap();
        }
        let info = inspect(&path);
        assert!(info.verified, "{info:?}");
    }

    #[test]
    fn a_file_without_the_mz_header_fails_exe_verification() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fake.exe");
        fs::write(&path, b"not a real PE executable").unwrap();
        let info = inspect(&path);
        assert!(!info.verified);
    }

    #[test]
    fn a_file_with_the_mz_header_verifies() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("real.exe");
        let mut bytes = vec![b'M', b'Z'];
        bytes.extend_from_slice(&[0u8; 62]);
        fs::write(&path, &bytes).unwrap();
        let info = inspect(&path);
        assert!(info.verified, "{info:?}");
    }
}
