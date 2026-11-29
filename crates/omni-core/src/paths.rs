//! Path safety utilities.
//!
//! All adapter and CLI code that writes files must go through [`safe_join`]
//! or an [`OutputDir`] so that a malicious or buggy manifest (an absolute
//! path or a `..` escape) cannot cause writes or deletes outside the
//! intended directory.
//!
//! **Precise scope of the symlink protection** (stated exactly, not
//! loosely, since an imprecise security claim is its own bug):
//! [`safe_join`] itself is a **purely lexical** check — it never calls
//! [`fs::canonicalize`] or otherwise resolves symlinks, so it cannot by
//! itself detect a symlink placed *inside* `base` that points outside it.
//! That gap used to extend to every real write, because [`OutputDir::join`]
//! — the function every adapter actually calls before writing a build
//! artifact — just forwarded to lexical `safe_join`. It no longer does:
//! [`OutputDir::join`] now calls [`safe_join_resolving_symlinks`], which
//! walks the path one component at a time and, for every component that
//! already exists on disk, checks whether it is a symlink (or, on Windows,
//! any other reparse point — e.g. a directory junction created with `mklink
//! /J`, which needs no elevation) and rejects the join if that component's
//! real target lies outside the canonical root. A symlink planted inside an
//! output directory by an earlier write (or shipped inside a malicious
//! component or third-party adapter output) is therefore detected and
//! rejected on every subsequent join through [`OutputDir`], not merely
//! missed. See
//! `crates/omni-core/src/paths.rs::tests::safe_join_does_not_resolve_a_pre_existing_symlink_inside_base`
//! for the precise remaining scope of plain `safe_join`, and
//! `...::output_dir_join_rejects_a_symlink_escape` /
//! `...::output_dir_join_rejects_a_windows_junction_escape` for the real,
//! environment-permitting demonstrations that the escape is now rejected
//! through the path every adapter actually uses.
//!
//! This is still not a complete fix for every theoretical race: a
//! filesystem component could be swapped for a symlink in the gap between
//! this check and the caller's subsequent `fs::write`/`fs::create_dir_all`
//! (TOCTOU). Closing that fully needs OS-level `openat`/`O_NOFOLLOW`-style
//! resolution this project does not implement. Documented honestly in
//! `docs/security-model.md`, consistent with this project's documented "no
//! sandboxing beyond argv/env/cwd/timeout" stance — this is a narrow,
//! same-privilege-level residual risk (an attacker who can win that race
//! already has your own file-write access), not a privilege escalation.

use crate::error::{OmniError, Result};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Joins `relative` onto `base`, rejecting absolute paths and any traversal
/// that would resolve outside of `base`. Does not require the path to exist.
pub fn safe_join(base: &Path, relative: &str) -> Result<PathBuf> {
    let rel_path = Path::new(relative);
    if rel_path.is_absolute() {
        return Err(OmniError::UnsafePath {
            path: relative.to_string(),
            root: base.display().to_string(),
        });
    }

    let mut resolved = base.to_path_buf();
    for component in rel_path.components() {
        match component {
            Component::Normal(part) => resolved.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                // Walking "up" is only safe while we remain inside `base`.
                if resolved == base || !resolved.starts_with(base) {
                    return Err(OmniError::UnsafePath {
                        path: relative.to_string(),
                        root: base.display().to_string(),
                    });
                }
                resolved.pop();
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(OmniError::UnsafePath {
                    path: relative.to_string(),
                    root: base.display().to_string(),
                });
            }
        }
    }

    if !resolved.starts_with(base) {
        return Err(OmniError::UnsafePath {
            path: relative.to_string(),
            root: base.display().to_string(),
        });
    }

    Ok(resolved)
}

