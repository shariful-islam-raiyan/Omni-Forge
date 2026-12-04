# Release process

This describes how to cut an actual OmniForge release, grounded in the
real `.github/workflows/release.yml` and `.github/workflows/ci.yml`
that exist in this repository today. For the day-of-release checklist
in copy-paste form, see [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md).
For what each version number *means*, see
[versioning.md](versioning.md) and [COMPATIBILITY.md](COMPATIBILITY.md).

**Current real status, stated plainly**: `.github/workflows/release.yml`
exists and its build/package/checksum logic has been validated by
running the equivalent commands by hand against a real
`cargo build --release` on this project's own development machine — but
the workflow itself has **not** yet been exercised as a real GitHub
Actions run, and **no tag has ever been pushed**, so no OmniForge
release has actually been published. Do not treat anything below as
"already done" — it is the documented process for when a maintainer
actually runs it.

## 1. Feature freeze and scope review

Before starting a release, the maintainer decides what's in scope:
review open, merged-but-unreleased changes since the last release (or
since the beginning, for the first one) against `CHANGELOG.md`'s
"Unreleased" entries. Confirm nothing half-finished is being implied as
complete — this project's own convention (see README.md's "Honest
status over impressive claims") means a release should not claim a
feature is "Implemented" unless it has a passing test backing it.

## 2. Tests and quality gates

Run the full local verification before touching any version numbers:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --no-fail-fast
bash scripts/verify.sh
```

Also confirm CI is green on `main` for the commit you intend to release
— `.github/workflows/ci.yml`'s `test` job (fmt/clippy/test/build across
the OS matrix), `android` job (the real, gated Android E2E build), and
`dependency-audit` job (real `cargo audit` against the committed
`Cargo.lock`) should all be passing, not just the fast ones.

## 3. Version update

Bump `[workspace.package].version` in the root `Cargo.toml` — this is
the **single source of truth** for the framework version
(`crates/omni-core/src/version.rs::FRAMEWORK_VERSION` reads it via
`env!("CARGO_PKG_VERSION")`, never a second hardcoded literal anywhere
else). Decide MAJOR/MINOR/PATCH per
[versioning.md's bump table](versioning.md#what-triggers-each-kind-of-change-concretely).
Run `cargo build --workspace` once after bumping to confirm `Cargo.lock`
picks up the new version consistently across every workspace crate
(they all share `version.workspace = true`).

## 4. Changelog preparation

Convert `CHANGELOG.md`'s relevant "Unreleased" entries into a dated,
versioned section (e.g. `## 0.3.0 — 2026-12-10`). Each entry should
already explain *why*, not just *what* — keep that convention. Do not
backfill entries for work that wasn't actually done this release.

## 5. Schema and adapter compatibility review

- Confirm every schema document's `schema:` tag is still what it claims
  to be (`specs/*.schema.json`) — if this release introduces a genuinely
  breaking change to any of them, it must carry a new schema version
  per [MIGRATIONS.md](MIGRATIONS.md)'s policy, not a silent in-place
  edit.
- Confirm `CURRENT_PROJECT_SCHEMA_VERSION`
  (`crates/omni-core/src/spec/project_lock.rs`) still matches reality —
  bump it only if `omni.yaml`'s own schema genuinely became
  incompatible with older projects this release.
- Check whether any adapter's own `version:` field
  (`adapters/*/adapter.yaml`) should bump — this affects the build
  cache key (see [caching.md](caching.md)) but nothing else today; bump
  it if that adapter's behavior changed in a way that should invalidate
  existing cached output.

## 6. Documentation updates

- `README.md`'s "Current implementation status" table and CLI command
  reference stay in sync with reality — the automated
  `crates/omni-cli/tests/doc_coverage.rs` test already guards against a
  real subcommand going undocumented; run the full test suite (step 2)
  to confirm it still passes.
- `docs/roadmap.md` reflects anything that moved from Planned/Blocked to
  Implemented this release.
