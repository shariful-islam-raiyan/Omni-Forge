# OmniForge — Implementation Progress Log

Chronological log of this continuous-execution session's work. Newest
entries at the top. Each entry: what was attempted, what actually
happened, and the commit it landed in (if any).

## Continuation session (2026-11-29/30), starting from commit `30e3b16`

### Milestone: `rust-backend` adapter, compiling to a native executable
Rust was explicitly named as a mandatory language adapter in this
continuation assignment, and — unlike every other still-missing adapter
(C/C++/Java/Kotlin/Dart/Swift/COBOL, each needing a toolchain this
machine doesn't have) — `rustc` is already this entire project's own
hard dependency, so this needed zero new install and zero new CI
configuration. Cloned `go-backend`'s architecture exactly (same
Node.js-launched wire-protocol script shape, since `ProcessAdapter`
still needs an interpreter to run the adapter script itself; same
compile-to-native-then-execute-directly inner shape): added
`adapters/rust-backend/{adapter.yaml,adapter.js}`, wired it in via
`crates/omni-cli/src/adapters/rust_backend.rs` (mirrors
`go_backend.rs`), registered it in `registry.rs`. `validate` runs
`rustc --edition 2021 --crate-type bin --emit=metadata` to a discarded
temp path; `compile` runs `rustc --edition 2021 -O -o <binary>
<source>` for real, then executes the compiled binary directly.

Added `examples/hello-rust` (mirrors `hello-go`'s project layout). Its
one component source (`service.rs`) is deliberately dependency-free: a
single `.rs` file compiled directly by `rustc`, with no `cargo`/
`Cargo.toml`, has no package-manager step to pull in `serde_json`, so it
hand-rolls the small amount of JSON field extraction its own known
`run-config.json` shape needs. Manually verified against the real
compiled CLI: `omni check` → OK, `omni build backend` → SUCCESS, the
produced `dist/backend/app/service.exe` confirmed via `file` to be a
genuine `PE32+ executable for MS Windows ... x86-64`, and
`dist/backend/output.txt` contains the exact expected greeting repeated
the configured number of times.

Added `crates/omni-cli/tests/rust_backend_adapter.rs` (8 tests, mirrors
`go_backend_adapter.rs`), notably
`a_genuine_type_error_fails_both_validate_and_compile` — a real Rust
type error (a string literal assigned to an `i32`) fails both
`validate` and `compile` with a genuine `rustc` diagnostic, proving real
compilation happens, not a stub. Unlike `go_backend_adapter.rs`, these
tests carry no toolchain-presence guard around the real-compile paths,
since `rustc` is already an unconditional dependency of this workspace's
own build.

Extended `scripts/verify.sh` and `.github/workflows/ci.yml`'s shared gate
with a real `hello-rust` build-and-run check across the existing
`ubuntu-latest`/`windows-latest`/`macos-latest` matrix — no new install
step needed since every runner in that matrix already installs Rust for
the core workspace. Validated the edited `ci.yml` as syntactically
correct YAML via this project's own `serde_yaml` dependency (temporary
test, removed after confirming) before committing.

Added [ADR 0017](docs/decisions/0017-rust-backend-adapter.md). Updated
`README.md`/`docs/roadmap.md` adapter tables and the mandatory-adapters
summary (Rust moved out of the "not started" list).

Verification: `cargo build --workspace` / `cargo fmt --all -- --check` /
`cargo clippy --workspace --all-targets --all-features -- -D warnings`
all clean. `cargo test --workspace`: 199 passing, 0 failed (191 before
this milestone; the delta is exactly the 8 new tests above).
`bash scripts/verify.sh`: all checks passed, including the new
`hello-rust` build.