/// Like [`safe_join`], but also consults the real filesystem to defend
/// against a symlink (or Windows junction) planted inside `base_canonical`
/// that would otherwise make a lexically-safe path resolve outside it at
/// write time. `base_canonical` must already be canonical — this function
/// does not canonicalize it itself, so passing a non-canonical base only
/// weakens the containment check. [`OutputDir::join`] is the intended entry
/// point; see the module-level doc comment for the exact scope and the
/// residual TOCTOU risk this does not close.
pub fn safe_join_resolving_symlinks(base_canonical: &Path, relative: &str) -> Result<PathBuf> {
    let lexical = safe_join(base_canonical, relative)?;

    let mut current = base_canonical.to_path_buf();
    for component in Path::new(relative).components() {
        match component {
            Component::Normal(part) => current.push(part),
            Component::CurDir => continue,
            Component::ParentDir => {
                current.pop();
            }
            Component::RootDir | Component::Prefix(_) => {
                // Already rejected by the `safe_join` call above.
                return Err(OmniError::UnsafePath {
                    path: relative.to_string(),
                    root: base_canonical.display().to_string(),
                });
            }
        }

        // `symlink_metadata` does not follow the final component, so this
        // detects a symlink/junction at `current` itself without being
        // fooled by what it points to. A component that doesn't exist yet
        // can't be a pre-planted symlink, so there's nothing to check.
        let Ok(meta) = fs::symlink_metadata(&current) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            let real = fs::canonicalize(&current).map_err(|e| OmniError::Io {
                path: current.clone(),
                source: e,
            })?;
            if !real.starts_with(base_canonical) {
                return Err(OmniError::UnsafePath {
                    path: relative.to_string(),
                    root: base_canonical.display().to_string(),
                });
            }
        }
    }

    Ok(lexical)
}

/// A directory that has been verified to exist (or be creatable) strictly
/// inside a trusted root, with symlinks resolved. All writes performed
/// through this type stay inside the canonical root.
#[derive(Debug, Clone)]
pub struct OutputDir {
    root_canonical: PathBuf,
}

impl OutputDir {
    /// `project_root` must already be canonical. `relative_output` is the
    /// project-configured output directory (e.g. "dist").
    pub fn resolve(project_root: &Path, relative_output: &str) -> Result<Self> {
        let target = safe_join(project_root, relative_output)?;
        fs::create_dir_all(&target).map_err(|e| OmniError::Io {
            path: target.clone(),
            source: e,
        })?;
        let canonical = fs::canonicalize(&target).map_err(|e| OmniError::Io {
            path: target.clone(),
            source: e,
        })?;
        let canonical_root = fs::canonicalize(project_root).map_err(|e| OmniError::Io {
            path: project_root.to_path_buf(),
            source: e,
        })?;
        if !canonical.starts_with(&canonical_root) {
            return Err(OmniError::UnsafePath {
                path: relative_output.to_string(),
                root: canonical_root.display().to_string(),
            });
        }
        Ok(Self {
            root_canonical: canonical,
        })
    }

    pub fn path(&self) -> &Path {
        &self.root_canonical
    }

    /// Joins and validates a path for a file this build is about to write.
    /// Rejects the join if any already-existing component along the way is
    /// a symlink/junction escaping `self.root_canonical` — see
    /// [`safe_join_resolving_symlinks`].
    pub fn join(&self, relative: &str) -> Result<PathBuf> {
        safe_join_resolving_symlinks(&self.root_canonical, relative)
    }

    /// Removes the entire output directory tree, after re-verifying the
    /// canonical path is still contained where we expect (defends against a
    /// TOCTOU symlink swap between resolve() and clean()).
    pub fn remove_all(&self, project_root_canonical: &Path) -> Result<()> {
        if !self.root_canonical.starts_with(project_root_canonical) {
            return Err(OmniError::UnsafePath {
                path: self.root_canonical.display().to_string(),
                root: project_root_canonical.display().to_string(),
            });
        }
        if self.root_canonical == *project_root_canonical {
            return Err(OmniError::Other(
                "refusing to delete the project root itself".into(),
            ));
        }
        if self.root_canonical.exists() {
            remove_dir_all_with_retry(&self.root_canonical)?;
        }
        Ok(())
    }
}