- `docs/tutorials/` and the developer guides get a quick pass if this
  release changed a command, flag, or file layout they describe —
  `crates/omni-cli/tests/doc_links.rs` catches a broken cross-link, but
  not a *stale but still-resolving* one; that still needs a human read.

## 7. Build verification

Build the real release binaries locally before trusting CI to do it for
the first time:

```sh
cargo build --release -p omni-cli
./target/release/rai --version    # confirm it reports the new version
./target/release/rai doctor
```

## 8. Git tag creation

```sh
git tag -a v0.3.0 -m "v0.3.0"
git push origin v0.3.0
```

Pushing a `v*.*.*` tag is exactly what triggers
`.github/workflows/release.yml`'s `on.push.tags` condition — this is the
real, only trigger for a publish (besides a manual `workflow_dispatch`
dry run, which builds and checksums everything but **never** publishes,
per the `publish` job's `if: github.ref_type == 'tag'` guard).

## 9. GitHub release creation

On a real tag push, the `build` job compiles `rai`/`omni` in release
mode for Windows (`x86_64-pc-windows-msvc`), Linux
(`x86_64-unknown-linux-gnu`), and macOS
(`aarch64-apple-darwin`) — three targets, not more — packages each into
an archive (`.zip` on Windows, `.tar.gz` elsewhere) alongside `LICENSE`
and `README.md`, and the `publish` job (which only runs on a real tag,
`permissions: contents: write`) downloads all three archives and
creates the GitHub Release via `softprops/action-gh-release@v2`, with
`generate_release_notes: true` auto-drafting notes from merged PRs —
review and edit those generated notes against `CHANGELOG.md` before
considering the release description final.

## 10. Release assets and checksums

Each archive gets a SHA-256 checksum file next to it
(`shasum -a 256` on Unix runners, `Get-FileHash -Algorithm SHA256` on
Windows), and the `publish` job concatenates all of them into one
`SHA256SUMS.txt` uploaded alongside the archives. **Only assets that are
actually produced by this real workflow should ever be called a release
asset** — do not hand-upload anything else to a GitHub Release.

## 11. Post-release verification

After the workflow finishes:

1. Download each platform's archive from the real GitHub Release page.
2. Verify its checksum against `SHA256SUMS.txt`:
   ```sh
   sha256sum -c SHA256SUMS.txt   # Linux/macOS
   ```
   (or compare `Get-FileHash`'s output manually on Windows).
3. Extract and run `rai --version` from the downloaded archive — confirm
   it reports the tagged version, not a dry-run `-dryrun` suffix.
4. Only once this has actually been done should the release be
   announced or linked from documentation as available — do not update
   `README.md`'s "Prebuilt binaries" section to claim a release exists
   until you have personally verified a downloaded artifact runs.

## 12. Rollback and hotfix process

- **If the release workflow itself fails** (build error, upload
  failure): nothing has been published (the `publish` job only runs
  after `build` succeeds for the triggering tag), so there's nothing to
  roll back — fix the issue, and either push a corrected tag with the
  next patch number, or delete the failed tag (`git push --delete
  origin vX.Y.Z` plus `git tag -d vX.Y.Z` locally) and re-tag once fixed.
  Never reuse a tag name for different content.
- **If a real, published release has a critical bug**: do not delete
  the GitHub Release (it may already be depended on) — cut a new PATCH
  release with the fix as soon as possible, and mark the broken release
  as such in its own GitHub Release notes (GitHub supports editing
  release notes after publishing) pointing forward to the fixed version.
- **Hotfix branching**: for a fix that can't wait for the next planned
  release, branch from the tagged commit (`git checkout -b
  hotfix/vX.Y.Z+1 vX.Y.Z`), apply the minimal fix, tag, and release
  per steps 8–11 above — don't require the hotfix to carry unrelated
  work that accumulated on `main` since the tag.
