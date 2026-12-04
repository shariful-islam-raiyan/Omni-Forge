# New maintainer handoff

A practical handoff document for a developer taking over maintenance of
this repository — written to be sufficient on its own, without a
conversation with the project's creator (Shariful Islam Raiyan). Read
this once, end to end, before your first merge.

## What this project is

OmniForge is a language-neutral build-orchestration framework: one
project manifest (`omni.yaml`), one component/contract system, one CLI
(`rai`) — coordinating multiple build targets, each produced by a
dedicated adapter that calls a *real* toolchain (a real `rustc`,
`python3`, `node`, `go`, `javac`, Gradle, or game engine CLI). It is
not a web framework, UI framework, or game engine itself — see
[why-omniforge.md](why-omniforge.md), [COMPARISON.md](COMPARISON.md),
and [WHEN_TO_USE_OMNIFORGE.md](WHEN_TO_USE_OMNIFORGE.md) for the full,
honest positioning against adjacent tools.

The project's one consistent cultural rule, enforced throughout its
documentation and tests: **a feature is "Implemented" only once a
passing test exercises the real thing** — a real subprocess, a real
HTTP request, a real compiled binary, a real browser interaction —
never because a type, a manifest entry, or a doc paragraph exists. Keep
upholding this; it is the single biggest reason this repository's
documentation can be trusted at all.

## Current architecture (short version)

Specification layer (`specs/*.schema.json`) → core engine (`omni-core`,
language-neutral, never parses a target language) → adapter API
(`omni-adapter-api`, the `Adapter` trait + out-of-process execution
engine) → adapters (one crate or embedded script per language/platform)
→ CLI (`omni-cli`, binary `rai`) orchestrating all of it. Game-engine
orchestration (`omni-game-api` + four engine adapters) is a
deliberately separate contract (`GameEngineAdapter`, not `Adapter`),
driven by `rai game *` instead of `rai build <target>`.

Full depth: [architecture.md](architecture.md) (overview),
[ARCHITECTURE_DEEP_DIVE.md](ARCHITECTURE_DEEP_DIVE.md) (detailed, with
real source references), [REPOSITORY_MAP.md](REPOSITORY_MAP.md)
(directory-by-directory).

## Important source directories

| Path | What's there |
|---|---|
| `crates/omni-core/` | The project model: loading, validation, component graph, build cache, diagnostics, version provenance. |
| `crates/omni-adapter-api/` | The `Adapter` trait, out-of-process execution engine, dev-server process manager, conformance checker. |
| `crates/omni-cli/` | The `rai`/`omni` binaries, command wiring, the build orchestrator, backend-adapter Rust-side wiring, the adapter registry. |
| `adapters/` | Non-Rust adapter implementations (Python/Node/TypeScript/Go/Rust/Java scripts) plus every `adapter.yaml` manifest. |
| `specs/` | Every versioned JSON Schema. |
| `examples/` | 16 real, buildable example projects — see [EXAMPLES.md](EXAMPLES.md). |
| `docs/` | Everything described in [REPOSITORY_MAP.md](REPOSITORY_MAP.md). |

## Build and test commands

```sh
cargo build --workspace
cargo test --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
bash scripts/verify.sh
```

Full setup instructions, including per-adapter optional toolchains:
[DEVELOPMENT_SETUP.md](DEVELOPMENT_SETUP.md).

## CI workflow

`.github/workflows/ci.yml`: a `test` job (fmt/clippy/test/build across
an OS matrix — this has caught real, OS-specific bugs, don't treat a
single-OS failure as a flake), an `android` job (the real, gated
Android E2E build), and a `dependency-audit` job (real `cargo audit`
against the committed `Cargo.lock`, which has already caught and fixed
real CVEs — `RUSTSEC-2026-0592`/`RUSTSEC-2026-0486`).

## Release process

`.github/workflows/release.yml` exists, and its build/package/checksum
logic was validated by hand, but **no tag has ever been pushed and no
real release has ever been published** — read this plainly, don't infer
otherwise from the workflow file existing. Full process:
[RELEASE_PROCESS.md](RELEASE_PROCESS.md) /
[RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md).

## Version policy

Semantic versioning, pre-1.0. One source of truth
(`[workspace.package].version` in root `Cargo.toml`). Full policy:
[versioning.md](versioning.md); the version-axis matrix (framework vs.
CLI vs. project schema vs. adapter protocol vs. per-adapter vs.
generated-project version — six different things, mostly independent):
[COMPATIBILITY.md](COMPATIBILITY.md). The future migration-engine
contract (not yet needed, not yet built): [MIGRATIONS.md](MIGRATIONS.md).

## Adapter development process

Three implementation styles exist (in-process, out-of-process over a
versioned JSON protocol, in-process-shelling-out-to-a-real-tool). Full
guides: [ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md) (general),
[ADDING_A_LANGUAGE.md](ADDING_A_LANGUAGE.md),
[ADDING_A_PLATFORM.md](ADDING_A_PLATFORM.md),
[ADDING_A_GAME_ENGINE.md](ADDING_A_GAME_ENGINE.md). None of these are a
"one function" task — expect a new crate or file, a manifest, a
conformance pass, and at least one real end-to-end test.

## Documentation website

