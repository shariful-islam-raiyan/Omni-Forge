# Contributing to OmniForge

Thanks for your interest in contributing. OmniForge is a young,
language-neutral build-orchestration project — issues, bug reports, and
pull requests are welcome via
[GitHub Issues](https://github.com/shariful-islam-raiyan/Omni-Forge/issues)
and [Pull Requests](https://github.com/shariful-islam-raiyan/Omni-Forge/pulls).

## Development setup

Clone the repository (not `cargo install` — that's for *using* the CLI; see
[README.md](README.md#installation) for that) and build from source:

```sh
git clone https://github.com/shariful-islam-raiyan/Omni-Forge.git
cd Omni-Forge
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
bash scripts/verify.sh   # fmt + clippy + tests + end-to-end example builds
```

Requires a stable Rust toolchain (see `rust-toolchain.toml`) and, for the
`backend` target and its tests, a Python 3 interpreter on `PATH`
(`python3`/`python`/the Windows `py` launcher) — run `rai doctor` to check.

The optional, additive real-browser suite (`integration-tests/browser/`)
needs Node.js 18+ and is not required for most contributions — see
[its README](integration-tests/browser/README.md) if you're touching
`rai dev` or the full-stack example.

## Ground rules

- The core (`omni-core`, `omni-adapter-api`) must stay language-neutral: no
  parsing of JavaScript/Python/Dart/Rust/COBOL source for ordinary
  orchestration. Language-specific logic belongs in an adapter crate.
- Every new capability must be reflected honestly in `docs/roadmap.md`
  (Implemented / Partial / Planned / Blocked) — do not mark something
  implemented until it has a passing test.
- Adapters declare capabilities explicitly (`crates/omni-adapter-api`); the
  core must check capabilities before dispatching an operation, never assume.
- New adapters should pass the conformance suite in
  `crates/omni-adapter-api/src/conformance.rs`.
- Do not add dependencies without a clear need; prefer the standard library.

## Commit style

Small, focused commits. Describe *why*, not just *what*. One logical
change per pull request — if a feature is large, split it into
independently reviewable/testable pull requests rather than one giant
diff.

## Where to go deeper

This file stays short on purpose. For more detail:

- First time contributing? [docs/FIRST_CONTRIBUTION.md](docs/FIRST_CONTRIBUTION.md)
  walks a literal first pull request end to end.
- Full environment setup (every optional per-adapter toolchain):
  [docs/DEVELOPMENT_SETUP.md](docs/DEVELOPMENT_SETUP.md).
- Architecture, crate responsibilities, and where things live:
  [docs/DEVELOPER_GUIDE.md](docs/DEVELOPER_GUIDE.md).
- Filing a bug or feature request well: [docs/ISSUE_REPORTING.md](docs/ISSUE_REPORTING.md).
- What happens after you open a PR (CI, review, merge):
  [docs/PULL_REQUEST_GUIDE.md](docs/PULL_REQUEST_GUIDE.md).
- Adding a new language adapter, platform, game engine, CLI command, or
  core feature: [docs/ADDING_A_LANGUAGE.md](docs/ADDING_A_LANGUAGE.md),
  [docs/ADDING_AN_ADAPTER.md](docs/ADDING_AN_ADAPTER.md),
  [docs/ADDING_A_PLATFORM.md](docs/ADDING_A_PLATFORM.md),
  [docs/ADDING_A_GAME_ENGINE.md](docs/ADDING_A_GAME_ENGINE.md),
  [docs/ADDING_A_CLI_COMMAND.md](docs/ADDING_A_CLI_COMMAND.md),
  [docs/ADDING_A_CORE_FEATURE.md](docs/ADDING_A_CORE_FEATURE.md).
- How this project is governed, and GitHub's real permission model for
  contributors without write access: [docs/PROJECT_GOVERNANCE.md](docs/PROJECT_GOVERNANCE.md).

## Reporting issues / asking questions

Open a [GitHub Issue](https://github.com/shariful-islam-raiyan/Omni-Forge/issues) —
see [docs/ISSUE_REPORTING.md](docs/ISSUE_REPORTING.md) for how to write one
that's easy to act on. For security vulnerabilities, see
[SECURITY.md](SECURITY.md) instead of a public issue. For general
"where do I get help" questions, see [SUPPORT.md](SUPPORT.md).