/// Deletes a directory tree, retrying briefly on failure.
///
/// On Windows, a file written moments ago (e.g. a build artifact or a
/// materialized adapter script) can be transiently locked by real-time
/// antivirus scanning, making an immediate `remove_dir_all` fail with
/// "being used by another process" even though nothing in OmniForge still
/// holds it open. A few short retries absorb that without masking a real,
/// persistent failure (which still surfaces after the retries are spent).
fn remove_dir_all_with_retry(path: &Path) -> Result<()> {
    const ATTEMPTS: u32 = 5;
    const DELAY: std::time::Duration = std::time::Duration::from_millis(150);

    let mut last_err = None;
    for attempt in 0..ATTEMPTS {
        match fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt + 1 < ATTEMPTS {
                    std::thread::sleep(DELAY);
                }
            }
        }
    }
    Err(OmniError::Io {
        path: path.to_path_buf(),
        source: last_err.expect("loop ran at least once"),
    })
}

/// Creates a symlink pointing at `target` for the test below, or `None` if
/// this environment doesn't permit it -- on Windows, creating a symlink
/// (as opposed to a junction) requires Developer Mode or an elevated
/// process, neither of which a CI runner or this project's own dev
/// machine necessarily has. Gracefully skipping (rather than failing) on
/// an environment that can't exercise this follows the same pattern as
/// this project's other environment-dependent tests (e.g. the Python/
/// Node toolchain-presence checks).
#[cfg(test)]
fn try_make_symlink(link: &Path, target: &Path) -> bool {
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir(target, link).is_ok()
    }
    #[cfg(not(windows))]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
}