A documentation website exists (`mkdocs.yml` at the repository root,
built with [MkDocs Material](https://squidfunk.github.io/mkdocs-material/)).
It republishes the same `docs/*.md` content as a searchable, navigable
static site — not a second, independently-maintained copy.

```sh
py -m pip install -r docs/requirements.txt   # or: python3 -m pip install -r docs/requirements.txt
mkdocs serve                                  # live local preview at http://127.0.0.1:8000
mkdocs build                                  # production build -> site/ (gitignored)
```

**Adding a new page**: create the Markdown file under `docs/`, then add
it to the relevant section of `mkdocs.yml`'s `nav:` list (a page not
listed in `nav` still builds and is reachable by direct URL, but won't
appear in the sidebar — see `mkdocs.yml`'s own top comment for which
large directories, like the 20 game-type and 20 game-system guides,
intentionally rely on their own index page instead of being listed
individually).

**Root-level files** (`README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`,
`SECURITY.md`, `SUPPORT.md`, the root `ROADMAP.md`, `specs/*.json`,
`rust-toolchain.toml`, example project READMEs under `examples/*/`, etc.)
live outside `docs_dir` (MkDocs refuses to set `docs_dir` to the
directory containing `mkdocs.yml` itself — confirmed directly, not
assumed), so they can never be *servable pages* on this site without
creating a duplicate copy. Rather than accept dead links on the
deployed site, every link from `docs/*.md` to one of these is a real
`github.com/shariful-islam-raiyan/Omni-Forge/blob/main/...` (file) or
`.../tree/main/...` (directory) URL — it opens the authoritative copy
on GitHub directly. `crates/omni-cli/tests/doc_links.rs` validates
every one of these GitHub URLs against the real local repository (file
existence, and heading anchors via the exact same GitHub-compatible
slugify `mkdocs.yml` also uses, in `mkdocs_slugify.py` at the repo
root) — a future edit that renames or removes one of these files fails
that test. `mkdocs build --strict` is the genuinely clean, zero-warning
production build for this project; see `mkdocs.yml`'s own top comment
for the full reasoning. **Do not** "fix" a new root-file reference by
copying it into `docs/` — use the same `github.com/.../blob/main/...`
URL pattern instead, to avoid the duplicate documentation this project
deliberately avoids.

**Deployment**: `.github/workflows/docs.yml` builds the site on every
push to `main` and attempts to deploy it to GitHub Pages via
`actions/deploy-pages`. This workflow is prepared but **not yet
verified as a real deployment** — GitHub Pages must first be enabled
for this repository (**Settings → Pages → Source: "GitHub Actions"**)
by someone with admin access, which no workflow file can do on its own.
Until that one-time setting is made, the `build` job still runs and
verifies the site builds cleanly on every push; the `deploy` job will
fail to find a configured Pages environment.

## Known limitations (do not let documentation drift past these)

- No third-party/dynamically-loaded adapter mechanism — every adapter
  today is reviewed, repository-shipped code.
- No adapter sandboxing beyond argv/env/cwd/timeout control.
- iOS, Linux desktop, and macOS desktop have **no adapter at all** —
  not partial, absent — each needs a host OS/toolchain this project's
  reference development machine (Windows) does not have.
- Godot/Unity/Unreal engine adapters are real, tested code whose
  build-affecting operations are **Blocked** in the reference
  environment (no installed Godot/Unreal, no licensed Unity) — only
  Bevy is verified end to end.
- No prebuilt CLI binaries/GitHub Releases exist yet (build from source
  via Cargo).
- No real OpenAPI 3.1 support — the API contract format is a smaller,
  deliberately custom format.

The authoritative, continuously-updated, item-by-item version of this
list is [roadmap.md](roadmap.md) — treat this section as a summary,
that file as the source of truth.

## Current roadmap and open technical gaps

See the root [`ROADMAP.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/ROADMAP.md) for the consolidated,
contributor-facing breakdown (by category, with priority/dependencies/
acceptance-criteria for open items) and [roadmap.md](roadmap.md) for
the exhaustive status matrix behind it.

## How to begin contributing

1. Read [FIRST_CONTRIBUTION.md](FIRST_CONTRIBUTION.md) for a concrete
   first-PR walkthrough.
2. Read [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md) for the ground rules.
3. Pick something from `docs/roadmap.md`'s Planned/Partial rows, or a
   documentation gap you notice while reading — see
   [ISSUE_REPORTING.md](ISSUE_REPORTING.md) for how to propose it first
   if it's a nontrivial change.
4. Follow [PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md) for how review
   and merge actually work, and
   [PROJECT_GOVERNANCE.md](PROJECT_GOVERNANCE.md) for the real, current
   (single-maintainer) decision-making model and GitHub's actual
   permission boundaries — nothing here can grant you write access;
   that's a GitHub Settings action only an existing admin/owner can
   take.

## What you do not need to ask the original creator about

Everything above is meant to be sufficient on its own. If you find a
real gap in this handoff — a question this document and its linked
guides can't answer — that gap is itself a documentation bug worth
fixing for the next person, per
[MAINTENANCE_PLAYBOOK.md](MAINTENANCE_PLAYBOOK.md#how-to-keep-examples-and-documentation-synchronized).
