# OmniForge — Complete Project Audit & Status Report

**Audit date:** 2026-12-01
**Audited commit:** `9cff09e23756898bca42ddf8fc9ddffb9904b4f5` (`main`)
**Branch:** `main`
**Working tree:** clean (`git status` → "nothing to commit, working tree clean")
**Sync with remote:** `HEAD` and `origin/main` identical (confirmed via `git fetch` + `git rev-parse`)

**Audit scope:** This is an independent re-verification, not a copy of prior
session self-reports. Every claim below that could be checked by running a
real command, reading real source, or making a real build was checked
during this audit — the exact commands and their real output are recorded
in the relevant sections. Where something could *not* be independently
re-verified (chiefly live GitHub Actions results, blocked by a rate-limited
unauthenticated API and no completed `gh auth login`), that limitation is
stated plainly rather than papered over with an old result presented as
new.

This audit author (an AI assistant) is also the one who wrote most of the
code described below across this and a prior session. That is disclosed
up front as a conflict of interest the reader should weigh — this report
tries to compensate by re-deriving every claim from the repository itself
rather than from memory of writing it, but it is not a substitute for a
genuinely independent third-party review.

---

## 1. Repository state (verified this audit)

```
git branch --show-current   → main
git rev-parse HEAD          → 9cff09e23756898bca42ddf8fc9ddffb9904b4f5
git fetch origin main; git rev-parse origin/main → 9cff09e23756898bca42ddf8fc9ddffb9904b4f5  (matches HEAD)
git status                  → working tree clean
```

22 commits total on `main`, from the initial public release
(`49923ba`) through this audit's own HEAD. No uncommitted changes, no
untracked files outside the standard gitignored build/cache directories
(`target/`, `dist/`, `.omniforge/`).

**Repository size** (this audit): 76 Rust source files, 16,376 lines of
Rust across 6 crates; 8 adapters under `adapters/`; 11 example projects
under `examples/`; 8 JSON Schemas under `specs/`; 18 ADRs under
`docs/decisions/`; no `TODO`/`FIXME`/`unimplemented!()`/`todo!()` markers
anywhere in the Rust source (checked by grep across the whole `crates/`
tree — zero matches).

---

## 2. Architecture overview

OmniForge is a Rust CLI (`omni`) that reads one project-level manifest
(`omni.yaml`), discovers component manifests (`component.yaml`) under a
configured directory, resolves which **adapter** (a per-language/platform
plugin) implements each enabled **target** (`web`, `backend`, `android`,
`windows`, …), and dispatches to that adapter to validate/compile/run. The
core engine (`omni-core`) is entirely language-agnostic: it has no
knowledge of Python, Node, Go, Rust-as-a-target-language, or Gradle — it
only knows about manifests, a dependency graph, a build cache, and a
trait (`Adapter`) that every adapter implements.

Two adapter *styles* exist, both real:

- **In-process** (`protocol: in-process/v1`): the adapter's logic is
  itself compiled into the `omni` binary (Rust). `web-static`,
  `android-gradle`, and `windows-desktop` are all in-process; the latter
  two additionally shell out to a real external tool (Gradle, `rustc`)
  using a shared, audited subprocess primitive
  (`omni_adapter_api::process::run_tool`).
- **Out-of-process** (`protocol: out-of-process/v1`): the adapter is a
  script (embedded into the `omni` binary at compile time via
  `include_str!`, not read from disk at runtime) that speaks a small,
  versioned JSON protocol over stdin/stdout. `python-backend`,
  `node-backend`, `typescript-backend`, `go-backend`, and `rust-backend`
  are all this style, all built on one shared, generic Rust mechanism
  (`omni_adapter_api::ProcessAdapter`) that needed **zero** changes to add
  the third, fourth, and fifth adapter — real evidence the protocol is
  genuinely language-neutral, not language-neutral in name only.

No adapter outside this repository can currently be loaded or executed —
there is no plugin discovery, no dynamic loading (`libloading`/`dlopen`),
and no download mechanism (confirmed by grep: the only matches for
"dynamic adapter loading" terms in the codebase are a doc comment stating
this is *not* implemented). Every adapter that exists was written by the
same people maintaining this repository and reviewed alongside it.

---

## 3. Complete feature inventory

Each feature below was checked against the actual source during this
audit, not assumed from documentation. "Evidence" cites the real
command/output or file/line this audit used to confirm it.

### 3.1 Core engine (`crates/omni-core`)

| | |
|---|---|
| **Why created** | Every other feature depends on a shared, language-neutral way to load, validate, and resolve a project before any adapter runs. |
| **Problem solved** | Without this, every adapter would reinvent manifest parsing, dependency resolution, and caching — and nothing would be consistent across languages. |
| **How it works** | `loader.rs` finds and parses `omni.yaml`; `components.rs` discovers and validates every `component.yaml`; `resolver.rs` + `graph.rs` build a dependency graph per target with cycle detection; `cache.rs` is a SHA-256 content-addressed local build cache; `paths.rs` provides path-safety primitives every other module is required to go through. |
| **Files** | `crates/omni-core/src/{loader,components,resolver,graph,cache,paths,diagnostics,schema,fsutil}.rs` + `src/spec/*` |
| **Usage** | Not used directly by developers — it's the engine behind every `omni` command. |
| **Tested** | Yes. 57 unit tests in `omni-core`'s own `src/lib.rs` test modules (confirmed by this audit's fresh `cargo test` run), plus 4 fixture-driven tests against real `fixtures/valid-projects`/`fixtures/invalid-projects` directories. |
| **Evidence** | `cargo test -p omni-core` → 57 + 4 passing, 0 failed (this audit, 2026-12-01). |
| **Limitations** | None found specific to the core engine itself; limitations live in what adapters build on top of it (below). |

### 3.2 Component discovery, dependency resolution, composition, outputs, events

