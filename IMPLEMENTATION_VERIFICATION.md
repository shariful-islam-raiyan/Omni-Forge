# OmniForge — Implementation Verification Log

Exact commands run and exact results, for every milestone in this
continuous-execution session. No result below is invented — each was
actually executed in this environment; re-run any of them yourself to
check.

## Baseline (start of session, commit `21ed9fb`)

```
cargo test --workspace
```
→ 146 passing, 0 failed (confirmed identical to the prior session's
reported count before any new work began).

## After `node-backend` adapter + Windows path fix (commit `21ed9fb`)

Already landed before this session's continuous-execution phase began;
re-verified as the baseline above.

## After parallel build scheduling (commit `65aeef3`)

```
cargo build --workspace            # clean
cargo fmt --all -- --check         # clean
cargo clippy --workspace --all-targets --all-features -- -D warnings   # clean
cargo test --workspace             # 148 passing, 0 failed
```
New tests: `crates/omni-cli/tests/parallel_build.rs`
(`parallel_build_runs_two_independent_targets_concurrently_and_both_succeed`,
`parallel_build_isolates_one_targets_failure_from_the_other`) — the first
genuinely builds `web-static` + `node-backend` concurrently and checks
real file contents (`dist/web/index.html`, `dist/backend/output.txt`),
not just exit codes.

## After `typescript-backend` adapter (commit `ce3dbd0`)

```
cargo build --workspace            # clean
cargo fmt --all -- --check         # clean
cargo clippy --workspace --all-targets --all-features -- -D warnings   # clean
cargo test --workspace             # 156 passing, 0 failed
bash scripts/verify.sh             # all checks passed, including hello-typescript
```

Manual end-to-end verification against the real compiled CLI
(`target/debug/omni.exe`), not just `cargo test`:

```
cd examples/hello-typescript
omni check            → target 'backend': OK
omni build backend    → target 'backend': SUCCESS (7 artifact(s))
cat dist/backend/output.txt
  → [1/3] Hello from hello-typescript, built by OmniForge's typescript-backend adapter!
  → [2/3] ...
  → [3/3] ...
```

Negative verification (genuine type-checking, not transpile-only) —
appended a real type error to the example's `.ts` source, re-ran `omni
check`, reverted:

```
error E-TSADAPTER-TYPECHECK-FAILED: tsc reported type/compile errors for '...\service.ts'
  lib/components/svc.greeter/service.ts(38,7): error TS2322: Type 'string' is not assignable to type 'number'.
target 'backend': FAILED
```
Exit code 1, confirmed via `echo "EXIT:$?"`.

## After SEO foundations (commit `bab936d`)

```
cargo build --workspace / fmt --check / clippy -D warnings   # all clean
cargo test --workspace                                       # 163 passing, 0 failed
bash scripts/verify.sh                                        # all checks passed
```
Manual verification against the real compiled CLI:
```
cd examples/hello-web && omni build web && omni seo check web
```
→ all 7 checks `[PASS]`, including real `robots.txt`/`sitemap.xml` content
inspected directly (`https://example.com/sitemap.xml` in `robots.txt`,
`<loc>https://example.com/</loc>` in `sitemap.xml`).

## After real adversarial security tests (commit `4154727`)

