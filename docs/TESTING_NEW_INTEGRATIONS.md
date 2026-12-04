# Testing a new adapter, platform, or engine integration

Practical guidance for testing a *new* integration before it's trusted —
complementary to [TESTING_GUIDE.md](TESTING_GUIDE.md)'s general test-suite
tour. The short version: separate fast, toolchain-independent structural
tests from a slower, real end-to-end test, and gate the real one behind
an environment variable if it needs an expensive or not-always-installed
toolchain.

## The real gated-E2E pattern already in use

Grep the repository for `OMNIFORGE_RUN_ANDROID_E2E` and
`OMNIFORGE_RUN_BEVY_E2E` — both appear in exactly this shape, in
`crates/omni-android-adapter/tests/compile.rs`,
`crates/omni-bevy-adapter/tests/compile.rs`,
`crates/omni-godot-adapter/tests/compile.rs`, and
`crates/omni-cli/src/commands/game.rs`:

```rust
#[test]
fn builds_a_real_apk_end_to_end() {
    if std::env::var("OMNIFORGE_RUN_ANDROID_E2E").is_err() {
        eprintln!("skipping: set OMNIFORGE_RUN_ANDROID_E2E=1 to run the real Gradle build");
        return;
    }
    // ... real Gradle invocation, real APK verification ...
}
```

The test **exists and compiles** in every normal `cargo test` run (so it
can't silently bitrot into not compiling), but only actually invokes the
real, slow, environment-dependent toolchain when the env var is set —
normal CI and local development skip it by default; a dedicated CI job
(or a developer with the real toolchain installed) sets the var to run
it for real. Use this exact pattern for any new integration whose real
build step needs something not universally installed (a game engine, an
Android SDK/NDK, a license).

## Fast, toolchain-independent tests (always run)

Look at `crates/omni-android-adapter/tests/compile.rs`'s non-gated
tests — `missing_required_input_fails_the_build_without_partial_output`
and `adapter_manifest_is_conformant` — for the pattern: these need no
real SDK/Gradle at all, because they test *validation logic* and
*manifest shape*, not the real external build. Every new integration
should have several of these, covering:

- The conformance checker (`omni_adapter_api::conformance::check_manifest_invariants`
  for an `Adapter`; the equivalent structural checks for a
  `GameEngineAdapter` manifest/project) — cheap, mechanical, always run.
- A missing-required-input (or equivalently invalid-input) case failing
  cleanly, with no partial output written.
- For a toolchain-optional adapter (like the six backend-language
  adapters), a `missing_toolchain_is_reported_without_panicking`-style
  test using a deliberately wrong executable name — this doesn't need
  the *real* toolchain to be absent, it simulates absence directly.

## Reporting `BLOCKED` honestly instead of faking success

This is the project's own hard, documented norm — see
[docs/game-development/overview.md](game-development/overview.md)'s
"Status, honestly" table for the clearest real example:

| Capability | Status |
|---|---|
| Godot adapter: real engine invocation (import/headless-validate/export) | Implemented, **verification BLOCKED** — Godot is not installed on this development machine |
| Unreal adapter: any build-affecting operation | **BLOCKED** — no Unreal installation in this environment |

Notice the distinction the table itself draws: "Implemented" describes
the *code path existing and being exercised up to the point where it
needs the real tool*; "BLOCKED" describes the real tool genuinely not
being available to finish verifying it. Never collapse these into a
single "supported"/"not supported" claim, and never have your adapter
pretend a build succeeded when the real toolchain wasn't actually
invoked. Concretely: your `detect()` (or equivalent toolchain probe)
should be the *only* place that decides this, and every operation that
needs the real tool should check it first and return a real, specific
diagnostic (or `OperationOutcome`/`GameBuildOutput` marked blocked) —
not attempt the operation and let it fail in some unrelated, confusing
way three steps later.

## Before claiming "Implemented" anywhere in the docs

1. Does a real unit/integration test exist for the structural parts
   (manifest shape, validation, missing-input handling)? If not, it's
   not implemented yet, full stop.
2. Does a real end-to-end test exist proving the actual toolchain
   invocation works — even if gated behind an env var? If this test
   has never actually been run (because the toolchain isn't installed
   anywhere it's been tried), the honest status is "Implemented,
   verification Blocked" — not "Implemented" alone, and definitely not
   "Verified."
3. If you *did* run the gated E2E test successfully, say so concretely
   in the relevant status table/ADR — which machine, which OS, roughly
   when — the same level of specificity every existing adapter's status
   claim in `docs/roadmap.md`/`README.md` already uses. A vague
   "works" is not an acceptable substitute for this.
