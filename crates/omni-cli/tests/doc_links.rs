//! Catches the same class of regression `doc_coverage.rs` catches for CLI
//! subcommands, applied to documentation cross-links instead: a relative
//! Markdown link (or image) pointing at a file that was renamed, moved,
//! or never existed, or an `#anchor` that doesn't match any real heading
//! in the target file. Scope is every `*.md` file under `docs/` plus the
//! root `README.md` -- the surface this session's `COMPARISON.md`/
//! `WHEN_TO_USE_OMNIFORGE.md`/`BENEFITS.md` link into and are linked from.
//! It does not walk the repository's many root-level historical status
//! reports (`OMNIFORGE_*_REPORT.md` etc.) -- those are explicitly
//! superseded, dated snapshots, not living documentation.
//!
//! The anchor check approximates GitHub's own heading-slug algorithm
//! (lowercase, strip backticks/punctuation, map each remaining
//! whitespace character to its own hyphen without collapsing runs,
//! de-duplicate repeated headings with `-1`/`-2`/...).
//! It is not a byte-for-byte reimplementation of GitHub's slugger, but it
//! was checked against several real anchors already in this repository's
//! docs (e.g. `` `rai game init|validate|...` `` headings) before being
//! trusted here.
//!
//! Three narrower, structural checks live alongside the link sweep:
//! every tutorial file under `docs/tutorials/` must be listed in its own
//! index (`docs/tutorials/README.md`), every real directory under
//! `examples/` must be covered by `docs/EXAMPLES.md`, and every
//! workspace crate must inherit its version from the workspace rather
//! than hardcoding one. All three run as part of the normal
//! `cargo test --workspace` invocation CI already runs -- no separate
//! CI step was needed.

use std::collections::HashMap;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// All Markdown files this test holds to a working-links standard.
fn markdown_files() -> Vec<PathBuf> {
    let root = repo_root();
    let mut files = vec![root.join("README.md")];
    for entry in walkdir::WalkDir::new(root.join("docs"))
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("md") {
            files.push(path.to_path_buf());
        }
    }
    files
}

/// One `[text](target)` or `![alt](target)` reference, with the 1-based
/// source line it was found on (for a readable failure message).
struct LinkRef {
    line: usize,
    target: String,
}

/// Extracts link targets from Markdown source, skipping fenced code
/// blocks (a shell example showing literal `](` text isn't a doc link).
fn extract_links(content: &str) -> Vec<LinkRef> {
    let mut links = Vec::new();
    let mut in_fence = false;
    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let bytes = line.as_bytes();
        let mut i = 0;
        while i + 1 < bytes.len() {
            if bytes[i] == b']' && bytes[i + 1] == b'(' {
                let start = i + 2;
                if let Some(rel_end) = line[start..].find(')') {
                    let target = &line[start..start + rel_end];
                    links.push(LinkRef {
                        line: idx + 1,
                        target: target.to_string(),
                    });
                    i = start + rel_end;
                    continue;
                }
            }
            i += 1;
        }
    }
    links
}

/// Every ATX heading's raw text (without the leading `#`s), in document
/// order, used both to build the slug table and to resolve same-file
/// anchors.
fn headings(content: &str) -> Vec<String> {
    content
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim_start();
            if !trimmed.starts_with('#') {
                return None;
            }
            let hashes = trimmed.chars().take_while(|&c| c == '#').count();
            if hashes == 0 || hashes > 6 {
                return None;
            }
            let rest = trimmed[hashes..].trim();
            if rest.is_empty() {
                None
            } else {
                Some(rest.to_string())
            }
        })
        .collect()
}

/// Approximates GitHub's heading-slug algorithm: strip backticks, drop
/// ASCII punctuation (keeping word characters, spaces, and hyphens),
/// lowercase, then map each remaining whitespace character to its own
/// hyphen. Deliberately does **not** collapse multiple consecutive
/// hyphens -- GitHub doesn't either, which is why a heading like
/// "A / B" (where removing `/` leaves two adjacent spaces) really does
/// slug to `a--b`, not `a-b`; several pre-existing links in this
/// repository (e.g. `#explicitly-unsupported--planned`) depend on that.
fn slugify(heading: &str) -> String {
    let without_code_markers = heading.replace('`', "");
    let filtered: String = without_code_markers
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_' || c.is_whitespace())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    filtered
        .trim()
        .chars()
        .map(|c| if c.is_whitespace() { '-' } else { c })
        .collect()
}

/// Every real anchor reachable in one file: each heading's slug, with
/// GitHub's de-duplication (`foo`, `foo-1`, `foo-2`, ...) for repeats.
fn anchors_for(content: &str) -> Vec<String> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    headings(content)
        .into_iter()
        .map(|h| {
            let base = slugify(&h);
            let n = counts.entry(base.clone()).or_insert(0);
            let slug = if *n == 0 {
                base.clone()
            } else {
                format!("{base}-{n}")
            };
            *n += 1;
            slug
        })
        .collect()
}

