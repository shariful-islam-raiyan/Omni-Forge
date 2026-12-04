# Pull request guide

How a pull request against OmniForge is actually reviewed and merged —
grounded in the real PR template and the real CI workflow, not a
generic description.

## The PR template

Every new PR starts from `.github/pull_request_template.md`, which asks
for:

- **What this changes and why** — a short description. "Why" matters
  more than "what" here; the diff already shows what changed.
- **A checklist** you should genuinely run, not just check off:
  `cargo build --workspace`, `cargo test --workspace` (with new/changed
  tests actually failing without your change — i.e. you confirmed the
  test would catch a regression), `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets --all-features -- -D
  warnings`, `bash scripts/verify.sh` (or the Windows-equivalent manual
  run of the same checks), whether `docs/roadmap.md` needs updating
  because this change affects a feature's status, whether
  `CHANGELOG.md` needs an entry, and a confirmation that no secrets,
  credentials, or local-machine paths were accidentally committed.
- **Related issue(s)** — link with `Closes #123` if this resolves a
  filed issue.

## What CI actually checks

Pushing or opening a PR against `main` runs `.github/workflows/ci.yml`,
which has four real jobs:

| Job | What it does |
|---|---|
| `test` | Formatting (`cargo fmt --check`), Clippy (`-D warnings`), the full `cargo test --workspace` suite, and building every shipped example it can — on a Linux/Windows/macOS matrix. |
| `browser-e2e` | The real-browser Playwright suite against a real, running `examples/hello-fullstack` `rai dev` process. Separate from the main gate on purpose, so a Node/Playwright-side issue never blocks the core Rust gate. |
| `android` | A real Gradle build of `examples/hello-android`, producing and verifying a real debug APK. |
| `dependency-audit` | `cargo audit` against the committed `Cargo.lock`, catching known-vulnerable or newly-flagged dependencies. |

All four need to pass before a maintainer merges. If a job fails, the
logs tell you exactly which check failed — fix that, push again, CI
re-runs automatically.

## The real review bar

This isn't a generic "looks good to me" review. From
[CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md)'s ground rules, a reviewer is
specifically checking:

- **The core stays language-neutral.** If your change adds any
  parsing of JavaScript/Python/Dart/Rust/COBOL (or any other target
  language) source to `omni-core` or `omni-adapter-api` for ordinary
  orchestration, that's a request to move it into an adapter crate
  instead, not a core change.
- **"Implemented" requires a passing test.** A new capability
  documented as working without a test exercising the real thing (a
  real subprocess, a real HTTP request, a real compiled binary — not a
  mock) will be asked to either get one or have its documented status
  corrected to Partial/Planned.
- **New adapters pass the conformance suite**
  (`crates/omni-adapter-api/src/conformance.rs`) — this is checked
  mechanically, not just by inspection.
- **No unnecessary new dependencies.** Prefer the standard library;
  justify anything new.
- **Documentation stays in sync.** If your change affects a status
  claim in `docs/roadmap.md`, the README's tables, or
  `docs/cli-reference.md` (a new CLI subcommand is mechanically checked
  by `crates/omni-cli/tests/doc_coverage.rs` — an undocumented
  subcommand fails that test), update it in the same PR.

## PR size

[CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md)'s "Commit style" section already
states the expectation plainly: small, focused commits, one logical
change per pull request. If what you're building is genuinely large (a
new adapter, a new platform), split it into independently
reviewable/testable PRs rather than one giant diff — a PR that adds
toolchain detection, then a second that adds the real build/compile
path with its own tests, then a third that adds the worked example and
documentation, is easier to review correctly than one PR doing all
three at once.

## Related reading

- [docs/FIRST_CONTRIBUTION.md](FIRST_CONTRIBUTION.md) — if this is your first PR here.
- [docs/TESTING_GUIDE.md](TESTING_GUIDE.md) — how to write the tests this review bar expects.
- [docs/MAINTAINERS_GUIDE.md](MAINTAINERS_GUIDE.md) — the same process, from the reviewer's side.
