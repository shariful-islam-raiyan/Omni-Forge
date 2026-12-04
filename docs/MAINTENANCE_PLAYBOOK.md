# Maintenance playbook

Practical, task-oriented instructions for keeping OmniForge healthy
over time, written for whoever is maintaining this repository — whether
or not that's the original creator. For a one-time orientation when
*first* taking over the project, read
[NEW_MAINTAINER_HANDOFF.md](NEW_MAINTAINER_HANDOFF.md) first; this
document is the ongoing reference you come back to.

## How to inspect project health

```sh
cargo build --workspace                                    # does it compile?
cargo test --workspace --no-fail-fast                       # full test suite, don't stop at first failure
cargo fmt --all -- --check                                  # formatting
cargo clippy --workspace --all-targets --all-features -- -D warnings  # lints, zero tolerance
bash scripts/verify.sh                                      # all of the above plus real example builds
```

Also periodically check:
- `cargo audit` (what CI's `dependency-audit` job runs) for known
  vulnerabilities in `Cargo.lock`.
- `rai doctor` to confirm your own machine's toolchains are still
  detected correctly after an OS/toolchain update.
- The `docs/roadmap.md` status table against the actual code — if a row
  says "Implemented" but the test behind it was deleted or is failing,
  that row is now a lie and must be corrected immediately, not left for
  "later."

## How to add and remove adapters safely

**Adding**: follow [ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md) (general
contract) or the more specific [ADDING_A_LANGUAGE.md](ADDING_A_LANGUAGE.md)/
[ADDING_A_PLATFORM.md](ADDING_A_PLATFORM.md)/
[ADDING_A_GAME_ENGINE.md](ADDING_A_GAME_ENGINE.md). Minimum bar before
merging: a passing conformance check, at least one real end-to-end test
against the real toolchain (gated behind an env var if the toolchain
isn't available in CI, per the `OMNIFORGE_RUN_ANDROID_E2E`/
`OMNIFORGE_RUN_BEVY_E2E` precedent), registration in
`crates/omni-cli/src/registry.rs`, and documentation in
`docs/cli-reference.md`/`README.md`/`docs/roadmap.md` (the first of
these is mechanically enforced by `doc_coverage.rs` for CLI surface,
but adapter capability tables are not — check by hand).

**Removing or deprecating an adapter**: announce it in `CHANGELOG.md`
with a concrete removal version (see [MIGRATIONS.md](MIGRATIONS.md)'s
deprecation policy), keep it working with a warning for at least one
MINOR release, and only remove the crate/registration/docs together in
one clearly-labeled commit, with a MAJOR version bump (removing a
working adapter is a breaking change).

## How to update dependencies

```sh
cargo update                 # within existing Cargo.toml constraints
cargo outdated                # if installed -- see what's actually behind
cargo audit                   # confirm no new or lingering advisories
cargo test --workspace --no-fail-fast   # re-verify nothing broke
```

Commit `Cargo.lock` alongside any `Cargo.toml` version-constraint
change — it's intentionally checked in (dependency pinning is part of
this project's documented security model, see `docs/security-model.md`).
A transitive dependency with an unmaintained-crate advisory but no
available fix (the project has had exactly this with `chrono` and
`unsafe-libyaml` historically) should be tracked openly in
`docs/security-model.md`, not silently ignored or hidden.

## How to update schemas

Read [MIGRATIONS.md](MIGRATIONS.md)'s full policy first. Short version:
an **additive** field (optional, sensible default) needs no version
bump — just update the relevant `specs/*.schema.json`, the Rust type in
`omni-core`, and the matching doc
(`project-format.md`/`component-specification.md`/etc.). A **breaking**
change needs a new schema version, coexisting with the old one, plus
everything [MIGRATIONS.md](MIGRATIONS.md#how-to-introduce-a-breaking-change-the-future-contract)
requires (pure migration function, opt-in execution, never destroying
the original, full test coverage).

## How to change CLI commands

Follow [ADDING_A_CLI_COMMAND.md](ADDING_A_CLI_COMMAND.md) for a new
command. For changing an *existing* one's behavior: if the change is
additive (a new optional flag with a sensible default), it's a MINOR
bump; if it changes or removes existing, documented behavior, it's
MAJOR (see [versioning.md](versioning.md#what-triggers-each-kind-of-change-concretely)).
Either way, `crates/omni-cli/tests/doc_coverage.rs` will fail the build
if a real subcommand stops being mentioned in `docs/cli-reference.md`
— don't try to work around that test, fix the documentation instead.

## How to update version metadata

Bump `[workspace.package].version` in the root `Cargo.toml` only — this
is the single source of truth
(`crates/omni-core/src/version.rs::FRAMEWORK_VERSION`). Never add a
second hardcoded version literal anywhere else in the codebase; if you
find one, that's a bug to fix, not a second source of truth to keep in
sync by hand.

## How to introduce migrations

See [MIGRATIONS.md](MIGRATIONS.md) in full — this is the one area of
the project explicitly documented as a *future contract*, not existing
code. Do not write a migration "just in case" before there's a real
schema change to migrate between; speculative migration code with
nothing real to exercise it against is exactly the kind of
documentation-driven-development this project avoids (see
`OMNIFORGE_REPOSITORY_AUDIT.md`'s framing).

## How to update tutorials and website navigation

- A tutorial's commands/flags/file paths drift when the CLI or a
  schema changes — grep `docs/tutorials/` for the changed command/flag
  name and update every match; there is currently no automated check
  for *stale-but-still-resolving* tutorial content (only
  `doc_links.rs`'s broken-*link* check), so this is a manual review
  step after any CLI-surface change.
- Adding a 41st tutorial: add the file under `docs/tutorials/`, add it
  to [`tutorials/README.md`](tutorials/README.md)'s numbered list, and
  to any relevant [`LEARNING_PATHS.md`](tutorials/LEARNING_PATHS.md)
  path — all three in the same commit.
- The documentation website's navigation lives in `mkdocs.yml` at the
  repository root (see [the website section below](#the-documentation-website)) —
  add the new page's path to the relevant `nav:` entry there too, or it
  will exist as a file but never appear in the site's sidebar.

## How to prepare releases

Full process: [RELEASE_PROCESS.md](RELEASE_PROCESS.md). Checklist:
[RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md).

## How to investigate failing CI

1. Identify which job failed: `test` (fmt/clippy/test/build across the
   OS matrix), `android` (the real, gated Android E2E build), or
   `dependency-audit` (`cargo audit`).
2. Reproduce locally first — almost everything in `test` is just
   `cargo fmt --check`/`cargo clippy`/`cargo test` run on your own
   machine; the OS matrix exists because some adapters have genuine,
   found-in-practice OS-specific bugs (see ADR 0012/0013/0015 for three
   real examples of exactly this), so a failure on one OS and not
   another is informative, not a flake to retry away.
3. If it's `dependency-audit` failing on a new advisory: see "How to
   update dependencies" above.
4. See [DEBUGGING_GUIDE.md](DEBUGGING_GUIDE.md) for reading `E-...`
   diagnostic output and inspecting build/test reports.

## How to handle security issues

Follow `SECURITY.md`'s private-reporting process — GitHub's Security
tab, never a public issue, for anything that looks like a real
vulnerability. See `docs/security-model.md` for the current threat
model and its honestly-documented gaps (no third-party adapter
sandboxing exists yet, because no third-party adapter exists yet to
sandbox).

## How to review third-party contributions

See [MAINTAINERS_GUIDE.md](MAINTAINERS_GUIDE.md) for the full review
checklist. The non-negotiable bar, repeated here because it's the one
rule that protects every other document in this project from rotting
into marketing copy: **a PR claiming a feature is "Implemented" must
include a passing test that exercises the real thing** — not a type
that compiles, not a manifest entry, a real subprocess/HTTP
request/compiled binary/browser interaction, matching whatever that
feature actually is.

## How to deprecate old features

Covered by [MIGRATIONS.md](MIGRATIONS.md#deprecation-policy) — announce
in `CHANGELOG.md` with a concrete removal version, keep the deprecated
path working with a warning for at least one MINOR release (the `omni`
→ `rai` rename is the real precedent to follow), then remove it in one
clearly-labeled, MAJOR-bumped commit.

## How to keep examples and documentation synchronized

- Every example under `examples/` should have an entry in
  [EXAMPLES.md](EXAMPLES.md) — adding a new example without updating
  that catalog is an incomplete contribution.
- If an example's behavior changes (a new flag, a changed file layout),
  grep `docs/tutorials/` and `docs/EXAMPLES.md` for references to it and
  update them in the same commit, not a follow-up.
- Run `cargo test -p omni-cli --test doc_links` after any documentation
  change — it catches a broken relative link or heading-anchor mismatch
  mechanically, across every file under `docs/` plus the root
  `README.md`.

## The documentation website

See the "Documentation website" section of
[NEW_MAINTAINER_HANDOFF.md](NEW_MAINTAINER_HANDOFF.md) for how to
preview, build, and deploy it. In short: `mkdocs serve` for a live local
preview, `mkdocs build` for a production build, and a GitHub Actions
workflow (if enabled in repository settings) for deployment to GitHub
Pages — the website's content is the same Markdown under `docs/`, not a
second copy. The site's navigation structure lives in `mkdocs.yml` at
the repository root.