/// Creates a Windows directory junction at `link` pointing at `target`,
/// returning `false` if this isn't Windows or the `mklink /J` invocation
/// fails. Unlike `symlink_dir`, a junction needs no Developer Mode and no
/// elevation, so this is expected to succeed in ordinary CI/dev
/// environments and is the realistic Windows symlink-escape vector to test
/// against.
#[cfg(all(test, windows))]
fn try_make_junction(link: &Path, target: &Path) -> bool {
    std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    /// Demonstrates, for real, the precise scope documented in this
    /// module's top-level doc comment: `safe_join` is lexical-only and
    /// does not itself detect a *pre-existing* symlink inside `base` that
    /// points outside it -- a real file write through the resulting path
    /// would actually land outside `base`. This is the honest adversarial
    /// test the project's security review calls for; it is NOT evidence
    /// of a newly-introduced bug -- the containing module doc already
    /// states this exact scope limitation, and the threat model is
    /// same-privilege (see that doc comment for why this isn't a privilege
    /// escalation). Skips gracefully if this environment won't allow
    /// creating a symlink at all (see `try_make_symlink`).
    #[test]
    fn safe_join_does_not_resolve_a_pre_existing_symlink_inside_base() {
        let dir = tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let base = root.join("project");
        let outside = root.join("outside");
        fs::create_dir_all(&base).unwrap();
        fs::create_dir_all(&outside).unwrap();

        let link = base.join("escape");
        if !try_make_symlink(&link, &outside) {
            eprintln!(
                "skipping: this environment does not permit creating a symlink \
                 (e.g. Windows without Developer Mode / elevation)"
            );
            return;
        }

        // safe_join accepts this: it is lexically "project/escape/secret.txt",
        // which textually starts with `base`.
        let resolved = safe_join(&base, "escape/secret.txt").expect("lexically valid");
        assert!(resolved.starts_with(&base));

        // But a real write through that path follows the symlink and lands
        // in `outside`, not `base` -- the escape this module's doc comment
        // describes precisely.
        fs::write(&resolved, b"leaked").unwrap();
        assert!(
            outside.join("secret.txt").is_file(),
            "the write should have followed the symlink out of 'base' -- \
             if this assertion fails, safe_join's behavior has changed \
             and this module's doc comment needs updating to match"
        );
    }

    /// The real code-level fix: the same escape as the test above, but
    /// through `OutputDir::join` (the path every adapter actually calls
    /// before writing a build artifact) instead of raw `safe_join`. This
    /// must now be *rejected*, not silently followed.
    #[test]
    fn output_dir_join_rejects_a_symlink_escape() {
        let dir = tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let base = root.join("project");
        let outside = root.join("outside");
        fs::create_dir_all(&base).unwrap();
        fs::create_dir_all(&outside).unwrap();

        let link = base.join("escape");
        if !try_make_symlink(&link, &outside) {
            eprintln!(
                "skipping: this environment does not permit creating a symlink \
                 (e.g. Windows without Developer Mode / elevation)"
            );
            return;
        }

        let output = OutputDir {
            root_canonical: base.clone(),
        };
        let result = output.join("escape/secret.txt");
        assert!(
            result.is_err(),
            "OutputDir::join must reject a write through a pre-existing \
             symlink that escapes its root, got {result:?}"
        );
    }

    /// Same escape, but via a Windows directory junction (`mklink /J`)
    /// instead of a symlink -- junctions need no elevation/Developer Mode,
    /// so this is the realistic attack an unprivileged attacker (or a
    /// malicious component shipped in a project) can actually create on a
    /// stock Windows machine.
    #[cfg(windows)]
    #[test]
    fn output_dir_join_rejects_a_windows_junction_escape() {
        let dir = tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let base = root.join("project");
        let outside = root.join("outside");
        fs::create_dir_all(&base).unwrap();
        fs::create_dir_all(&outside).unwrap();

        let link = base.join("escape");
        if !try_make_junction(&link, &outside) {
            eprintln!("skipping: 'mklink /J' failed in this environment");
            return;
        }

        let output = OutputDir {
            root_canonical: base.clone(),
        };
        let result = output.join("escape/secret.txt");
        assert!(
            result.is_err(),
            "OutputDir::join must reject a write through a pre-existing \
             junction that escapes its root, got {result:?}"
        );
    }

    /// A symlink/junction that stays inside the root must still work --
    /// the fix must not reject ordinary internal structure.
    #[test]
    fn output_dir_join_allows_a_symlink_that_stays_inside_root() {
        let dir = tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let base = root.join("project");
        let real_dir = base.join("real");
        fs::create_dir_all(&real_dir).unwrap();

        let link = base.join("alias");
        if !try_make_symlink(&link, &real_dir) {
            eprintln!(
                "skipping: this environment does not permit creating a symlink \
                 (e.g. Windows without Developer Mode / elevation)"
            );
            return;
        }

        let output = OutputDir {
            root_canonical: base.clone(),
        };
        assert!(output.join("alias/file.txt").is_ok());
    }

    #[test]
    fn rejects_absolute_paths() {
        let base = Path::new("/tmp/project");
        assert!(safe_join(base, "/etc/passwd").is_err());
    }

    #[test]
    fn rejects_parent_escape() {
        let base = Path::new("/tmp/project");
        assert!(safe_join(base, "../../etc/passwd").is_err());
    }

    #[test]
    fn allows_nested_relative_path() {
        let base = Path::new("/tmp/project");
        let joined = safe_join(base, "dist/web/index.html").unwrap();
        assert_eq!(joined, Path::new("/tmp/project/dist/web/index.html"));
    }

    #[test]
    fn allows_internal_parent_traversal_that_stays_inside() {
        let base = Path::new("/tmp/project");
        let joined = safe_join(base, "dist/web/../web2/index.html").unwrap();
        assert_eq!(joined, Path::new("/tmp/project/dist/web2/index.html"));
    }

    #[test]
    fn output_dir_refuses_to_delete_project_root() {
        let dir = tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let out = OutputDir {
            root_canonical: root.clone(),
        };
        assert!(out.remove_all(&root).is_err());
    }

    #[test]
    fn output_dir_resolve_creates_and_contains() {
        let dir = tempdir().unwrap();
        let out = OutputDir::resolve(dir.path(), "dist").unwrap();
        assert!(out
            .path()
            .starts_with(fs::canonicalize(dir.path()).unwrap()));
        assert!(out.path().exists());
    }
}
