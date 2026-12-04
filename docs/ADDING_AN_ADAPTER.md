# Adding an adapter (general contract)

This is the general `Adapter` trait contract — the thing every target
(`web`, `backend`, `android`, `windows`) is built through. If you're
specifically adding a new *backend programming language*, read
[ADDING_A_LANGUAGE.md](ADDING_A_LANGUAGE.md) instead (it's a specialized
version of this same contract); if you're adding a platform like a new
desktop OS, read [ADDING_A_PLATFORM.md](ADDING_A_PLATFORM.md); for a game
engine, [ADDING_A_GAME_ENGINE.md](ADDING_A_GAME_ENGINE.md) (a genuinely
separate contract, `GameEngineAdapter`, not this one).

**This is not a five-minute, one-function task.** Read on for exactly how
much real work each step is, based on what the existing adapters'
structure actually looks like.

## The real trait (`crates/omni-adapter-api/src/adapter.rs`)

```rust
pub trait Adapter {
    fn manifest(&self) -> &AdapterManifest;

    fn validate(&self, ctx: &BuildContext) -> Diagnostics;

    fn compile(&self, ctx: &BuildContext) -> CompileOutput;

    fn dev_serve_plan(
        &self,
        _report: &TargetReport,
        _output_dir: &Path,
    ) -> Option<Result<DevServePlan, Diagnostic>> {
        None
    }

    fn test(&self, _ctx: &BuildContext) -> TestOutcome {
        TestOutcome::not_run()
    }
}
```

`dev_serve_plan` and `test` have default implementations (no dev-serve
capability, no test capability) — most new adapters only need to
implement `manifest`, `validate`, and `compile`. `BuildContext` gives you
the project root, the target name, an optional resolved entry-file path,
an `OutputDir` (already validated to be safely inside the project), and
the list of resolved components for this target. `CompileOutput` is a
list of `Artifact`s (relative + absolute path pairs) plus `Diagnostics`.

## The three implementation styles

Already summarized in
[README.md's extension guide](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#adapter-architecture-and-extension-guide)
— pick whichever fits your real toolchain:

1. **In-process** (`web-static`): implement the trait directly in Rust,
   compiled into the `rai` binary, no subprocess. Fastest, but your
   adapter's logic *is* Rust code — appropriate when there's no external
   toolchain to call (template rendering) or when you're willing to
   write the toolchain-driving logic in Rust directly.
2. **Out-of-process** (`python-backend`, `node-backend`, …, via the
   generic `ProcessAdapter`): a separate process speaking the versioned
   JSON wire protocol over stdin/stdout — see
   [adapter-protocol.md](adapter-protocol.md). Reuses `process::execute`
   unchanged; you only supply a script/executable and a manifest.
3. **In-process, safely shelling out to a real external tool**
   (`android-gradle`, `go-backend`'s own `go build` call, `windows-desktop`'s
   `rustc` call): registered as `in-process/v1` like `web-static`, but
   internally calls `omni_adapter_api::process::run_tool` to invoke a
   real external tool that doesn't speak OmniForge's own protocol,
   carrying forward the same no-shell/controlled-env/bounded-timeout
   discipline as `process::execute`.

## The real steps, with real scope

1. **New crate, or new file?** A substantial in-process adapter with its
   own toolchain-discovery logic (like `omni-android-adapter`, a whole
   crate with `toolchain.rs`, a Kotlin-templating module, and its own
   `tests/compile.rs`) is a new crate under `crates/`, added to the root
   `Cargo.toml` workspace members and `crates/omni-cli/Cargo.toml`'s
   dependencies. An out-of-process backend-language adapter is much
   smaller: one `adapters/<name>/adapter.yaml` + `adapters/<name>/adapter.js`,
   plus a thin Rust-side embedding module under `crates/omni-cli/src/adapters/`
   (see [ADDING_A_LANGUAGE.md](ADDING_A_LANGUAGE.md) for that shape).

2. **Write `adapter.yaml`**, validated against
   [`specs/adapter.schema.json`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/specs/adapter.schema.json): `id`,
   `version`, `protocol`, and `capabilities` (`targets`,
   `component_kinds`, `operations`, `requires`). Get this wrong and
   `rai adapter validate <path>` catches it before you write any Rust.

3. **Implement `validate`/`compile`** — in Rust directly, or as a
   script/binary. This is the bulk of real work: an in-process adapter
   with toolchain discovery (see `omni-android-adapter/src/toolchain.rs`'s
   real `find_sdk_dir`/`find_java_home`/`find_gradle_exe`/`detect`
   functions) is several hundred lines; a templated-output adapter
   (`windows-desktop`'s `rust_template.rs`, a sibling of
   `omni-android-adapter`'s `kotlin.rs`) needs an escaping-aware renderer,
   not just a string copy.

4. **Run the conformance checker.**
   `omni_adapter_api::conformance::check_manifest_invariants(adapter: &dyn Adapter) -> Vec<String>`
   (or `check_manifest` against a bare manifest) checks: `id` is
   non-empty lowercase-kebab-case; `version` looks like semver (at least
   3 dot-separated parts); `protocol` is a known value
   (`in-process/v1`/`out-of-process/v1`); `capabilities.targets`/
   `operations`/`component_kinds` are each non-empty and only contain
   known values (`KNOWN_OPERATIONS` = discover, validate, resolve,
   compile, bundle, package, test, run, debug, inspect;
   `KNOWN_KINDS` = ui, logic, service, library, tool). Every shipped
   adapter's own test suite calls this — yours must too. This is a
   cheap, mechanical step (a few lines in one test), not a large one.

5. **Register it.** `crates/omni-cli/src/registry.rs`'s
   `built_in_adapters() -> Vec<Box<dyn Adapter + Send + Sync>>` is the
   single, explicit, reviewed list of every adapter compiled into this
   binary — add one `Box::new(YourAdapter::new())` line. There is no
   dynamic/third-party loading (see
   [docs/security-model.md](security-model.md)) — this list, and only
   this list, decides what `rai` can build.

6. **Write tests. This is mandatory, not optional.** Per
   [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md) and README.md's own vision
   ("Honest status over impressive claims" — a feature is "Implemented"
   only once it has a passing test exercising the real thing), a new
   adapter without a real end-to-end test exercising a real toolchain
   invocation does not get to claim "Implemented" in any status table.
   Every existing adapter's test file (e.g.
   `crates/omni-cli/tests/go_backend_adapter.rs`,
   `crates/omni-android-adapter/tests/compile.rs`) has, at minimum: a
   full round-trip success test against the real toolchain, a genuine
   failure test (a real compile/type error, not a mocked one), a
   missing-required-input test, a missing-toolchain test that degrades
   gracefully rather than panicking, and the conformance check. Expect
   6-10 real test functions for a new adapter, not one.

7. **Update documentation.** `docs/cli-reference.md`, the root
   `README.md`'s status/adapter tables, and `docs/roadmap.md`'s
   "Adapters" table all need a new, honestly-worded row — see
   [ADDING_A_LANGUAGE.md](ADDING_A_LANGUAGE.md)'s step 9 for the exact
   list if yours is a backend-language adapter.

## What's deliberately not provided yet

There is no `rai adapter create` scaffolding command and no separate
"Adapter SDK" crate beyond `omni-adapter-api` itself (tracked as Planned
in [docs/roadmap.md](roadmap.md)) — today, adding an adapter means
writing the files above by hand, following an existing adapter as a
template, and recompiling `rai`. There is also no third-party/dynamic
adapter loading — every adapter that runs is reviewed, repository-shipped
code compiled into the binary.