fn is_external(target: &str) -> bool {
    target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
        || target.starts_with("data:")
}

/// The one GitHub repo this documentation actually lives in and links
/// back to for root-level files MkDocs' `docs_dir` scope can't serve as
/// site pages (see `mkdocs.yml`'s own top comment) -- kept here as a
/// literal, matching `mkdocs.yml`'s `repo_url`/`repo_name`, rather than
/// derived from `git remote` so this test has no network/git dependency.
const GITHUB_REPO_PREFIX: &str = "https://github.com/shariful-islam-raiyan/Omni-Forge";

/// A `blob`/`tree` URL into this exact repository, resolved to a real
/// local path -- lets the broken-link sweep below validate a GitHub URL
/// exactly as strictly as a relative link, instead of treating every
/// `https://` target as unchecked just because it's "external". Returns
/// `None` for anything that isn't a recognizable file/directory
/// reference into this repo (`.git` clone URLs, `/issues/new?...`,
/// `/security/advisories/new`, etc.) -- those are genuinely unchecked,
/// not silently assumed correct.
enum GithubTarget {
    File(String),
    Dir(String),
}

fn parse_github_repo_link(url: &str) -> Option<GithubTarget> {
    let rest = url.strip_prefix(GITHUB_REPO_PREFIX)?;
    if rest.is_empty() {
        // Bare repo-root URL (e.g. the GitHub homepage, which renders
        // the root README.md directly) -- anchors here mean "a heading
        // in README.md".
        return Some(GithubTarget::File("README.md".to_string()));
    }
    if let Some(path) = rest.strip_prefix("/blob/main/") {
        return Some(GithubTarget::File(path.to_string()));
    }
    if let Some(path) = rest.strip_prefix("/tree/main/") {
        return Some(GithubTarget::Dir(path.to_string()));
    }
    None
}

#[test]
fn every_relative_doc_link_resolves() {
    let files = markdown_files();
    assert!(
        files.len() > 1,
        "expected to find README.md plus docs/*.md files"
    );

    let mut anchor_cache: HashMap<PathBuf, Vec<String>> = HashMap::new();
    let mut failures = Vec::new();

    for file in &files {
        let content = std::fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
        anchor_cache
            .entry(file.clone())
            .or_insert_with(|| anchors_for(&content));

        for link in extract_links(&content) {
            let target = link.target.trim();
            if target.is_empty() {
                continue;
            }

            let (path_part, anchor_part) = match target.split_once('#') {
                Some((p, a)) => (p, Some(a)),
                None => (target, None),
            };

            let resolved_file = if let Some(github_target) = parse_github_repo_link(path_part) {
                // A github.com/.../blob or /tree URL into this exact
                // repo -- validated against the real local filesystem,
                // not waved through just because it has a scheme.
                let repo = repo_root();
                match github_target {
                    GithubTarget::File(p) => {
                        let candidate = repo.join(&p);
                        if !candidate.is_file() {
                            failures.push(format!(
                                "{}:{}: GitHub link '{}' points at '{}', which is not a real \
                                 file in this repository",
                                file.display(),
                                link.line,
                                target,
                                p
                            ));
                            continue;
                        }
                        candidate
                    }
                    GithubTarget::Dir(p) => {
                        let candidate = repo.join(&p);
                        if !candidate.is_dir() {
                            failures.push(format!(
                                "{}:{}: GitHub tree link '{}' points at '{}', which is not a \
                                 real directory in this repository",
                                file.display(),
                                link.line,
                                target,
                                p
                            ));
                            continue;
                        }
                        candidate
                    }
                }
            } else if is_external(target) {
                // Genuinely external, or a GitHub URL that isn't a
                // recognizable file/dir reference (a `.git` clone URL,
                // `/issues/new?...`, `/security/advisories/new`, etc.)
                // -- nothing local to check this against.
                continue;
            } else if path_part.is_empty() {
                file.clone()
            } else {
                let joined = file.parent().unwrap().join(path_part);
                match joined.canonicalize() {
                    Ok(p) => p,
                    Err(_) => {
                        failures.push(format!(
                            "{}:{}: link target '{}' does not resolve to a real file/directory",
                            file.display(),
                            link.line,
                            target
                        ));
                        continue;
                    }
                }
            };

            if let Some(anchor) = anchor_part {
                if anchor.is_empty() {
                    continue;
                }
                let is_markdown = resolved_file.extension().and_then(|e| e.to_str()) == Some("md");
                if !is_markdown || !resolved_file.is_file() {
                    // Anchors into non-Markdown targets (or directories)
                    // aren't checked -- there's no heading structure to
                    // validate against.
                    continue;
                }
                let anchors = anchor_cache
                    .entry(resolved_file.clone())
                    .or_insert_with(|| {
                        let target_content = std::fs::read_to_string(&resolved_file)
                            .unwrap_or_else(|e| {
                                panic!("failed to read {}: {e}", resolved_file.display())
                            });
                        anchors_for(&target_content)
                    });
                if !anchors.iter().any(|a| a == anchor) {
                    failures.push(format!(
                        "{}:{}: anchor '#{}' not found among headings in {} (nearest slugs: {:?})",
                        file.display(),
                        link.line,
                        anchor,
                        resolved_file.display(),
                        anchors.iter().take(5).collect::<Vec<_>>()
                    ));
                }
            }
        }
    }

    assert!(
        failures.is_empty(),
        "broken internal documentation link(s):\n{}",
        failures.join("\n")
    );
}