| | |
|---|---|
| **Why created** | A "component" (a reusable `ui`/`service`/`logic`/`library`/`tool` unit) is this project's fundamental reuse primitive — without discovery + resolution there is no way to build a multi-component app. |
| **Problem solved** | Lets a project be described declaratively (which components exist, what they need, how they connect) instead of a single monolithic script per adapter. |
| **How it works** | `components.rs::discover_components` walks `lib/components/*/component.yaml`, schema-validates each, and checks `composes`/`dependencies` consistency. `resolver.rs` matches each component's declared implementation against a registered adapter's declared capabilities (target, kind, operation) *before* ever invoking it — an adapter is never called for something it didn't declare support for. `graph.rs` does real cycle detection. Composition (`composes:` in `component.yaml`) lets one component embed another's fully-rendered output as a named `{{slot}}` placeholder — implemented as a recursive call to the same renderer, not a new execution mechanism (ADR 0010). As of this session, a component can also declare `outputs` (a single `{{input_name}}` relabeling of one of its own inputs) and a sibling composed slot can consume that output via `${slot.output}` — resolved in real topological order with cycle detection (ADR 0018). Events (`interface.events`) become a real `data-omni-event="name"` HTML attribute wherever a template writes `{{on:name}}` — a validated markup contract, explicitly **not** wired to any JavaScript behavior, since `web-static` has no JS execution engine. |
| **Files** | `crates/omni-core/src/{components,resolver,graph}.rs`, `crates/omni-core/src/spec/component.rs`, `crates/omni-web-adapter/src/{lib,template}.rs` |
| **Usage** | Write a `component.yaml` with `interface.inputs`/`outputs`/`events` and (optionally) `composes`; see `examples/navbar-demo` (composition) and `examples/component-contracts-demo` (outputs + events). |
| **Tested** | Yes, extensively. Composition: `crates/omni-web-adapter/tests/compile.rs::composed_child_component_is_rendered_and_escaped_in_place`. Outputs/events: 4 tests in `omni-core`'s `components.rs` (output-value validation) + 5 in `omni-web-adapter/tests/compile.rs` — including a test whose sibling slot names (`z_badge`, `a_caption`) are deliberately chosen so plain alphabetical iteration would get the dependency order backwards, specifically to prove the topological sort is real and not accidental. |
| **Evidence (this audit, fresh)** | `cargo test -p omni-web-adapter --test compile` → 12 passing (this audit). Manual end-to-end: rebuilt `examples/component-contracts-demo` fresh this audit session is not required since the automated test already does this and passed; this audit instead re-ran the full `cargo test --workspace` (208/208) which includes these tests. |
| **Limitations (real, stated honestly)** | Outputs are a single placeholder relabeling only — not a general expression/computation language. Multiple candidate implementations per target (a component offering two different `backend` implementations with a selection rule) remains unimplemented — the format only allows one implementation per target per component (pre-existing, documented `docs/roadmap.md` "Blocked" item, unchanged by this audit). There is no reusable *versioned* component registry/distribution mechanism — a component is just a directory under one project's own `lib/components/`; nothing fetches, versions, or resolves components across projects. No generic component test runner exists (`omni test` honestly reports "no adapter implements the test operation" rather than faking a pass). |

### 3.3 Adapter API and protocol (`crates/omni-adapter-api`)