### Milestone: real code-level fix for the symlink/junction escape
The prior session's commit `4154727` added a real adversarial test
proving the escape, then "fixed" it by narrowing the module doc comment
to accurately describe the gap rather than closing it — correct and
honest as far as it went, but the assignment driving this continuation
session explicitly calls out that a documentation correction is not a
security fix. Reproduced the exact vulnerability first (it was real:
`OutputDir::join`, the function every adapter calls before writing a
build artifact, forwarded straight to lexical-only `safe_join`, which
performs no `fs::canonicalize`/symlink resolution at all). Fixed it in
code: added `omni_core::paths::safe_join_resolving_symlinks`, which walks
the relative path one component at a time and, for every component that
already exists on disk, checks via `fs::symlink_metadata` whether it's a
symlink (on Windows, this also catches directory junctions, which are
reparse points) and — if so — canonicalizes it and rejects the join if
the real target escapes the canonical root. Wired it into the three real
write paths: `OutputDir::join` (used by `web-static`, `windows-desktop`,
`android-gradle`, every `ProcessAdapter` backend), the dev server's
per-request path resolution in `crates/omni-cli/src/http.rs` (also now
canonicalizes its serve root at startup instead of assuming the caller
did), and `omni package`'s target/zip path resolution in
`crates/omni-cli/src/commands/package.rs`. Left plain `safe_join`
unchanged (still lexical-only) since it's intentionally used in a few
places where `base` isn't yet guaranteed to exist/be canonical (e.g.
before `OutputDir::resolve` creates the output directory) — documented
that distinction precisely in `paths.rs`'s module doc comment instead of
conflating the two functions' guarantees.

