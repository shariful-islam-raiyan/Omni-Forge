# Contribution workflow

Step-by-step mechanics of getting a change from your machine into
OmniForge's `main` branch, and an honest explanation of what GitHub
permissions actually control along the way. See
[CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md) for the short version and the
project's ground rules; this document is the longer walkthrough.

## GitHub permissions, stated plainly

This matters more than it might seem, because it's easy to assume
reading a document grants you something it can't:

- **The repository is public.** Anyone can read it, clone it, and fork
  it — no permission needed for that.
- **You do not have write access to this repository by default.**
  Unless you've been explicitly added as a collaborator or belong to an
  organization with access, you cannot push a branch directly to
  `shariful-islam-raiyan/Omni-Forge`.
- **The way to contribute without write access is: fork, then pull
  request.** This is not a workaround — it's the standard GitHub
  open-source contribution model, and it's what the steps below walk
  through.
- **No documentation file — not this one, not any other — can grant you
  GitHub write access.** Permissions are a GitHub repository setting,
  configured by whoever has admin rights on the repository, independent
  of anything written in Markdown here.
- **Maintainer/admin permissions are a separate tier** from "can merge
  a PR I was given collaborator access for" — see
  [docs/MAINTAINERS_GUIDE.md](MAINTAINERS_GUIDE.md) and
  [docs/PROJECT_GOVERNANCE.md](PROJECT_GOVERNANCE.md) for how those
  roles are described.

## Step by step

### 1. Fork the repository

On GitHub, click **Fork** on
[shariful-islam-raiyan/Omni-Forge](https://github.com/shariful-islam-raiyan/Omni-Forge).
This creates `your-username/Omni-Forge`, a repository you *do* have
write access to.

### 2. Clone your fork and set up the upstream remote

```sh
git clone https://github.com/<your-username>/Omni-Forge.git
cd Omni-Forge
git remote add upstream https://github.com/shariful-islam-raiyan/Omni-Forge.git
git fetch upstream
```

`origin` now points at your fork; `upstream` points at the real
project, so you can pull in new changes from `main` without that
confusion later.

### 3. Set up your development environment

See [docs/DEVELOPMENT_SETUP.md](DEVELOPMENT_SETUP.md) for the full
list — at minimum, a stable Rust toolchain; optionally, whichever
per-adapter toolchain (Python/Node/Go/Java/Android SDK) your change
actually touches.

### 4. Create a feature branch

```sh
git checkout -b my-feature-name upstream/main
```

Branching from `upstream/main` (not your fork's possibly-stale `main`)
keeps your branch's base accurate.

### 5. Make your change

Read [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md)'s ground rules first. If
you're adding a capability (a new adapter, CLI command, or core
feature), the relevant guide under [docs/DEVELOPER_GUIDE.md](DEVELOPER_GUIDE.md)'s
"Extending OmniForge" section walks through the expected shape.

### 6. Test your change locally

```sh
cargo build --workspace
cargo test --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

See [docs/TESTING_GUIDE.md](TESTING_GUIDE.md) if you added a test file
and want to confirm it follows the existing pattern.

### 7. Update documentation alongside the change

If your change adds or changes user-visible behavior (a CLI flag, an
adapter capability, a schema field), update the relevant doc in the
same PR — not as a follow-up. `crates/omni-cli/tests/doc_coverage.rs`
and `crates/omni-cli/tests/doc_links.rs` will catch a few classes of
drift automatically (an undocumented subcommand, a broken internal
link), but they don't replace actually describing what changed.

### 8. Commit

Small, focused commits; describe *why*, not just *what* — see
[CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md#commit-style). One logical change
per pull request; split a large feature into independently reviewable
PRs rather than one giant diff.

### 9. Push to your fork and open a pull request

```sh
git push origin my-feature-name
```

Then open a pull request on GitHub from `your-username:my-feature-name`
into `shariful-islam-raiyan/Omni-Forge:main`. Fill in the PR template
(`.github/pull_request_template.md`) — it exists specifically so a
reviewer doesn't have to reconstruct context you already have. See
[docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md) for what makes a
PR easy to review.

### 10. Respond to review

A maintainer will review against the criteria in
[docs/MAINTAINERS_GUIDE.md](MAINTAINERS_GUIDE.md) — expect questions
about test coverage and honest status claims before anything else.
Push additional commits to the same branch to address feedback; GitHub
updates the open PR automatically. Avoid force-pushing over review
history unless specifically asked to squash/rebase.

### 11. Merge

Once approved, a maintainer merges the PR. You do not need merge
permission yourself for this step — that's exactly the part the
fork-and-PR model exists to separate from "being allowed to propose a
change" (step 1-9, which anyone with a GitHub account can do).

## Reporting bugs or proposing features without code

You don't need to fork anything to open an issue — see
[docs/ISSUE_REPORTING.md](ISSUE_REPORTING.md). For a security
vulnerability specifically, use private reporting instead of a public
issue — see [SECURITY.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/SECURITY.md).
