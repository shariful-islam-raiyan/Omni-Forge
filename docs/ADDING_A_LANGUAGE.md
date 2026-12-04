# Adding a new backend-language adapter

This is the concrete, source-grounded workflow for adding a new
backend-language adapter — e.g. a hypothetical Ruby or PHP adapter (used
here only as a placeholder name; neither is actually planned beyond what
[README.md's "Explicitly unsupported / planned"](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#explicitly-unsupported--planned)
already says). It is written against how the six real backend adapters
that exist today actually work: `python-backend`, `node-backend`,
`typescript-backend`, `go-backend`, `rust-backend`, `java-backend`. Read
one of their `adapter.js` files alongside this guide — `adapters/go-backend/adapter.js`
or `adapters/java-backend/adapter.js` are good, compact references for a
compiled language; `adapters/node-backend/adapter.js` for an interpreted
one.

See also [ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md) for the general
`Adapter` trait contract this guide builds on top of, and
[docs/tutorials/27-go-and-other-language-adapters.md](tutorials/27-go-and-other-language-adapters.md)
for a user-facing walkthrough of one of these adapters in use.

## The shape every backend adapter shares

All six are **out-of-process** adapters: a separate script or binary,
spoken to over the same versioned JSON wire protocol
(`omniforge.dev/adapter-protocol/v1`, see
[adapter-protocol.md](adapter-protocol.md)), driven by the generic,
language-neutral `ProcessAdapter`/`execute()` machinery in
`crates/omni-adapter-api/src/process.rs`. Concretely, every one of the
six is a **Node.js script** (`adapters/<name>/adapter.js`) — even
`go-backend`, `rust-backend`, and `java-backend`, whose *component*
source is Go/Rust/Java. The adapter script itself is the thing that
speaks the wire protocol; it then calls out a second time to the real
compiler (`go build`, `rustc`, `javac`) for the component's own source.
This is why adding "a new compiled language" is structurally close to
adding "a new interpreted language" — the wire-protocol plumbing is
identical in both cases; only what the script does in `compile()`
differs (spawn an interpreter directly vs. compile then run the
result).

## Step by step

1. **Pick the mechanism: interpreter or compiler.**
   - Interpreted, like `python-backend`/`node-backend`: `compile()`
     copies the component's source into the output directory and runs
     it directly with the real interpreter.
   - Compiled-and-run-directly, like `go-backend`/`rust-backend`/
     `java-backend`: `compile()` invokes the real compiler into the
     output directory, then runs the resulting native binary/bytecode
     directly — no interpreter involved in executing the component's
     own code. See [ADR 0015](decisions/0015-go-backend-adapter.md) and
     [ADR 0017](decisions/0017-rust-backend-adapter.md) for the real
     design rationale either way.

2. **Toolchain detection.** Your adapter needs a real, installed
   compiler/interpreter on the machine. `crates/omni-adapter-api/src/process.rs`'s
   `resolve_executable(candidates: &[String]) -> Option<String>` tries
   each candidate name in order and returns the first one that actually
   starts; `known_aliases(canonical: &str) -> Vec<String>` expands a
   canonical requirement name (what `adapter.yaml`'s
   `capabilities.requires` declares, e.g. `"python3"`) into the real
   platform-specific names worth trying — e.g. `python3`/`python`/`py`
   on Windows (because the Microsoft Store's Python alias stub exits
   non-zero without actually running Python), or `node`/`nodejs` (a
   Debian/Ubuntu packaging quirk). If your new language has a similar
   platform-specific naming wrinkle, add it to `known_aliases` rather
   than hand-rolling detection again in your own script.

3. **Write `adapter.yaml`.** Validated against
   [`specs/adapter.schema.json`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/specs/adapter.schema.json): `id`
   (lowercase-kebab-case), `version` (semver), `protocol`
   (`out-of-process/v1` for this family), `capabilities.targets`
   (almost certainly just `backend`), `capabilities.component_kinds`
   (`service`), `capabilities.operations` (`validate`, `compile`; add
   `test` only if your script genuinely implements the `Operation::Test`
   round trip), and `capabilities.requires` (the canonical toolchain
   name(s) your script needs).

4. **Write the adapter script.** It must, at minimum:
   - Read a single-line JSON request from stdin, write a single-line
     JSON response to stdout (see [adapter-protocol.md](adapter-protocol.md)
     for the exact request/response field names — don't guess at them).
   - Implement `validate`: a real compile-check (or syntax check) that
     writes nothing lasting — e.g. `go-backend` runs `go build` into a
     discarded temp output.
   - Implement `compile`: write the real build output under the
     `output` directory the request provides, run it, and capture its
     stdout as a real artifact — never fabricate a success response.
   - Reject operations it doesn't declare, and reject any path that
     resolves outside the project root (every existing adapter does
     this — copy the pattern, don't skip it).
   - Report a genuine toolchain or compile error as a real diagnostic
     with a stable `E-...` code (see
     [troubleshooting.md](troubleshooting.md) for the existing code
     families, e.g. `E-PYADAPTER-*`; pick a new prefix for your
     language, e.g. `E-RUBYADAPTER-*`, and document it there once it
     exists for real).

5. **Wire it into the Rust side.** `crates/omni-cli/src/adapters/` holds
   each backend adapter's Rust-side embedding (the manifest and script
   are `include_str!`'d into the compiled `rai` binary, then
   materialized to `.omniforge/adapters/<name>/` on first use — see
   [docs/architecture.md](architecture.md)). Add a sibling module there,
   then register it in `crates/omni-cli/src/registry.rs`'s
   `built_in_adapters()` — this is the single list that decides which
   adapters are compiled into the binary; nothing is discovered or
   loaded dynamically (see [docs/security-model.md](security-model.md)).

6. **Run the conformance checker.** `omni_adapter_api::conformance::check_manifest`
   validates your manifest's shape (id format, semver, known protocol/
   operations/component kinds, at least one target). Call it from your
   own test module the same way every existing adapter's test file does
   — grep any of `crates/omni-cli/tests/*_backend_adapter.rs` for
   `adapter_manifest_is_conformant`.

7. **Write integration tests.** Use an existing file as your literal
   template — `crates/omni-cli/tests/go_backend_adapter.rs` is a good
   one to copy from; its real test list is:
   `full_round_trip_compiles_and_executes_a_real_native_binary`,
   `a_genuine_type_error_fails_both_validate_and_compile` (prove real
   compilation, not a stub, by making the compiler itself reject bad
   source), `non_go_source_is_rejected`,
   `missing_toolchain_is_reported_without_panicking`,
   `missing_required_input_fails_cleanly_with_no_artifacts`,
   `unsupported_operation_is_rejected_by_the_real_adapter`,
   `unsafe_component_source_path_is_rejected`, and
   `adapter_manifest_is_conformant`. Every one of these runs against a
   *real* toolchain if present, and skips gracefully (not a fake pass)
   if the toolchain genuinely isn't installed on the test machine —
   follow the same `let Some(x) = resolve_executable(...) else { return; }`
   guard pattern.

8. **Add a worked example.** Mirror `examples/hello-go`'s structure
   (same `omni.yaml` shape, same `svc.greeter` component pattern, a
   `component.yaml` declaring `implementations.backend.adapter: <your-id>`,
   and a real source file in your new language) — read its `README.md`
   for the exact layout before copying it.

9. **Update documentation.** This isn't optional busywork — some of it
   is mechanically enforced:
   - `docs/cli-reference.md` and the root `README.md`'s CLI/adapter
     tables need the new adapter listed, with an honest verification
     status (Implemented, and on which OS(es) it was actually run).
   - `docs/roadmap.md`'s "Adapters" table needs a new row.
   - If you add a genuinely new CLI-visible behavior (unlikely for a
     same-shape backend adapter, since it reuses the existing `backend`
     target and `rai build backend`/`rai test` paths), see
     [ADDING_A_CLI_COMMAND.md](ADDING_A_CLI_COMMAND.md) — note that
     `crates/omni-cli/tests/doc_coverage.rs` fails CI automatically if a
     real subcommand isn't mentioned in `docs/cli-reference.md`, though
     it does not police adapter names specifically.

10. **CI integration.** `.github/workflows/ci.yml`'s main `test` job
    installs each language's toolchain as an explicit step (e.g.
    "Install Go (required by the go-backend adapter)", "Install a JDK
    (required by the java-backend adapter)") and then has a dedicated
    "Build the `<name>` example and verify artifacts" step. A new
    adapter needs both: an install step for its toolchain, and a build-
    and-verify step for its example, following the exact pattern of the
    existing per-language steps in that file.

11. **Compatibility.** A new backend adapter is a purely additive change
    — a new `capabilities.requires` value and a new `adapter.yaml`
    `id`, nothing about `omni.yaml`'s or `component.yaml`'s *schema*
    needs to change, so this is a MINOR version bump under
    [versioning.md](versioning.md), never a schema version bump.

## What you are not doing

You are not teaching `omni-core` anything about your new language —
`omni-core` never parses JavaScript, Python, Go, or any other target
language, and that stays true after your change (see
[CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md)'s ground rules). All of the
language-specific work above lives in the adapter script and its Rust-
side embedding, never in `omni-core` or `omni-adapter-api`.