Added three new adversarial tests, all of which exercised the *real*
escape/non-escape on this machine (none hit the "skipping: elevation
required" path):
- `output_dir_join_rejects_a_symlink_escape` — creates a real symlink
  inside a project's output root pointing outside it, confirms
  `OutputDir::join` now returns `Err` instead of a path that would write
  outside the root.
- `output_dir_join_rejects_a_windows_junction_escape` (`cfg(windows)`) —
  same thing via a real `mklink /J` directory junction, which needs no
  Developer Mode or elevation, making it the realistic unprivileged
  Windows attack vector (unlike `symlink_dir`, which does need
  elevation/Developer Mode and is what the prior session's test used).
- `output_dir_join_allows_a_symlink_that_stays_inside_root` — a symlink
  that doesn't escape must still be allowed; the fix must not break
  ordinary internal structure.

Updated `docs/security-model.md` (the "Path containment" and "What's
explicitly NOT implemented" sections) and `docs/roadmap.md`'s status
table to describe the real fix precisely, including the honestly-stated
residual risk this does *not* close: a TOCTOU race where a component is
swapped for a symlink between this check and the caller's actual
`fs::write`/`fs::create_dir_all`. Closing that fully would need OS-level
`openat`/`O_NOFOLLOW`-style resolution, which this project does not
implement; the risk remains narrow and same-privilege-level (an attacker
who can win that race already has your own file-write access), not a new
privilege escalation.

Verification: `cargo build --workspace` / `cargo fmt --all -- --check` /
`cargo clippy --workspace --all-targets --all-features -- -D warnings`
all clean. `cargo test --workspace`: 191 passing, 0 failed (188 before
this milestone; the delta is exactly the 3 new tests above).
`bash scripts/verify.sh`: all checks passed (Android skipped this run —
see `IMPLEMENTATION_STATUS.md`'s test-baseline note on why; unrelated to
this fix).

### Milestone: component outputs, sibling output references, and a real event-attribute contract
Addressed the assignment's explicit "component outputs and events remain
unconsumed" callout. Designed and implemented against the exact same
bounded-substitution bar ADR 0003/0010 already set — no new execution
model. Outputs: `interface.outputs.<name>.value` must be exactly one
`{{input_name}}` placeholder naming a declared input (validated in
`components.rs::discover_components`, new helper
`extract_single_placeholder`, `E-COMPONENT-OUTPUT-INVALID-REFERENCE`).
Sibling output references: a composed slot's `inputs` may contain
`${other_slot.output}`; `render_component` now computes each
component's own outputs right after input validation, topologically
orders sibling slots via a new `order_compose_slots` (real DFS, cycle
detection → `E-WEB-COMPOSE-OUTPUT-CYCLE`, dangling reference →
`E-WEB-COMPOSE-OUTPUT-NOT-FOUND`) before rendering any of them, and
returns a new `RenderedComponent { html, outputs }` instead of a bare
`String` so a grandparent can keep consuming further up the tree. Events:
`interface.events` + `{{on:name}}` in a template expands to a real
`data-omni-event="name"` attribute — implemented by seeding the
*existing* `values`/`declared` maps `template.rs` already uses, with
zero changes to `template.rs` itself; an undeclared event name is caught
by that module's pre-existing "undeclared placeholder" check.

Added `examples/component-contracts-demo` (`ui.badge` → output →
`ui.caption`'s input; `ui.button`'s declared `click` event), verified
against the real compiled CLI: `omni build web` → the real
`dist/web/index.html` contains `<p class="caption">Currently showing:
Featured</p>` (proving the cross-slot output flow) and `<button
class="refresh" data-omni-event="click">Refresh</button>` (proving the
event attribute). Found and fixed one real authoring mistake while
building the example: the page template initially nested a full
`<!doctype html>` document inside the adapter's own HTML shell (templates
are body fragments only, per `examples/hello-web`'s own convention) —
caught by actually running the build and reading the output, not by
inspection alone.

Added 4 tests to `crates/omni-core/src/components.rs` (output-value
validation, `extract_single_placeholder` unit test) and 5 to
`crates/omni-web-adapter/tests/compile.rs` — notably
`a_sibling_slot_can_reference_another_slots_declared_output`, which
deliberately names the dependent slot `a_caption` and the depended-on
slot `z_badge` so plain `BTreeMap` alphabetical iteration would visit
the dependent slot first if the topological sort weren't real; all pass.
Added [ADR 0018](docs/decisions/0018-component-outputs-and-events.md),
stating explicitly what this is *not* (no JS execution, no runtime
payload validation, no versioned component registry) in the same breath
as what it is, consistent with this project's documentation culture.

Verification: `cargo build --workspace` / `cargo fmt --all -- --check` /
`cargo clippy --workspace --all-targets --all-features -- -D warnings`
all clean. `cargo test --workspace`: 208 passing, 0 failed (199 before
this milestone). `bash scripts/verify.sh`: all checks passed, including
the new example's build-and-grep check.

### Milestone: CI investigation — commit `ee3a514`
The assignment explicitly requires observing real CI results, not
assuming them. This environment has no `gh` CLI and no credentials, so
used the GitHub REST API directly through the `WebFetch` tool (which
proxies through different infrastructure than this sandbox's own
outbound network, which turned out to matter — see below) against
`api.github.com/repos/.../actions/runs`, `.../jobs`, and
`.../check-runs/{id}/annotations` — all public, unauthenticated
endpoints for this public repository.

**Finding**: CI has genuinely been running on every push since at least
commit `1e564f9`, and has **failed** the shared `fmt, clippy, test,
build` job's "Unit + integration tests" step on `ubuntu-latest` and/or
`macos-latest` on *every single run checked*, including runs triggered
by commits made earlier in this very session (the symlink-escape fix,
the `rust-backend` adapter). This directly contradicts the prior
session's "configured, not yet observed to run" framing — it was
observable, it simply wasn't checked. `fmt`/`clippy`/toolchain-install
steps all pass; only the actual `cargo test --workspace` run fails, with
no detail beyond GitHub's generic "Process completed with exit code
101" exit-code annotation (Rust's own "at least one test failed" exit
code). Raw job logs need authentication (`/actions/jobs/{id}/logs`
returned 403 even for this public repo), so the specific failing test
name is not yet known.

Installed GitHub CLI (`winget install --id GitHub.cli -e --silent`,
official publisher) for reliable future access — `gh` itself works but
needs `gh auth login` (interactive OAuth/device-code flow), which only
the user can run; asked them to, via `! gh auth login`, pending at last
check. Also hit the unauthenticated public API's own rate limit
mid-investigation (a 403 from `WebFetch` itself, distinct from the
log-access 403), confirming `gh` auth is worth having regardless of this
specific investigation.

As an interim, pushed a diagnostic-only `ci.yml` change: the "Unit +
integration tests" step now tees `cargo test --workspace`'s output,
and — only on failure — extracts the real `failures:` section and any
`panicked at` lines, re-emitting them as `::error::` workflow-command
annotations, which **do** show up via the public, unauthenticated
`check-runs/{id}/annotations` endpoint (confirmed working for the
generic exit-code annotation already). Validated as syntactically
correct YAML via this project's own `serde_yaml` dependency (temporary
test, removed after confirming) before pushing. This is explicitly
temporary and will be reverted once the real failing test is identified
and fixed — tracked as this session's top-priority next task.

## In progress / next up

- **Go toolchain installation attempt**, via
  `winget install --id GoLang.Go -e --silent` (official GoLang publisher,
  free, no credentials needed — matches the assignment's "if safe and
  practical" allowance). Running in the background as of this update; if
  it succeeds, the next real milestone is a `go-backend` adapter
  (compile-then-run, similar shape to `typescript-backend`'s `tsc`
  compile step, but producing a native executable rather than running
  through an interpreter). If it fails or doesn't complete in reasonable
  time, this is recorded honestly in `IMPLEMENTATION_BLOCKERS.md` rather
  than silently abandoned.

## Completed

### Milestone: CI matrix expansion — commit `aaae489`
Added `macos-latest` to the main CI job's matrix and Node.js to that same
job. Added explicit build/verify steps for `hello-node`/`hello-typescript`/
`omni seo check web`. Validated as syntactically correct YAML using the
project's own `serde_yaml` dependency before committing. Not yet observed
to actually execute — this environment has no way to trigger or watch a
GitHub Actions run.

### Milestone: real adversarial security tests — commit `4154727`
Added a real (not hypothetical) test that creates an actual symlink
inside a trusted base directory pointing outside it, proves `safe_join`
accepts the resulting path (it performs no symlink resolution), and
confirms a real file write through it lands outside the trusted base —
this directly contradicted `paths.rs`'s own module doc comment, which was
fixed to state the precise, narrower scope. Documented as a real,
confirmed, same-privilege-level residual risk in
`docs/security-model.md`. Also added a zip-entry path-safety regression
test for `omni package`. 165/165 tests pass.

### Milestone: SEO foundations — commit `bab936d`
Optional `seo:` block in the web app manifest producing real metadata
(description, canonical, Open Graph, robots), `robots.txt`,
`sitemap.xml` (only with `seo.site_url` configured — honestly skipped
otherwise), and a minimal `WebSite` JSON-LD block. New `omni seo check`/
`omni seo report` commands doing real string-based heuristic checks
against built HTML (documented as a heuristic, not a full parser).
Scoped honestly to `web-static`'s real one-page output — no claim of
multi-page SEO, SSR/SSG, or richer schema.org types without real backing
data. 163/163 tests pass at this point.

### Milestone: implementation tracking files — commit `acc99fa`
This file and its three companions, created per the assignment's
explicit request for session-continuity tracking.

### Milestone: `typescript-backend` adapter — commit `ce3dbd0`
Real `tsc --noEmit`/`tsc --strict` type-checking before execution, proven
by a test where a genuine `TS2322` type error fails the build. Found and
fixed a real Windows bug (Node refuses to spawn `.cmd` files without
`shell: true`, which this project never uses) by invoking npm's bundled
`npx-cli.js` directly with `node` instead. 156/156 tests pass.

### Milestone: parallel build scheduling — commit `65aeef3`
`omni.yaml`'s previously-inert `build.parallel` field now genuinely
builds independent targets on separate OS threads (`std::thread::scope`)
when `true`; default (`false`) is byte-for-byte unchanged. Proven with
two genuinely different, concurrently-running adapters
(`web-static` + `node-backend`). 148/148 tests pass at this point.

### Milestone: `node-backend` adapter — commit `21ed9fb`
Second out-of-process `backend`-target adapter (first new adapter added
in this continuous session, carried over from the previous session's
final commit). Found and fixed a real Windows bug: canonicalized
(`\\?\`-prefixed) paths broke Node's own module resolution for a child
process's main script. 146/146 tests pass at this point.

## Decisions made along the way (not asked, judgment calls — flagging for review)

- Given this mega-assignment's scope (12 language adapters, 6 platform
  adapters, full SEO/security engines, cross-OS CI — realistically a
  multi-week effort) vastly exceeds what a single session can honestly
  deliver with real toolchain-backed verification, chose to execute
  continuously through *real, individually verified* milestones in
  priority order (reusing the project's own stated `ROADMAP.md`
  priorities first) rather than attempt shallow/fake coverage of
  everything at once. This directly follows the assignment's own "no fake
  implementations" rule, which a breadth-first shallow pass would violate.
- Prioritized adapters/features buildable with the toolchains actually
  present on this machine (Rust, Node+npm, Python via `py`, Android via
  Android Studio's bundled SDK/JDK/Gradle) over ones that would require
  installing new toolchains or faking verification — then, once those
  were exhausted, attempted installing one more toolchain (Go) per the
  assignment's own explicit permission to do so when safe.
- Each milestone: implemented, tested (including negative/adversarial
  tests), fmt+clippy clean, full `cargo test --workspace` + `verify.sh`
  run, documented (CHANGELOG, README status tables, docs/roadmap.md, a
  numbered ADR where warranted), committed separately, and pushed — per
  the assignment's own Part 2 continuous-execution loop.
- Could not use `gh` CLI (not installed in this environment) to monitor
  the CI run this session's changes trigger — flagged explicitly rather
  than claiming "CI verified" without evidence.
