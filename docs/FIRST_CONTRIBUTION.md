# Your first contribution

A concrete, step-by-step walkthrough for opening your first pull
request against OmniForge — written for someone who has never
contributed to this repository (or maybe to any open-source project)
before.

## 1. Fork the repository on GitHub

Go to <https://github.com/shariful-islam-raiyan/Omni-Forge> and click
**Fork** (top right). This creates your own copy,
`https://github.com/<your-username>/Omni-Forge`, that you have full
write access to — you cannot push directly to
`shariful-islam-raiyan/Omni-Forge` itself unless you've been separately
added as a collaborator (see
[docs/PROJECT_GOVERNANCE.md](PROJECT_GOVERNANCE.md) for exactly what
that distinction means on GitHub).

## 2. Clone your fork and set up a dev environment

```sh
git clone https://github.com/<your-username>/Omni-Forge.git
cd Omni-Forge
git remote add upstream https://github.com/shariful-islam-raiyan/Omni-Forge.git
```

Follow [docs/DEVELOPMENT_SETUP.md](DEVELOPMENT_SETUP.md) to install the
Rust toolchain and whichever optional per-adapter toolchains your
change actually needs (most doc-only or core-engine changes need none
beyond Rust). Confirm the baseline works before changing anything:

```sh
cargo build --workspace
cargo test --workspace
```

## 3. Pick something small for your first change

Good first-contribution candidates, concretely:

- **A documentation fix.** Typos, a stale cross-reference, a command
  example that no longer matches `docs/cli-reference.md`. Low risk,
  genuinely useful, and a great way to learn the repository's layout.
- **A small, well-scoped gap already tracked in
  [docs/roadmap.md](roadmap.md).** For example, that file's CLI section
  notes `--json` output is "Present on `check` and `adapter list`; not
  yet on `build`/`doctor`" (marked **Partial**) — adding `--json` to one
  more command, with a test, is a realistically-sized first PR that
  doesn't require redesigning anything.
- **A missing or thin test for existing, already-working code.** Pick
  an adapter's test file under `crates/omni-cli/tests/` or a crate's own
  `src/` unit tests as a template (see
  [docs/TESTING_GUIDE.md](TESTING_GUIDE.md)) and extend coverage for a
  path you notice isn't exercised yet.

Avoid starting with something large (a new adapter, a new CLI command)
as your very first PR — not because you can't, but because a small PR
is faster to review and lets you learn this project's actual review bar
(see [docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md)) before
investing in something bigger.

## 4. Create a branch

```sh
git checkout -b fix/short-description-of-the-change
```

## 5. Make the change, and keep it honest

Read [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md)'s "Ground rules" before you
start: the core (`omni-core`, `omni-adapter-api`) must stay
language-neutral, and nothing gets called "Implemented" in this
project's own documentation without a passing test behind it. If your
change touches a status claim in `docs/roadmap.md` or the README,
update it honestly rather than leaving it stale.

## 6. Run the full local check before committing

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
bash scripts/verify.sh   # fmt + clippy + tests + end-to-end example builds
```

`scripts/verify.sh` builds and runs every shipped example it can on
your machine (it skips gracefully — with a printed reason — anything
whose toolchain isn't installed, e.g. Android or a JDK). This is the
same thing CI will run; catching a failure locally is faster than
waiting for a CI run to tell you.

## 7. Commit, push, and open the PR

```sh
git add <the files you actually changed>
git commit -m "Short, specific summary of what changed and why"
git push -u origin fix/short-description-of-the-change
```

Then open a pull request from your fork's branch against
`shariful-islam-raiyan/Omni-Forge`'s `main` branch on GitHub. Fill in
the PR template honestly — it asks you to confirm the commands above
actually ran, and check, not just check off, each box. See
[docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md) for what happens
next.

## 8. What happens after you open it

GitHub Actions runs this repository's real CI automatically on your PR
(see `.github/workflows/ci.yml`): a cross-platform `test` job
(formatting, Clippy, the full test suite, and building every shipped
example on Linux/Windows/macOS), a `browser-e2e` job (the real-browser
Playwright suite against `examples/hello-fullstack`), an `android` job
(a real Gradle build of `examples/hello-android`), and a
`dependency-audit` job (`cargo audit` against `Cargo.lock`). A
maintainer reviews the diff against this project's ground rules once
CI is green — see [docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md)
for the review process itself.

## Related reading

- [docs/DEVELOPMENT_SETUP.md](DEVELOPMENT_SETUP.md) — full environment setup.
- [docs/ISSUE_REPORTING.md](ISSUE_REPORTING.md) — if you're reporting a
  problem instead of fixing one.
- [docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md) — review and merge process.
- [docs/DEVELOPER_GUIDE.md](DEVELOPER_GUIDE.md) — the fuller architecture tour.