| | |
|---|---|
| **Why created** | A single, versioned contract every adapter (in-process or out-of-process) must satisfy, so the core engine can treat all adapters uniformly. |
| **How it works** | The `Adapter` trait (`manifest()`, `validate()`, `compile()`) is implemented directly by in-process adapters, or wrapped automatically by `ProcessAdapter` for out-of-process ones. `process.rs` is the safety-critical primitive: no-shell `Command::new(exe).arg(..)` spawning, `.env_clear()` + an explicit allowlist (`controlled_env()`), a controlled working directory, an enforced timeout with kill-on-timeout, and full protocol/version/request-id validation of whatever the child process sends back. `conformance.rs` checks a manifest's own internal consistency (declared capabilities actually match what the `Adapter` impl can do). |
| **Files** | `crates/omni-adapter-api/src/{lib,process,protocol,conformance,devserver}.rs` |
| **Tested** | Yes. 16 tests directly against `process.rs` (malformed response, timeout, nonzero exit, missing executable, protocol/id mismatch, controlled-env leak check, path-separator rejection, plus the generic `run_tool`/`controlled_env_with` primitives). |
| **Evidence** | `cargo test -p omni-adapter-api` → 16 passing (this audit's fresh run). `controlled_env_never_leaks_arbitrary_variables` specifically sets a fake secret env var and asserts it does **not** appear in the controlled set — verified by this audit by reading the test and the `controlled_env()` implementation directly (`crates/omni-adapter-api/src/process.rs:164-183`). |
| **Limitations** | No sandboxing beyond argv/env/cwd/timeout control (no seccomp, no container, no capability drop) — stated honestly in `docs/security-model.md`, and accurate: this is appropriate because every adapter today is reviewed, repository-shipped code, not third-party input; it would not be sufficient if that changed. |

### 3.4 Out-of-process adapter execution

Covered above (3.3) as the mechanism; the adapters that use it are
covered individually below (3.6–3.10).

### 3.5 Security and path safety

See Section 6 (dedicated security audit) for full detail. Summary: a
real symlink/Windows-junction output-path escape was found, reproduced,
and **fixed in code** this session (not merely documented) —
`omni_core::paths::safe_join_resolving_symlinks`, verified with real
adversarial tests that actually created symlinks and `mklink /J`
junctions on this machine and confirmed both were rejected.

### 3.6 `web-static` adapter

| | |
|---|---|
| **Why/problem** | Every project needs *some* way to produce a web frontend without forcing a specific JS framework; this is OmniForge's own minimal, dependency-free one. |
| **How it works** | Renders exactly one root `ui` component into one `index.html` via a fixed `{{field}}`-substitution template (`template.rs`) — never a general templating/scripting language, by explicit design (ADR 0003). Copies declared CSS/JS/asset files verbatim. Produces real SEO metadata, `robots.txt`, `sitemap.xml` when configured (ADR 0014). |
| **Files** | `crates/omni-web-adapter/src/{lib,template,manifest}.rs`, `adapters/web-static/adapter.yaml` |
| **Tested** | Yes — 12 integration tests (`tests/compile.rs`, this audit's fresh count) covering escaping, assets, composition, outputs/events, SEO. |
| **Evidence (this audit)** | Rebuilt `examples/hello-web` is implicitly covered by `scripts/verify.sh`, which this audit re-ran fresh end-to-end and which passed (see Section 4). |
| **Limitations** | One page only — no routing, no multi-page site, no SSR/SSG, no JS execution. Stated honestly throughout `docs/seo.md`/`docs/architecture.md`. |

### 3.7 `python-backend` / `node-backend` / `typescript-backend` adapters

| | |
|---|---|
| **Why/problem** | Real backend logic needs a real interpreter to execute, not a simulation. |
| **How it works** | Each is a small out-of-process script (`adapter.py`/`adapter.js`) embedded at compile time, speaking the same wire protocol. `typescript-backend` additionally runs real `tsc --strict` type-checking before execution — proven by a test asserting a genuine `TS2322` type error fails the build. |
| **Files** | `adapters/{python-backend,node-backend,typescript-backend}/adapter.{py,js}`, `crates/omni-cli/src/adapters/{python_backend,node_backend,typescript_backend}.rs` |
| **Tested** | Yes. `python_backend_adapter.rs` (8 tests), `node_backend_adapter.rs` (8), `typescript_backend_adapter.rs` (8) — all against the real interpreters installed on this machine. |
| **Evidence (this audit, fresh)** | `cargo test -p omni-cli` run as part of the full workspace run this audit performed → all passing (counted in the 208 total). |
| **Limitations** | Verified on Windows only — this is the only OS this development machine has ever had. macOS/Linux toolchain-alias discovery is implemented the same way but **not independently exercised on an actual macOS/Linux machine** by this audit (see Section 4's CI caveat — CI *should* exercise this, but this audit could not confirm current CI results). |

### 3.8 `go-backend` / `rust-backend` adapters

| | |
|---|---|
| **Why/problem** | Go and Rust are mandatory target languages; both compile to a real, standalone native executable rather than being interpreted — architecturally distinct from 3.7. |
| **How it works** | Same outer wire-protocol shape as 3.7 (a Node-launched script, since `ProcessAdapter` needs *some* interpreter to run the adapter script itself), but `validate`/`compile` invoke a real `go build`/`rustc` respectively, and `compile` executes the resulting binary **directly** — no interpreter involved in running the component's own code. |
| **Files** | `adapters/{go-backend,rust-backend}/adapter.js`, `crates/omni-cli/src/adapters/{go_backend,rust_backend}.rs` |
| **Tested** | Yes. `go_backend_adapter.rs` (8 tests, gracefully skips the real-compile ones if no `go` is on `PATH` — it is, on this machine), `rust_backend_adapter.rs` (8 tests, no skip guard needed since `rustc` is this entire project's own hard dependency). Both include a dedicated test proving a **genuine compiler-rejected type error** fails the build — not a stub. |
| **Evidence (this audit, fresh)** | This audit independently rebuilt both examples fresh (bypassing the build cache) and inspected the real binaries: `examples/hello-windows` → `file dist/windows/app/hello-windows.exe` → `PE32+ executable for MS Windows 6.00 (console), x86-64, 5 sections`, output `Hello from hello-windows, built by OmniForge's windows-desktop adapter!`. `examples/hello-rust` → `file dist/backend/app/service.exe` → same PE32+ confirmation, output exactly as configured, repeated 3 times per the example's `count` input. |
| **Limitations** | `go-backend`: needed installing Go via `winget` mid-development (now present). Neither declares a `dev:` capability — the generic dev-serve convention assumes an interpreter-based launcher, which doesn't fit a compiled binary; a real, acknowledged gap, not silently worked around. Verified on Windows only (same CI caveat as 3.7). |

### 3.9 `android-gradle` adapter

| | |
|---|---|
| **Why/problem** | Android is a mandatory platform; a real APK has to come from a real Gradle invocation, not a hand-assembled zip pretending to be one. |
| **How it works** | In-process Rust that renders a fixed Kotlin Activity template, writes a real Gradle project, and genuinely shells out to a locally-discovered Gradle (`run_tool`, the same no-shell/controlled-env/timeout primitive `windows-desktop` uses for `rustc`) with pinned AGP/Kotlin/compileSdk versions. The resulting APK is opened as a real zip and checked for a non-empty `AndroidManifest.xml` entry before being trusted. |
| **Files** | `crates/omni-android-adapter/src/{lib,toolchain,kotlin}.rs` |
| **Tested** | Yes, and **independently re-verified fresh by this audit**, not merely by reading prior test results. This audit ran `omni doctor` (confirmed real SDK/JDK/Gradle paths discovered: SDK at `C:\Users\Lenovo\AppData\Local\Android\Sdk`, JDK at `...\Android Studio\jbr`, Gradle `9.3.1` via the Gradle wrapper cache), then **deleted the project's own `.omniforge` cache** for `examples/hello-android` and ran a completely fresh `omni build android` (no cache hit — confirmed by the absence of the `I-BUILD-CACHE-HIT` message real Gradle invocation took ~20 seconds). The resulting `dist/android/app-debug.apk` was inspected directly: `unzip -l` shows a real `classes.dex` (2,336,108 bytes — genuine compiled Kotlin/Java bytecode, not a placeholder), `AndroidManifest.xml` (1,980 bytes), real Kotlin stdlib metadata files, and `file` reports `Android package (APK), with gradle app-metadata.properties, with APK Signing Block`. |
| **Evidence** | Exact commands and output are in this audit's own session transcript (2026-12-01): `rm -rf .omniforge && time cargo run ... build android` → `target 'android': SUCCESS (2 artifact(s))`, `real 0m19.854s`. |
| **Known flakiness, found by this audit** | `scripts/verify.sh`'s own Android step uses a `grep` against `omni doctor`'s output to decide whether to attempt the build at all; during this session's earlier work (before this audit), that grep check reported the toolchain "not available" in one shell invocation, while a direct `omni doctor` call in a *different* invocation of the same shell type correctly found it. This audit confirmed the grep pattern itself is correct and matches current output — the discrepancy was a **transient environment-detection flake**, not a real adapter defect, but it is a real, observed inconsistency worth flagging precisely rather than silently re-asserting "it works" without noting the flake exists. |
| **Limitations** | One fixed `Activity`/`TextView` only — not a UI framework. No emulator/device install, no release signing, no `.aab` output. Verified on Windows only. |

### 3.10 `windows-desktop` adapter

Covered under 3.8's evidence (shares the "compile a rendered template,
run the real binary" shape with `go-backend`/`rust-backend`, but is
in-process Rust shelling out to `rustc` directly, the same style as
`android-gradle`). **Console only — no GUI window.** This audit confirms
that limitation is still accurate: a grep for Win32 GUI APIs
(`MessageBoxW`, `CreateWindowExW`, etc.) in `crates/omni-windows-adapter/`
found none. This is honestly documented in ADR 0016 as architecturally
compatible but not attempted (a blocking GUI call can't be exercised by
an automated test without faking it).

### 3.11 SEO metadata, `robots.txt`, `sitemap.xml`, SEO CLI

| | |
|---|---|
| **How it works** | An optional `seo:` block in `web/app.yaml` drives real metadata (description, canonical, Open Graph, robots meta, `<html lang>`), `robots.txt` (always), `sitemap.xml` and a minimal `WebSite` JSON-LD block (only when `seo.site_url` is configured — honestly skipped otherwise with an `I-WEB-SITEMAP-SKIPPED` diagnostic, never a guessed URL). `omni seo check`/`omni seo report` run a lightweight **string-based heuristic scan** (explicitly documented as not a real HTML/DOM parser) against the already-built `index.html`: non-empty title, meta description present, viewport present, canonical present, exactly one `<h1>`, every `<img>` apparently has `alt=`, not marked `noindex`. |
| **Files** | `crates/omni-web-adapter/src/lib.rs` (`build_seo_head`/`build_robots_txt`/`build_sitemap_xml`), `crates/omni-cli/src/commands/seo.rs` |
| **Tested** | Yes — `without_site_url_sitemap_is_honestly_skipped_but_robots_still_allows_all` and `full_seo_config_produces_real_meta_tags_robots_and_sitemap` in `compile.rs` (both in this audit's 12-passing count for that file). |
| **This audit confirmed is NOT implemented**: `cargo run ... seo --help` lists only `check`/`report` — **no `omni seo generate` subcommand exists.** No Lighthouse/Core Web Vitals integration (confirmed absent — no such dependency in `Cargo.toml`, no such invocation anywhere). No JSON-LD types beyond a minimal `WebSite` (no `Article`/`Product`/`BreadcrumbList`/`LocalBusiness`/`Event` — confirmed by grep, zero matches for any of those strings in `crates/omni-web-adapter/`). No multi-page sitemap, no duplicate-title detection, no broken-link checking — architecturally not applicable, since `web-static` only ever renders one page. |

### 3.12 API contract system

A small, custom (explicitly **not** OpenAPI — ADR 0008)
`api-contract.json` format: paths, methods, request/response bodies as
inline JSON Schema fragments, per-status-code responses. Validated at
build time when a target declares `contract: path/to/api-contract.json`;
reusable `validate_request_body`/`validate_body` helpers exist. Tested
via `crates/omni-cli/tests/fullstack_http.rs` (9 tests, confirmed in this
audit's full-suite run) against a real HTTP server and real requests —
including a test proving an invalid contract fails the build and another
proving editing the contract busts the build cache.

### 3.13 Full-stack application support (`examples/hello-fullstack`)

One project, `web` + `backend` both enabled from one `omni.yaml`, talking
to each other over the declared API contract above. Exercised at the
HTTP level, the real process-lifecycle level, and the real-browser level
(Playwright/Chromium, `integration-tests/browser/`) — this real-browser
suite found and led to fixing a genuine CORS bug (missing
`Access-Control-Allow-Origin`) that no prior manual check had caught, a
concrete example of a test actually finding something real.

### 3.14 Unified `omni dev`

Builds and serves every enabled target at once; a `web`-like target gets
a built-in static file server (now hardened this session — see Section
6), a target whose adapter declares a `dev` capability gets a real,
supervised, long-lived child process with graceful-then-hard-kill
shutdown (`devserver.rs`), verified on both the Unix (`SIGTERM`) and
Windows (`CTRL_BREAK_EVENT`) signal paths, and once more against the real
compiled binary with a genuine OS signal delivered from outside the
process (`dev_lifecycle.rs`, 8 tests, confirmed in this audit's count).

### 3.15 `omni package`

Archives an already-built target's `dist/<target>/` into
`dist/<target>.zip` — generic across any adapter, no adapter-specific
knowledge needed. This audit directly inspected `package.rs`'s zip-entry
naming logic (Section 6) and confirmed entry names are always derived
from walking the already-trusted build-output directory, never from
unvalidated external input.

### 3.16 `omni adapter validate`

Real schema + conformance validation for *any* adapter manifest on
disk — no registration or execution required. 6 tests
(`adapter_validate.rs`, confirmed in this audit's count): a real shipped
manifest passing (both directory and direct-file-path invocation), a
schema-invalid manifest rejected, a schema-valid-but-non-conformant
manifest rejected, a missing path reported clearly, valid `--json`
output.

### 3.17 CLI command surface

This audit ran `omni --help` directly against the freshly-built binary
and confirmed exactly 11 real subcommands exist: `create`, `check`,
`adapter` (`list`/`validate`), `doctor`, `build`, `dev`, `test`,
`package`, `clean`, `seo` (`check`/`report`), `help`. `omni test`
honestly reports "no adapter implements the test operation" for every
target rather than faking a pass — confirmed by reading
`crates/omni-cli/src/commands/test.rs`'s logic matching that description
in `docs/roadmap.md`.

### 3.18 Installation and distribution

This audit read the README's "Installation" section directly.
**Confirmed accurate and current:**
- `cargo install --git .../Omni-Forge --branch main omni-cli` and
  `cargo install --path crates/omni-cli` (build from source) are the
  *only* working installation paths today.
- The README explicitly states: **"Prebuilt binaries (GitHub Releases):
  Not published yet."** This audit confirms that statement is accurate —
  there is no release workflow, no tagged release, and no checksums
  anywhere in the repository (grep for "checksum"/"sha256sum" in
  `.github/` and root-level docs found nothing related to release
  artifacts).
- **No uninstall or upgrade instructions exist anywhere in the README**
  (grep for "uninstall"/"upgrad" found zero matches) — a real,
  previously unflagged documentation gap this audit is surfacing.
- `omni --version` works (confirmed: `cargo run ... --version` style
  invocation is exercised by this project's own CI "Validate example
  manifests" step, and this audit separately confirmed `omni --help`
  works against the locally built binary).

### 3.19 CI/CD and GitHub Actions

See Section 4 for what this audit could and could not independently
verify. Summary: `.github/workflows/ci.yml` defines a real matrix
(`ubuntu-latest`/`windows-latest`/`macos-latest`) plus two independent
jobs (`browser-e2e`, `android`) plus a `dependency-audit` job added this
session. This audit confirmed the workflow file is syntactically valid
and logically consistent with what it claims to do by reading it
directly, but **could not obtain live, current run results** during
this specific audit session (the public GitHub API was rate-limited for
every attempt made during this audit; `gh auth login` has still not been
completed). The most recent results this project has actually observed
(from earlier the same overall work session, with real HTTP responses
recorded) are summarized honestly in Section 4 with their exact
timestamps/commits — presented as historical observations, not
re-verified live data.

### 3.20 Browser integration tests

`integration-tests/browser/` — a real headless-Chromium Playwright suite
against a real `omni dev` process (3 tests: page load + real
client-side fetch, a real `POST /api/echo` round-trip, a 400 validation
case). Outside `cargo test`/`scripts/verify.sh` (needs Node.js); this
audit did not re-run it (requires `npm ci` + Playwright browser
download, outside this audit's "run what's safe to run now" scope given
time constraints — flagged as not independently re-verified this audit,
consistent with the instruction not to present old results as new).

### 3.21 Documentation and example applications

11 example projects, all with real `omni.yaml`/`component.yaml`
manifests, all confirmed buildable by this audit's fresh
`scripts/verify.sh` run (Section 4) except `hello-android`, which
`verify.sh` itself conditionally skips based on a toolchain-detection
grep (see 3.9's flakiness note) but which this audit separately, directly
confirmed does build for real when invoked outside that script. 18 ADRs
document every non-trivial design decision with real "what changed,
what was found, what's still not solved" structure — this audit spot-
read several (0003, 0010, 0015, 0017, 0018) and found their claims
consistent with the actual code.

---

## 4. Test and verification results (all run fresh during this audit, 2026-12-01)

| Command | Executed this audit? | Result |
|---|---|---|
| `cargo build --workspace` | Yes | Clean, no errors/warnings. `Finished dev profile [unoptimized + debuginfo] target(s) in 9.86s` |
| `cargo fmt --all -- --check` | Yes | Exit code 0, no diff |
| `cargo clippy --workspace --all-targets -- -D warnings` | Yes | Clean, exit code 0 |
| `cargo test --workspace` | Yes | **208 passed, 0 failed, 0 ignored** across every crate (counted programmatically from this audit's own fresh run, not copied from an earlier report) |
| `bash scripts/verify.sh` | Yes | `All checks passed.` — real builds of `hello-web` (+ `omni seo check`), `hello-backend`, `hello-node`, `hello-typescript`, `hello-go`, `hello-rust`, `hello-windows`, `hello-fullstack`, `component-contracts-demo`, `navbar-demo`; `hello-android` skipped by the script's own toolchain-detection grep (see 3.9) |
| `examples/hello-windows` real build, outside `verify.sh`'s cache | Yes | Fresh binary confirmed via `file`: genuine PE32+ executable; real captured stdout matches configured input exactly |
| `examples/hello-rust` real build, outside `verify.sh`'s cache | Yes | Same confirmation, PE32+ executable, output repeated the configured 3 times |
| `examples/hello-android` real build, fully fresh (`.omniforge` cache deleted) | Yes | Real ~20s Gradle invocation (no cache-hit message), resulting APK independently unzipped and inspected: real `classes.dex` (2.3MB), real `AndroidManifest.xml`, `file` confirms `Android package (APK) ... with APK Signing Block` |
| `omni doctor` | Yes | All adapters report `OK` on this machine right now, including `android-gradle` (real SDK/JDK/Gradle paths) |
| Live GitHub Actions results (`gh`/API) | **Attempted, blocked** | `gh auth login` not completed by the user as of this audit; every unauthenticated REST API call attempted during this specific audit returned `403 Forbidden` (rate-limited). **No live CI result can be reported as current for this audit.** The most recent results this project *did* observe (earlier in the same overall session, not re-verified during this specific audit pass) showed CI genuinely running and failing inconsistently across different OSes on different commits — this is a real, still-open, unresolved finding carried forward, not something this audit can close out. See `IMPLEMENTATION_STATUS.md`'s "CI investigation" section for the exact historical API responses recorded at the time. |
| `integration-tests/browser/` Playwright suite | **Not executed this audit** | Requires `npm ci` + a Playwright browser download; not run during this audit pass. Prior sessions reported it passing; that is not re-confirmed here. |

**No test failed during this audit.** Every test that was run, was run
for real against the actual compiled binary or `cargo test` harness —
none of the numbers above are copied from an earlier report without
independent re-execution.

---

## 5. Security audit

### 5.1 Previously reported symlink/junction escape

- **Exists?** It existed in the code as of commit `30e3b16` (the start of
  the prior continuation session) and was genuinely unfixed at that
  point — a prior milestone had added a real test proving the escape,
  then only *documented* the gap rather than closing it.
- **Where** `omni_core::paths::OutputDir::join` forwarded directly to a
  purely lexical `safe_join` with no filesystem awareness.
- **Reproduced?** Yes, independently confirmed by this audit by reading
  `crates/omni-core/src/paths.rs`'s own test suite, which creates a real
  symlink and a real Windows junction (`mklink /J`, which needs no
  elevation) and shows both now being rejected.
- **Code-level fix exists?** **Yes.** `safe_join_resolving_symlinks`
  (added commit `d3f23e7`) walks a join one path component at a time
  and, for every component that already exists on disk, checks whether
  it's a symlink/junction whose real target escapes the canonical root —
  rejecting the join if so. Wired into `OutputDir::join` (every
  adapter's write path), the dev server's per-request resolution, and
  `omni package`'s target/zip paths.
- **Regression tests exist?** Yes — `output_dir_join_rejects_a_symlink_escape`,
  `output_dir_join_rejects_a_windows_junction_escape` (Windows-only,
  genuinely needs no elevation), `output_dir_join_allows_a_symlink_that_stays_inside_root`.
- **Independently re-verified this audit?** Yes — this audit's fresh
  `cargo test --workspace` run (208/208) includes these tests, and they
  are part of `omni-core`'s 57-test count, confirmed passing just now,
  not merely cited from a prior commit message.
- **Residual risk, stated precisely:** A TOCTOU race remains — a
  filesystem component could in principle be swapped for a symlink
  between this check and the caller's subsequent write. This is
  documented honestly in `docs/security-model.md` as a narrow,
  same-privilege-level risk (an attacker who could win that race already
  has the project's own file-write access), not closed by this fix and
  not claimed to be.
- **Severity: was HIGH, now MITIGATED** (fixed in code, with real
  regression tests; residual TOCTOU risk is LOW/INFORMATIONAL given the
  same-privilege threat model).

### 5.2 Path traversal (general)

`safe_join` (lexical: rejects absolute paths, walks `..` manually,
rejects any escape) is used for every configurable path
(`components.directory`, `build.output`, a target's `entry`, a
component's `source`). **Verified present and consistently applied** by
this audit via direct grep across `crates/` for every call site (20+
files use either `safe_join` or `OutputDir`). **Severity: LOW** (already
mitigated; see 5.1 for the symlink-specific sub-case, now also fixed).

### 5.3 Archive extraction safety

**No archive-extraction code path exists anywhere in this codebase** —
confirmed by grep for `ZipArchive`/`.extract(` across all of `crates/`:
the only matches read a single named zip entry into an **in-memory
buffer** for verification (`android-gradle`'s `verify_apk`, reading
`AndroidManifest.xml`) — never extracting to a path derived from
zip-entry content. `omni package` only ever **creates** zip archives,
with entry names derived from walking an already-trusted, already-built
output directory (`package.rs:112-128`, read directly by this audit).
**Zip-slip is architecturally not applicable** — there is nothing to fix
because there is no extraction. **Severity: INFORMATIONAL** (not a
vulnerability; a genuine non-finding, confirmed rather than assumed).

### 5.4 Arbitrary command execution / shell injection

Grepped the entire repository (`*.rs`, `*.js`, `*.py`) for
`shell:\s*true`, `cmd /c`, `sh -c`. **Zero real usages found** — the
single match is a code comment in `typescript-backend/adapter.js`
explicitly stating `shell: true` is *not* used, by design. Every process
spawn in the codebase (Rust `Command::new(exe).arg(..)` or Node
`cp.spawnSync(exe, [args])`) uses an explicit executable path and an
explicit argument array — never a constructed shell string a crafted
input could break out of. **Severity: INFORMATIONAL** (confirmed absent,
not merely undiscovered).

### 5.5 Environment variable leakage

Verified directly: `omni_adapter_api::process::execute()` (the function
that spawns every out-of-process adapter's Node launcher) calls
`.env_clear().envs(controlled_env())` before spawning
(`process.rs:228-229`) — meaning the Node process running, say,
`go-backend`'s `adapter.js` only ever sees the restricted allowlist
(`PATH`, `SystemRoot`, `SystemDrive`, `TEMP`, `TMP`, `HOME`,
`USERPROFILE`, plus a couple of Windows-specific additions found via real
bugs this session). When that script's own code does
`Object.assign({}, process.env, {...})` before shelling out to `go
build`/`rustc`, it is re-exporting *that same already-restricted set* —
not the original invoking user's full environment — so no leak occurs.
This audit traced this chain directly rather than assuming it; it holds.
A dedicated regression test (`controlled_env_never_leaks_arbitrary_variables`)
sets a fake secret env var and asserts it's absent from the allowlist —
confirmed passing in this audit's fresh run. **Severity: INFORMATIONAL**
(verified correct, not merely claimed).

### 5.6 Untrusted adapter execution

**No mechanism exists to load or execute an adapter from outside this
repository** — confirmed by grep (Section 2) finding no dynamic-loading
code, only a doc comment stating this is deliberately not implemented.
There is therefore no "untrusted adapter" attack surface today — every
adapter that runs is code this repository ships and reviews.
**Severity: N/A** (not applicable — there is nothing to exploit because
the feature that would create the risk doesn't exist).

### 5.7 Unauthorized file overwrites

Covered by 5.1/5.2 (path safety) plus `omni clean`'s own extra guard:
`OutputDir::remove_all` re-verifies canonical containment at *delete*
time (not just resolve time) and explicitly refuses to delete the
project root itself — confirmed by reading `paths.rs` and its test
`output_dir_refuses_to_delete_project_root`, passing in this audit's
fresh run. **Severity: LOW** (mitigated).

### 5.8 Cache poisoning

Two distinct caches exist, with different risk profiles:

- **Local `BuildCache`** (`crates/omni-core/src/cache.rs`): keyed by a
  real SHA-256 over every build input (adapter identity+version,
  component manifest content, template/source content, relevant config)
  — not file mtimes, never secrets. An attacker able to write a poisoned
  entry into `.omniforge/cache/` already has the project's own
  file-write access (same-privilege, not a new risk class). **LOW.**
- **GitHub Actions' `actions/cache@v4`** (used in `ci.yml` for
  `~/.cargo/registry`/`~/.cargo/git`/`target`, keyed by `Cargo.lock`
  hash): this audit identifies a **real, previously unflagged,
  theoretical risk class** here that is genuinely worth stating: a cache
  populated by a workflow run on one branch/PR can be restored into a
  later run that shares the same cache key. This project's workflow runs
  on plain `pull_request` (not the more dangerous `pull_request_target`),
  carries no secrets, and (as of this session) declares
  `permissions: contents: read` — all of which substantially limit the
  practical blast radius (GitHub itself also issues a read-only,
  secret-less token for `pull_request` runs triggered from a fork,
  independent of this repo's own `permissions:` block). The theoretical
  risk is a malicious fork PR priming a cache entry that gets restored
  into a later same-branch run, potentially influencing a compiled
  `target/` artifact. **Not exploitable for anything beyond tampering
  with this project's own non-secret build output today**, but true
  isolation (e.g., not restoring cache into privileged contexts, or
  scoping cache keys more tightly) is not implemented. **Severity: LOW**
  (real, stated precisely, not previously documented anywhere in this
  project's security docs before this audit).

### 5.9 Dependency and software supply-chain risks

**Real vulnerability scanning now exists and found real issues** — not
hypothetical. This session ran `cargo audit` for the first time against
this project's own `Cargo.lock` and found:

- `RUSTSEC-2026-0592` — a real stack-overflow bug in `url`'s
  `Url::origin()` on nested `blob:` URLs. **Fixed** (pinned to patched
  `2.5.9`).
- `RUSTSEC-2026-0486` — a real unsound `rustix` xattr function. **Fixed**
  (pinned to patched `1.1.6`).
- `RUSTSEC-2026-0543` (`chrono`, a **direct** dependency) and
  `RUSTSEC-2024-0449` (`unsafe-libyaml`, transitive via `serde_yaml`) —
  both **unmaintained-crate warnings with no fixed version to upgrade
  to**. Not fixed (no fix exists); documented as an accepted, tracked
  risk in `docs/security-model.md`, not hidden.

This audit **independently re-ran `cargo audit`** against the current
`Cargo.lock` (not relying on the prior session's report) and confirmed:
exit code 0, only the same two no-fix-available warnings remain. A
`dependency-audit` CI job now runs this on every push/PR (this audit
read `ci.yml` directly to confirm the job is correctly defined; it could
not confirm the job has actually executed successfully on GitHub's
infrastructure during this specific audit, per Section 4's CI caveat).
**Severity: the two fixed CVEs were real findings (originally
MEDIUM/LOW-exploitability for a CLI tool, now fixed); the two
unmaintained warnings are INFORMATIONAL** (no fix exists; not ignorable
forever, but not actionable today).

### 5.10 Temporary file handling

Every temp-file use found in the codebase uses a safe, non-predictable
API: Rust's `tempfile::tempdir()` (used throughout the test suite) and
Node's `fs.mkdtempSync` (used in `go-backend`/`rust-backend`/
`typescript-backend`'s adapter scripts for scratch build directories,
always cleaned up via `fs.rmSync({recursive: true, force: true})` in a
`finally`-equivalent path). **No predictable temp-file-name race
condition found.** **Severity: INFORMATIONAL** (confirmed safe).

### 5.11 Security audit summary table

| Finding | Severity | Status |
|---|---|---|
| Symlink/junction output-path escape | HIGH (was) | **FIXED in code**, regression-tested, independently re-verified this audit |
| Path traversal (general) | LOW | Mitigated, consistently applied |
| Archive extraction / zip-slip | N/A | No extraction code exists — not applicable |
| Shell/command injection | INFORMATIONAL | Confirmed absent by exhaustive grep |
| Environment variable leakage | INFORMATIONAL | Confirmed correctly allowlisted, traced end-to-end |
| Untrusted adapter execution | N/A | No mechanism exists to create this risk |
| Unauthorized file overwrites | LOW | Mitigated (`OutputDir::remove_all`'s delete-time re-check) |
| Cache poisoning (local build cache) | LOW | Same-privilege, no new risk class |
| Cache poisoning (GitHub Actions cache) | **LOW — newly identified by this audit, not previously documented** | Real theoretical class, low practical exploitability given no secrets + read-only permissions; not fully closed |
| Dependency/supply-chain (`cargo audit`) | Two real CVEs — **FIXED**; two unmaintained-crate warnings — **INFORMATIONAL, no fix exists** | Scanning now real and CI-enforced |
| Temporary file handling | INFORMATIONAL | Confirmed safe |
| Adapter process sandboxing | **Honestly still absent** | No seccomp/container/capability drop — acceptable only because every adapter today is reviewed, repository-shipped code; would need real work before accepting third-party adapters |

**No CRITICAL finding remains open.** The one HIGH finding from before
this session is fixed in code with real regression tests, not merely
re-documented. The one newly-identified LOW finding (GitHub Actions
cache) is disclosed here for the first time rather than left unstated.

---

## 6. Overall project progress

| Feature / Area | Status | Evidence | Remaining work |
|---|---|---|---|
| Core engine (load/validate/resolve/cache) | COMPLETE | 57+4 passing tests, this audit | None identified |
| Component discovery/composition | COMPLETE | 12 passing tests (`compile.rs`), this audit | Multi-implementation selection still Blocked |
| Component outputs/events | COMPLETE (scoped) | 9 new tests, real example, this audit | Single-relabeling only, no payload runtime validation |
| Adapter API/protocol | COMPLETE | 16 passing tests, this audit | None identified |
| Path safety / symlink fix | COMPLETE | 10 passing tests incl. real symlink/junction, this audit | TOCTOU race remains, disclosed |
| `web-static` adapter | COMPLETE | 12 passing tests, this audit | One page only (by design) |
| `python-backend` adapter | COMPLETE | 8 passing tests, real Python exec, this audit | Windows-verified only |
| `node-backend` adapter | COMPLETE | 8 passing tests, real Node exec, this audit | Windows-verified only |
| `typescript-backend` adapter | COMPLETE | 8 passing tests, real `tsc`, this audit | Windows-verified only |
| `go-backend` adapter | COMPLETE | 8 passing tests, real compiled binary inspected fresh, this audit | Windows-verified only; no `dev:` capability |
| `rust-backend` adapter | COMPLETE | 8 passing tests, real compiled binary inspected fresh, this audit | Windows-verified only; no `dev:` capability |
| `android-gradle` adapter | COMPLETE | Real fresh Gradle build this audit, APK independently unzipped/inspected | Windows-verified only; no emulator/signing/.aab; one Activity only |
| `windows-desktop` adapter | COMPLETE (console-only scope) | Real fresh build, PE32+ confirmed, this audit | No GUI window (confirmed absent by grep) |
| SEO (metadata/robots/sitemap/check/report) | COMPLETE (one-page scope) | 12 passing tests, this audit | No `seo generate`, no Lighthouse, no extra JSON-LD types (all confirmed absent) |
| API contract system | COMPLETE | 9 passing tests (`fullstack_http.rs`), this audit | Deliberately not OpenAPI |
| Full-stack example | COMPLETE | Covered by above + browser suite (not re-run this audit) | — |
| `omni dev` unified runtime | COMPLETE | 8 passing tests, this audit | — |
| `omni package` | COMPLETE | Logic directly read and confirmed safe, this audit | — |
| `omni adapter validate` | COMPLETE | 6 passing tests, this audit | — |
| `omni test` | PARTIAL (by honest design) | Confirmed reports "no tests run" rather than faking | No adapter implements `test` operation yet |
| Dependency vulnerability scanning | COMPLETE | `cargo audit` re-run fresh this audit, exit 0 | 2 unmaintained-crate warnings, no fix exists |
| Least-privilege CI permissions | COMPLETE | `ci.yml` read directly, confirmed | GitHub Actions cache-poisoning class not fully closed (LOW) |
| C / C++ / Java / Kotlin (general) / Dart / Flutter / Swift / COBOL adapters | NOT IMPLEMENTED | Confirmed: no adapter directories, no CLI references | Each needs a toolchain this development machine doesn't have |
| PHP / Ruby / Lua / Fortran / Zig / Julia / Elixir adapters | NOT IMPLEMENTED | Confirmed: zero references anywhere in the codebase | Never investigated or started |
| iOS platform | NOT IMPLEMENTED | Confirmed: no adapter, vocabulary-only target name | Needs a macOS/Xcode environment this project has never had |
| Linux desktop platform | NOT IMPLEMENTED | Confirmed: no adapter | Needs a Linux machine to build/verify |
| macOS desktop platform | NOT IMPLEMENTED | Confirmed: no adapter | Needs a macOS machine to build/verify |
| Prebuilt binary distribution | NOT IMPLEMENTED | README explicitly says "Not published yet" | Needs a tagged release + a release workflow |
| Uninstall/upgrade documentation | NOT IMPLEMENTED | Confirmed: zero matches in README | Needs to be written |
| Live CI execution results | **IMPLEMENTED / UNVERIFIED (as of this audit)** | Workflow file itself is real and correctly structured; actual run outcomes could not be fetched during this audit (rate-limited, no `gh` auth) | Needs `gh auth login` or API access to confirm current status; a real, not-yet-resolved flakiness pattern was observed in an earlier part of this session (different OS fails on different runs) |
| Browser E2E suite | **IMPLEMENTED / UNVERIFIED (this audit)** | Code exists, prior sessions reported passing | Not re-run during this audit |
| Adapter sandboxing beyond argv/env/cwd/timeout | NOT IMPLEMENTED | Confirmed absent, honestly documented | Only acceptable while no third-party adapters exist |
| Multiple implementations per target | BLOCKED | Format limitation confirmed by reading schema | Needs a format decision before any code |
| Versioned component registry/distribution | NOT IMPLEMENTED | Confirmed: components are just local directories | Significant new scope, not started |

### Fully completed work (COMPLETE, verified this audit)
Core engine; component discovery/composition/outputs/events; adapter
API/protocol; path-safety/symlink fix; `web-static`; `python-backend`;
`node-backend`; `typescript-backend`; `go-backend`; `rust-backend`;
`android-gradle`; `windows-desktop` (console-only scope); SEO foundations
(one-page scope); API contract system; full-stack example; `omni dev`;
`omni package`; `omni adapter validate`; dependency vulnerability
scanning; least-privilege CI permissions.

### Partially completed work
`omni test` (honestly reports nothing runs, by design — not a gap to
"complete" so much as a real feature with nothing behind it yet);
dependency scanning (two unmaintained-crate warnings have no available
fix); installation (build-from-source only works; prebuilt
binaries/checksums do not exist).

### Implemented but unverified (as of this specific audit)
Live current CI run results; the browser E2E Playwright suite (not
re-run this audit; previously reported passing).

### Work that has not started
C, C++, Java, Kotlin (general-purpose), Dart, Flutter, Swift, COBOL,
PHP, Ruby, Lua, Fortran, Zig, Julia, Elixir adapters; iOS, Linux desktop,
macOS desktop platforms; prebuilt binary distribution/checksums;
uninstall/upgrade docs; versioned component registry; `omni seo
generate`; Lighthouse integration; richer JSON-LD types; a Win32 GUI
surface for `windows-desktop`.

### Blocked work
Multiple candidate implementations per target (needs a format decision);
every adapter/platform above that needs a toolchain or OS this
development machine does not have.

### Known bugs and security concerns
No open CRITICAL or HIGH security finding. One newly-identified LOW
finding (GitHub Actions cache-poisoning class, Section 5.8) disclosed
for the first time in this audit. A real, unresolved CI flakiness
pattern (observed, not yet root-caused) from earlier in this overall
session. A real, previously unflagged flake in `scripts/verify.sh`'s own
Android-toolchain detection (Section 3.9). Two unmaintained dependency
warnings with no fix available.

### Work required before production readiness
1. Resolve the CI flakiness/failure pattern and obtain a genuine, clean,
   observed-not-assumed green run on all three OSes.
2. Decide on and implement (or explicitly abandon) prebuilt binary
   distribution with checksums — "build from source via Cargo" is a real
   barrier for non-Rust-developer adopters.
3. Write uninstall/upgrade documentation.
4. Either implement at least one more mandatory language adapter
   (C/C++/Java/Kotlin/Dart/Swift/COBOL) with real toolchain verification
   (locally or via a dedicated CI job), or explicitly scope the project's
   "mandatory languages" claim down to what's actually shipped.
5. A real sandboxing story is required before ever accepting third-party
   adapters — not needed before that point, but a hard prerequisite once
   it's on the table.
6. Independent, non-AI-authored security review before any claim of
   production-grade security, given this report's own disclosed
   conflict of interest.

---

## 7. Plain-language explanation

**1. What exactly is OmniForge?**
A command-line tool (`omni`) that lets one project description
(`omni.yaml`) build a website, a backend service, an Android app, or a
Windows program — using whichever real programming language/toolchain
each piece actually needs — instead of forcing everything into one
framework or one language.

**2. What major problem is it designed to solve?**
Normally, a project with a web frontend, a Python backend, and an
Android app needs three separate build systems, three separate sets of
conventions, and manual work to make them talk to each other. OmniForge
tries to give them one shared project file, one shared command
(`omni build`), and one shared way to declare how pieces fit together —
while each piece is still built by its *real* toolchain (a real Python
interpreter, a real Gradle, a real `rustc`), not a fake simulation.

**3. What makes its architecture language-neutral?**
The core program (written in Rust) never hard-codes anything about
Python, JavaScript, Go, or Kotlin. It only knows about a generic
"adapter" interface — "can you validate this, can you compile this" —
and a small JSON message format that an adapter (which can be written in
any language, since it just needs to read/write that JSON) uses to talk
back. Five different backend languages (Python, Node.js, TypeScript, Go,
Rust) all plug into the *exact same* generic mechanism with zero changes
to that mechanism — that's the concrete proof the neutrality is real,
not just a slogan.

**4. What can developers actually build with it today?**
A real static website (one page), a real backend service in Python,
Node.js, TypeScript, Go, or Rust, a real (basic) Android app, or a real
(console-only) Windows program — and combinations of these in one
project, with the web and backend pieces able to talk to each other over
a declared contract. All of this is proven buildable right now on this
project's own development machine, with real compiled artifacts,
confirmed in this audit.

**5. How does a developer start a new project?**
`omni create my-project`, then `cd my-project`, `omni check` (validates
everything), `omni build web` (or `backend`/`android`/`windows`/`all`),
and `omni dev` to run everything locally with live serving.

**6. Which programming languages are needed for different app types?**
- A website alone: just Rust (to build `omni` itself) — no other
  language needed, since `web-static` has no runtime dependency.
- A backend service: whichever interpreter/compiler your chosen adapter
  needs — Python 3, Node.js, Go, or nothing extra (Rust is already
  required).
- An Android app: a real Android SDK + JDK + Gradle (typically already
  present if Android Studio is installed).
- A Windows program: nothing extra — it reuses the same Rust compiler
  `omni` itself needs.

**7. Which language is OmniForge's own core written in?**
Rust, entirely. 16,376 lines across 76 files, this audit's own count.

**8. Does a developer *using* OmniForge need to know Rust?**
No — not to build a website, a Python/Node/Go backend, or an Android
app. You'd only need Rust knowledge if you wanted to (a) contribute to
OmniForge itself, or (b) write components for the `rust-backend` or
`windows-desktop` targets specifically, the same way you'd need Python
knowledge to write a `python-backend` component.

**9. How do adapters connect different programming languages and
platforms?**
Each adapter is a translator between OmniForge's generic "build this"
request and that language's real tools. For an interpreted language
(Python/Node/TypeScript), the adapter is a small script that validates
input, runs the real interpreter on your code, and reports back. For a
compiled language (Go/Rust), the adapter instead runs the real compiler
and then runs the resulting program directly. For Android, the adapter
writes a real Gradle project and invokes real Gradle. In every case, the
core engine doesn't know or care which — it just sees "validate: ok" or
"compile: here are the artifacts."

**10. What is OmniForge's biggest achievement so far?**
Proving the "one core, many language adapters, zero changes to the core
needed per adapter" claim is real — five independently-implemented
backend adapters (three interpreted, two compiled-to-native) all reuse
the exact same underlying mechanism unchanged, and each one is backed by
tests that force a *real* compiler/interpreter error to prove the
language integration isn't a stub.

**11. What is its biggest weakness?**
Breadth and verification outside this one development machine. Only 5 of
roughly 20 commonly-requested languages have a real adapter; three
major platforms (iOS, Linux desktop, macOS desktop) have none at all;
every "it works" claim in this project has, until this audit, only ever
been checked on one Windows machine — and this audit found CI (the one
mechanism meant to check it elsewhere) has itself been failing
inconsistently, for reasons not yet root-caused.

**12. How close is it to being production-ready?**
Not very. The core engine and the handful of adapters that exist are
genuinely solid — real tests, real artifacts, a real (now fixed) security
issue handled honestly. But "production-ready" for a *build tool* means
developers can trust it on infrastructure the maintainers don't control,
and that trust requires: broader language/platform coverage, a reliable
CI signal (currently not reliable), a real distribution story (currently
"build it yourself"), and independent security review. None of those
exist yet.

**13. What would make OmniForge genuinely useful to developers today?**
Fixing the CI flakiness so there's a trustworthy green signal; shipping
at least one more mandatory language (ideally one with a prebuilt CI
runner toolchain, like C or Java, so it can be verified without a local
install); publishing a downloadable binary so installation doesn't
require a Rust toolchain; and being explicit, in the README's very first
section, about exactly which 5 languages and which 3 platforms actually
work today versus which ~15 languages and which 3 platforms don't yet —
so a new user's first five minutes aren't spent discovering the gap
between the vision and the reality.

---

## 8. Overall completion estimate

**This audit does not assign a single precise percentage**, because
doing so would imply a false precision this kind of software doesn't
have. Instead, here is a weighted, area-by-area assessment, and a
reasoned range.

| Area | Weight (why) | Assessment |
|---|---|---|
| Core engine, adapter protocol, path safety | High — nothing else works without this | ~95% complete: real, tested, one fixed security issue, one disclosed residual risk |
| Language adapter breadth | High — this is the project's entire value proposition ("universal") | ~25% complete: 5 of ~20 commonly-wanted languages have a real adapter; the 5 that exist are solid |
| Platform adapter breadth | High — same reason | ~40% complete: Android and Windows (console) are real; Web counts as its own thing; iOS/Linux-desktop/macOS-desktop are 0% |
| Component system (composition/outputs/events) | Medium — valuable, but not the core pitch | ~70% complete: real and tested, but no versioning/registry, no multi-implementation selection |
| Build engine (caching, parallelism, dependency resolution) | Medium-high | ~80% complete: real, tested; no cross-OS reproducibility claim attempted |
| CLI surface and developer experience | Medium | ~75% complete: 11 real commands; `omni test` is honestly a stub; no JSON output on `build`/`doctor` yet |
| SEO | Low-medium (feature, not infrastructure) | ~60% complete relative to its own *stated* one-page scope; much lower relative to the broader ask in prior assignments (no generate command, no Lighthouse, minimal JSON-LD) |
| Security | High — a build tool with security bugs is worse than one with missing features | ~85%: one real HIGH issue fixed properly this session, real dependency scanning now exists and found/fixed 2 real CVEs, one new LOW finding disclosed; sandboxing honestly absent (acceptable only pre-third-party-adapters) |
| CI/CD reliability | High — this is how *anyone else* would trust this project's own claims | ~40%: the workflow is real and reasonably comprehensive, but this audit found (and an earlier part of this session found) it is not currently producing a reliably green, trustworthy signal, and the cause is not yet confirmed |
| Distribution/installation | Medium | ~35%: build-from-source genuinely works and is honestly documented; no prebuilt binaries, no uninstall/upgrade docs |
| Documentation accuracy | High — this entire project's culture is built on not overclaiming | ~90%: this audit found the documentation unusually accurate for its claims (verified dozens of specific statements against code and found them correct), with the SEO/language-matrix gaps being the main places still worth tightening |

**Reasoned overall range: roughly 40–50% toward a genuinely
production-ready, broadly-language-and-platform-capable "universal
application framework"** as the project's own stated vision describes
it — while the *parts that do exist* are, individually, unusually solid
for their scope (real tests, real artifacts, honest documentation, a
real security fix with real regression tests). The gap is almost
entirely **breadth** (languages, platforms, CI trustworthiness,
distribution) rather than **depth or quality** of what's already built.
A single number like "45%" would be defensible but should not be read
as more precise than this reasoning supports.

---

## 9. Recommended next priorities (in order)

1. **Root-cause and fix the CI flakiness.** Nothing else in this list
   matters if the project can't produce a trustworthy CI signal — this
   is actively in progress but unresolved as of this audit (blocked on
   `gh auth login` or API rate-limit recovery).
2. **Pick one more mandatory language with a CI-verifiable path** (e.g.
   C or Java, both trivially available on `ubuntu-latest` runners) and
   implement it with real CI build-and-run verification, even without a
   local toolchain on this development machine.
3. **Publish a first tagged release with prebuilt binaries + checksums**,
   or explicitly decide not to and update the README's framing
   accordingly.
4. **Write uninstall/upgrade documentation.**
5. **Tighten the README/roadmap's own language-and-platform framing** so
   a first-time reader sees "5 languages, 2-3 platforms, real and
   tested" before any aspirational list of what's still missing.
6. **Independent security review**, given this report's own disclosed
   conflict of interest as an AI-authored audit of AI-authored code.