/// Narrower regression guard for exactly the three new comparison/benefits
/// docs this test was introduced alongside -- fails loudly (distinctly
/// from the broader sweep above) if any of them is ever deleted or moved
/// without updating the links pointing at it.
#[test]
fn comparison_and_benefits_docs_exist() {
    let root = repo_root();
    for path in [
        "docs/COMPARISON.md",
        "docs/WHEN_TO_USE_OMNIFORGE.md",
        "docs/BENEFITS.md",
    ] {
        assert!(
            root.join(path).is_file(),
            "{path} is expected to exist as part of the comparison/benefits documentation set"
        );
    }
}

/// Every numbered tutorial file under `docs/tutorials/` must be
/// referenced by filename somewhere in the tutorial index
/// (`docs/tutorials/README.md`). Catches the exact mistake of adding a
/// 41st tutorial file without adding it to the index a newcomer actually
/// reads -- mirrors `doc_coverage.rs`'s "walk the real structure, don't
/// trust a hand-maintained list" philosophy, applied to the tutorial
/// library instead of the CLI command tree.
#[test]
fn every_tutorial_file_is_listed_in_the_tutorial_index() {
    let root = repo_root();
    let tutorials_dir = root.join("docs/tutorials");
    let index_path = tutorials_dir.join("README.md");
    let index = std::fs::read_to_string(&index_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", index_path.display()));

    let mut missing = Vec::new();
    for entry in walkdir::WalkDir::new(&tutorials_dir)
        .max_depth(1)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // The index and the learning-paths doc don't list themselves.
        if name == "README.md" || name == "LEARNING_PATHS.md" {
            continue;
        }
        if !index.contains(name) {
            missing.push(name.to_string());
        }
    }

    assert!(
        missing.is_empty(),
        "tutorial file(s) exist under docs/tutorials/ but are not referenced by filename in \
         docs/tutorials/README.md -- add them to the index: {missing:?}"
    );
}

/// Every directory under `examples/` must be covered by `docs/EXAMPLES.md`
/// (by name), and every example path `docs/EXAMPLES.md` cites under its
/// "Source" links must actually exist. Keeps the example catalog honest
/// in both directions: no example silently missing from the catalog, and
/// no catalog entry describing an example that was removed or renamed.
#[test]
fn example_catalog_matches_real_example_directories() {
    let root = repo_root();
    let examples_dir = root.join("examples");
    let catalog_path = root.join("docs/EXAMPLES.md");
    let catalog = std::fs::read_to_string(&catalog_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", catalog_path.display()));

    let mut missing_from_catalog = Vec::new();
    for entry in std::fs::read_dir(&examples_dir)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", examples_dir.display()))
        .filter_map(Result::ok)
    {
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !catalog.contains(&name) {
            missing_from_catalog.push(name);
        }
    }

    assert!(
        missing_from_catalog.is_empty(),
        "example directory/directories exist under examples/ but are not mentioned anywhere in \
         docs/EXAMPLES.md -- add a catalog entry: {missing_from_catalog:?}"
    );
}

/// Version-consistency guard: every workspace crate must declare
/// `version.workspace = true` rather than its own hardcoded version
/// literal, so `[workspace.package].version` in the root `Cargo.toml`
/// stays the single source of truth documented in
/// `crates/omni-core/src/version.rs` and `docs/versioning.md`. A crate
/// that silently reverts to a hardcoded `version = "..."` would let that
/// crate's reported version drift from the framework version without
/// any other test catching it.
#[test]
fn every_workspace_crate_inherits_its_version_from_the_workspace() {
    let root = repo_root();
    let crates_dir = root.join("crates");
    let mut offenders = Vec::new();
    let mut manifests_checked = 0u32;

    for entry in std::fs::read_dir(&crates_dir)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", crates_dir.display()))
        .filter_map(Result::ok)
    {
        let manifest = entry.path().join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        manifests_checked += 1;
        let content = std::fs::read_to_string(&manifest)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", manifest.display()));
        let declares_workspace_version = content
            .lines()
            .any(|l| l.trim() == "version.workspace = true");
        if !declares_workspace_version {
            offenders.push(manifest.display().to_string());
        }
    }

    assert!(
        manifests_checked >= 5,
        "expected to find several crate manifests under crates/, found {manifests_checked} -- \
         the scan path is probably wrong"
    );
    assert!(
        offenders.is_empty(),
        "crate manifest(s) do not inherit version.workspace = true, risking a version that \
         drifts from the single source of truth in the root Cargo.toml: {offenders:?}"
    );
}
