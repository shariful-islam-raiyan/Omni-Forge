# Release checklist

Copy-paste checklist for cutting a real OmniForge release. Each item
links back to the detailed explanation in
[RELEASE_PROCESS.md](RELEASE_PROCESS.md) — read that first if this is
your first time running this.

## Before tagging

- [ ] Reviewed `CHANGELOG.md`'s "Unreleased" entries against what's
      actually merged to `main` — nothing claimed that isn't real
      ([RELEASE_PROCESS.md §1](RELEASE_PROCESS.md#1-feature-freeze-and-scope-review))
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets --all-features -- -D warnings` passes
- [ ] `cargo test --workspace --no-fail-fast` passes, 0 failed
- [ ] `bash scripts/verify.sh` passes
- [ ] CI is green on the `main` commit being released (`test`, `android`,
      `dependency-audit` jobs)
      ([RELEASE_PROCESS.md §2](RELEASE_PROCESS.md#2-tests-and-quality-gates))
- [ ] Decided the correct MAJOR/MINOR/PATCH bump per
      [versioning.md](versioning.md#what-triggers-each-kind-of-change-concretely)
- [ ] Bumped `[workspace.package].version` in root `Cargo.toml`; ran
      `cargo build --workspace` once to refresh `Cargo.lock`
      ([RELEASE_PROCESS.md §3](RELEASE_PROCESS.md#3-version-update))
- [ ] Converted the relevant `CHANGELOG.md` "Unreleased" section into a
      dated, versioned entry
      ([RELEASE_PROCESS.md §4](RELEASE_PROCESS.md#4-changelog-preparation))
- [ ] Reviewed whether any `specs/*.schema.json` document,
      `CURRENT_PROJECT_SCHEMA_VERSION`, or any `adapters/*/adapter.yaml`
      `version:` needs to bump this release
      ([RELEASE_PROCESS.md §5](RELEASE_PROCESS.md#5-schema-and-adapter-compatibility-review))
- [ ] `README.md`'s status table/CLI reference and `docs/roadmap.md`
      reflect the real current state
      ([RELEASE_PROCESS.md §6](RELEASE_PROCESS.md#6-documentation-updates))
- [ ] Built and smoke-tested the real release binary locally
      (`cargo build --release -p omni-cli`, then `rai --version`/
      `rai doctor`)
      ([RELEASE_PROCESS.md §7](RELEASE_PROCESS.md#7-build-verification))

## Tagging and publishing

- [ ] Created an annotated tag: `git tag -a vX.Y.Z -m "vX.Y.Z"`
- [ ] Pushed the tag: `git push origin vX.Y.Z`
      ([RELEASE_PROCESS.md §8](RELEASE_PROCESS.md#8-git-tag-creation))
- [ ] Confirmed the `Release` GitHub Actions workflow ran and both the
      `build` (all three OS targets) and `publish` jobs succeeded
- [ ] Reviewed the auto-generated GitHub Release notes against
      `CHANGELOG.md` and edited them if needed
      ([RELEASE_PROCESS.md §9](RELEASE_PROCESS.md#9-github-release-creation))

## After publishing

- [ ] Downloaded each platform's archive from the real GitHub Release
      page
- [ ] Verified its SHA-256 against the published `SHA256SUMS.txt`
- [ ] Extracted and ran `rai --version` from the downloaded archive;
      confirmed it reports the tagged version
      ([RELEASE_PROCESS.md §10–11](RELEASE_PROCESS.md#10-release-assets-and-checksums))
- [ ] Only now — after a real, personally-verified download — updated
      any documentation that claims prebuilt binaries are available

## If something goes wrong

- [ ] Release workflow failed before publishing → nothing public to roll
      back; fix and re-tag, or delete the bad tag first
      (`git push --delete origin vX.Y.Z && git tag -d vX.Y.Z`)
- [ ] A published release has a critical bug → cut a new PATCH release
      immediately; do not delete the broken release, edit its notes to
      point forward
      ([RELEASE_PROCESS.md §12](RELEASE_PROCESS.md#12-rollback-and-hotfix-process))