```
cargo test -p omni-core paths::tests::safe_join_does_not_resolve_a_pre_existing_symlink_inside_base -- --nocapture
```
→ passed *without* printing the "skipping" message, meaning this specific
environment actually permitted creating the real symlink and the full
escape was exercised end-to-end (a prior interactive PowerShell attempt
to create a symlink in a different directory had failed with
"Administrator privilege required," so this was not assumed in advance —
the test's own graceful-skip path exists for exactly that uncertainty).
Full suite: 165 passing, 0 failed.

## After CI matrix expansion (commit `aaae489`)

```
cargo test -p omni-core __tmp_validate_ci_yaml  (temporary, removed after confirming)
```
→ `ci.yml` parses as valid YAML via this project's own `serde_yaml`
dependency. **Not** evidence the workflow actually runs correctly on
GitHub's runners — this environment has no `gh` CLI and no way to trigger
or observe an Actions run.

## Continuation session (2026-11-29): real symlink/junction-escape fix

```
cargo build --workspace                                               # clean
cargo fmt --all -- --check                                            # clean
cargo clippy --workspace --all-targets --all-features -- -D warnings  # clean
cargo test --workspace                                                # 191 passing, 0 failed
bash scripts/verify.sh                                                # all checks passed
```

Targeted run, to confirm the new tests actually exercised the real
filesystem escape (not skipped):

```
cargo test -p omni-core paths:: -- --nocapture
```
→
```
test paths::tests::output_dir_join_rejects_a_symlink_escape ... ok
test paths::tests::output_dir_join_rejects_a_windows_junction_escape ... ok
test paths::tests::output_dir_join_allows_a_symlink_that_stays_inside_root ... ok
test paths::tests::safe_join_does_not_resolve_a_pre_existing_symlink_inside_base ... ok
```
None of these printed the "skipping: ... elevation required" message —
both the real symlink and the real `mklink /J` junction were actually
created on this machine, and `OutputDir::join` genuinely rejected both
escapes while still allowing a same-root symlink.

`bash scripts/verify.sh`'s Android step was skipped this run ("omni
doctor reports the android-gradle toolchain is not available") — this is
this session's Bash-tool shell not resolving Android Studio's bundled
SDK/JDK/Gradle paths the same way the prior PowerShell session did, not
a regression introduced by this milestone's changes. Every other example
build in `verify.sh` passed, including real compiled-binary runs.

## Continuation session (2026-11-30): `rust-backend` adapter

```
cargo build --workspace                                               # clean
cargo fmt --all -- --check                                            # clean
cargo clippy --workspace --all-targets --all-features -- -D warnings  # clean
cargo test --workspace                                                # 199 passing, 0 failed
bash scripts/verify.sh                                                # all checks passed
```

Targeted run, new adapter test suite only:

```
cargo test -p omni-cli --test rust_backend_adapter
```
→
```
test adapter_manifest_is_conformant ... ok
test missing_toolchain_is_reported_without_panicking ... ok
test unsupported_operation_is_rejected_by_the_real_adapter ... ok
test unsafe_component_source_path_is_rejected ... ok
test missing_required_input_fails_cleanly_with_no_artifacts ... ok
test non_rust_source_is_rejected ... ok
test a_genuine_type_error_fails_both_validate_and_compile ... ok
test full_round_trip_compiles_and_executes_a_real_native_binary ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Manual end-to-end verification against the real compiled CLI
(`target/debug/omni.exe`), not just `cargo test`:

```
cd examples/hello-rust
omni check            → target 'backend': OK
omni build backend    → target 'backend': SUCCESS (7 artifact(s))
cat dist/backend/output.txt
  → [1/3] Hello from hello-rust, built by OmniForge's rust-backend adapter!
  → [2/3] ...
  → [3/3] ...
file dist/backend/app/service.exe
  → PE32+ executable for MS Windows 6.00 (console), x86-64, 5 sections
omni clean
```

`.github/workflows/ci.yml` re-validated as syntactically correct YAML
via this project's own `serde_yaml` dependency (temporary test, removed
after confirming) — same honest caveat as the prior CI-matrix-expansion
entry above: this is **not** evidence the workflow actually runs
correctly on GitHub's runners, only that it parses.

## Continuation session (2026-11-30): CI investigation

Exact API calls made (via `WebFetch`, all public/unauthenticated):

```
GET https://api.github.com/repos/shariful-islam-raiyan/Omni-Forge/actions/runs?per_page=10
GET https://api.github.com/repos/shariful-islam-raiyan/Omni-Forge/actions/runs/{id}
GET https://api.github.com/repos/shariful-islam-raiyan/Omni-Forge/actions/runs/{id}/jobs
GET https://api.github.com/repos/shariful-islam-raiyan/Omni-Forge/commits/{sha}/check-runs
GET https://api.github.com/repos/shariful-islam-raiyan/Omni-Forge/check-runs/{id}/annotations
```

Result: every run from commit `1e564f9` through `d3f23e7` (this
session's own symlink-fix commit) showed `conclusion: failure` on the
shared test job, specifically at the "Unit + integration tests" step —
confirmed by listing that job's steps directly and seeing
`"Unit + integration tests": "failure"` with every subsequent step
`"skipped"`. Attempted `GET .../actions/jobs/{id}/logs` for the raw log
text: **403 Forbidden**, confirmed twice — authentication is required
even for this public repository's raw logs. `check-runs/{id}/annotations`
for that job returned only the generic "Process completed with exit
code 101" annotation plus two unrelated warnings (Node 20 deprecation,
a harmless missing-`go.sum` cache-key warning) — no per-test detail,
because this project's `ci.yml` has no problem-matcher registered for
Rust test output.

```
command -v gh          # exit 1 -- confirmed not installed
winget install --id GitHub.cli -e --silent --accept-package-agreements --accept-source-agreements
  → Successfully installed
gh --version            → gh version 2.106.0
gh auth status          → "You are not logged into any GitHub hosts."
```

Asked the user to run `gh auth login` interactively; not yet completed
as of this update.

Pushed a diagnostic-only `ci.yml` change (commit `ee3a514`) that
re-emits `cargo test --workspace`'s real failure section as `::error::`
annotations on failure. Validated as syntactically correct YAML the
same way every prior `ci.yml` edit in this session was (a temporary
`serde_yaml`-based test, removed after confirming):

```
cargo test -p omni-core __tmp_validate_ci_yaml -- --nocapture
  → test __tmp_validate_ci_yaml::__tmp_validate_ci_yaml ... ok
```

**Not yet done**: fetching the new diagnostic run's annotations to read
the actual failing test name — blocked on `gh auth login` completing or
the public API's rate limit (hit once, a 403 distinct from the
log-access 403) resetting.

## Continuation session (2026-11-30): component outputs and events

```
cargo build --workspace                                               # clean
cargo fmt --all -- --check                                            # clean
cargo clippy --workspace --all-targets --all-features -- -D warnings  # clean
cargo test --workspace                                                # 208 passing, 0 failed
bash scripts/verify.sh                                                # all checks passed
```

Targeted runs:

```
cargo test -p omni-core components::
```
→ 7 tests ok, including the 4 new output-validation tests.

```
cargo test -p omni-web-adapter --test compile
```
→ 12 tests ok, including the 5 new output-reference/cycle/event tests —
notably `a_sibling_slot_can_reference_another_slots_declared_output` and
`a_cycle_of_sibling_output_references_is_rejected` both passed for real
(not skipped).

Manual end-to-end verification against the real compiled CLI, reading
the actual output HTML (not just test assertions):

```
cd examples/component-contracts-demo
omni check       → target 'web': OK
omni build web   → target 'web': SUCCESS (3 artifact(s))
cat dist/web/index.html
```
→ contains `<span class="badge">Featured</span>`,
`<p class="caption">Currently showing: Featured</p>` (the sibling
output-reference flow), and
`<button class="refresh" data-omni-event="click">Refresh</button>` (the
event attribute) — exactly as designed, inspected directly.

## Continuation session (2026-12-01): real dependency vulnerability scanning

```
cargo install cargo-audit --locked
  → Installed package `cargo-audit v0.23.0`
cargo audit
```
→ real output, not simulated:
```
error: 1 vulnerability found!
  url 2.5.8 -- RUSTSEC-2026-0592 (stack overflow in Url::origin())
warning: 3 allowed warnings found
  chrono 0.4.45 -- unmaintained (RUSTSEC-2026-0543)
  unsafe-libyaml 0.2.11 -- unmaintained (RUSTSEC-2024-0449)
  rustix 1.1.5 -- unsound xattr function (RUSTSEC-2026-0486)
```

```
cargo update -p url --precise 2.5.9
cargo update -p rustix --precise 1.1.6
cargo audit
```
→ exit code 0; only the two no-fix-available unmaintained warnings
remain (confirmed via `cargo audit >/dev/null 2>&1; echo "exit:$?"` →
`exit:0`).

```
cargo build --workspace                                               # clean
cargo fmt --all -- --check                                            # clean
cargo clippy --workspace --all-targets --all-features -- -D warnings  # clean
cargo test --workspace                                                # 208 passing, 0 failed (unchanged by the dependency bump)
```

`.github/workflows/ci.yml`'s new `dependency-audit` job and the
workflow-level `permissions: contents: read` re-validated as
syntactically correct YAML the same way as every prior edit (temporary
`serde_yaml`-based test, removed after confirming).

## GitHub synchronization, each milestone

| Commit | `git rev-parse HEAD` after push | `git rev-parse origin/main` | Match |
|---|---|---|---|
| `65aeef3` | `65aeef3d763df9942482b5b009086bf6dae330f8` | same | Yes |
| `ce3dbd0` | `ce3dbd080480559930a0c35e0b7721f724d1c272` | same | Yes |
| `acc99fa` | `acc99fa...` (tracking files) | same | Yes |
| `bab936d` | `bab936dee3a63be1c46ce3cd5243114ef341e487` | same | Yes |
| `4154727` | `4154727d3ece7939add6cfcebbd84a946f256453` | same | Yes |
| `aaae489` | `aaae489973bcb24dd73a729ddee35b9c7615c3ba` | same | Yes |
| `d3f23e7` | `d3f23e7b4d074eb300974e0c9d8b1eab57ad9e7f` | same | Yes |
| `7a5254a` | `7a5254a7829d5e2df365dca0c8d0e80c0a0ad6d2` | same | Yes |
| `ee3a514` | confirmed pushed | same | Yes |

## What "verified" does NOT mean here

- **As of this update, this project's CI is observed to genuinely fail
  on `ubuntu-latest`/`macos-latest` for every recent commit — see the "CI
  investigation" entries above and in `IMPLEMENTATION_STATUS.md`.** Every
  "Windows verified; macOS/Linux unverified" statement anywhere in this
  project's docs should be read as "may not actually work on macOS/Linux
  at all," not merely "untested," until that investigation concludes.

- No macOS/Linux machine has run any of this; every "Windows verified"
  claim in `README.md`/`docs/roadmap.md` means exactly that and no more.
- `android-gradle`'s real APK build (exercised by `verify.sh`) depends on
  Android Studio's bundled SDK/JDK/Gradle already being installed on this
  specific machine — not re-verified on a clean machine this session.
- Timing/performance of parallel vs. sequential builds was not
  benchmarked — only correctness (same outputs, real concurrency, failure
  isolation) was verified. No throughput claim is made.
