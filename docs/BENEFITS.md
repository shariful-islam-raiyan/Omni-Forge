# What OmniForge actually gives you

This document lists OmniForge's real, implemented benefits — each one
tied to the code and tests that back it, not to an aspiration. It also
lists the honest costs that come with those benefits, because a
benefits document that only lists upside is marketing, not
documentation. For the broader "is this the right tool" question, see
[WHEN_TO_USE_OMNIFORGE.md](WHEN_TO_USE_OMNIFORGE.md); for how OmniForge
relates to specific other tools, see [COMPARISON.md](COMPARISON.md).

Every benefit below is labeled with the same status vocabulary used
throughout this project's docs (see
[COMPARISON.md](COMPARISON.md#what-omniforge-actually-is-in-one-paragraph)
and the [README's status table](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#current-implementation-status)):
**Implemented** (real code, passing tests), **Verified** (implemented,
and a real external toolchain actually produced a real artifact),
**Partial**, or **Planned**. As of this writing, the workspace's test
suite has 312 passing tests (`cargo test --workspace --no-fail-fast`,
0 failed) backing the "Implemented" and "Verified" claims below —
re-run it yourself rather than trusting a number that will drift.

## 1. One project file, one CLI, across genuinely different languages — Implemented

Without OmniForge, a web+backend+Android project normally means three
separate build tools, three configuration formats, and hand-written
glue to keep them pointed at each other. With OmniForge, one
`omni.yaml` names the targets, each component declares which
adapter implements it per target, and one CLI (`rai`) drives every one
of them: `rai build all`, `rai dev`, `rai test`, `rai clean`.

Concretely, this is not a claim about *potential* — it's demonstrated
by [`examples/hello-fullstack`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-fullstack) (a `web` +
`backend` target pair, build/dev/test all going through the same CLI)
and [`examples/bevy-2d-platformer`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/bevy-2d-platformer)
(where `rai game build windows` coordinates a target that's "just
Cargo" underneath, through the exact same CLI shape as the web/backend
targets). See [README.md's architecture overview](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#architecture-overview).

**What you still need**: the real per-language toolchain for every
target you enable — Python/Node/Go/Rust/a JDK for backends, a full
Android SDK/JDK/Gradle for `android`, a Rust toolchain for `windows`
(see [Requirements and prerequisites](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#requirements-and-prerequisites)).
OmniForge coordinates; it does not remove the need to install anything.

## 2. A real adapter architecture, not a monolith — Implemented

Every target is built by an `Adapter` (the Rust trait in
`crates/omni-adapter-api`) through one of three implementation styles —
in-process (`web-static`), out-of-process over a versioned JSON
protocol (`python-backend`, `node-backend`, `typescript-backend`), or
in-process-but-shelling-out-to-a-real-tool (`android-gradle`,
`go-backend`, `rust-backend`, `java-backend`, `windows-desktop`). The
core engine (`omni-core`) genuinely never parses a target language —
this is an enforced project rule, checked by the fact that four
independent out-of-process adapters (`node-backend`,
`typescript-backend`, `go-backend`, `rust-backend`) were added with
**zero** changes to `omni-adapter-api`'s public surface (see
[ADR 0012](decisions/0012-node-backend-adapter.md)/
[ADR 0015](decisions/0015-go-backend-adapter.md)/
[ADR 0017](decisions/0017-rust-backend-adapter.md)). That's the real
evidence the architecture is reusable, not just advertised as such.

**What this does not yet give you**: a third-party or dynamically
loaded adapter mechanism. Every adapter that runs today is
reviewed, repository-shipped code compiled into the binary — see
[docs/security-model.md](security-model.md) for the adapter trust
model. "Anyone can write an adapter in any language" is true of the
*protocol* (any process speaking the documented wire format qualifies
in principle), not of today's *distribution* story.

## 3. Reusable orchestration primitives, proven across adapter styles — Implemented

The dependency graph, cycle detection, build-plan resolution, and
cache logic in `omni-core` are written once and used identically
whether the target is `web-static` (in-process) or any out-of-process/
tool-shelling adapter. The same is true of `omni-adapter-api`'s
subprocess discipline (`process::execute`/`run_tool`): no shell
invocation anywhere, a controlled environment allowlist, an enforced
timeout, and — for anything path-based — symlink-escape and
path-traversal protection, reused unchanged by every adapter that
shells out, from `python-backend` to `android-gradle` to the Godot
adapter's own toolchain invocations. See
[docs/architecture.md](architecture.md#layers) and
[docs/security-model.md](security-model.md).

## 4. A real build/dev workflow with managed process lifecycle — Implemented

`rai dev` builds every enabled target and starts each one serving:
a built-in static file server for a `web`-like target, or a real,
supervised, long-lived child process for a target whose adapter
declares dev-serve support — with graceful-then-hard-kill shutdown on
Ctrl-C, verified against the real compiled binary with a genuine OS
signal (not just a code review of the shutdown logic). Ports
auto-pick a free ephemeral port unless pinned via `omni.yaml` or
`--port`. See [docs/dev-workflow.md](dev-workflow.md) and
[ADR 0009](decisions/0009-unified-dev-process-lifecycle.md).

Without this, starting a frontend dev server and a backend dev server
is two terminals, two manually-tracked ports, and your own script (if
you wrote one) for shutting both down cleanly. See the README's
[comparison table](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#how-this-differs-from-using-each-tool-directly)
for the condensed before/after.

## 5. A real, content-addressed local build cache — Implemented

`.omniforge/cache/<target>/<key>/` stores a full copy of a target's
output, keyed by a SHA-256 over the target name, adapter id/version,
entry file bytes, declared contract bytes (if any), every resolved
component's manifest + source bytes, and every file under `public/` —
in a fixed, length-prefixed order so no two distinct inputs can
collide. Restoring a cache hit uses a symlink-skipping recursive copy,
so a cache entry can never smuggle a link pointing outside its own
directory. See [docs/caching.md](caching.md) for the exact algorithm.

**What this is not**: a distributed or remote cache, and not
incremental below the target level — editing one component still
rebuilds that whole target, not just the changed component. Compare
honestly against Bazel's remote execution and fine-grained incremental
builds in [COMPARISON.md](COMPARISON.md#build-and-package-tools-cargo-npm-gradle-cmake-bazel).

## 6. Parallel builds across independent targets — Implemented

`omni.yaml`'s `build.parallel: true` runs every independent target's
build on its own OS thread (`std::thread::scope`), proven with two
genuinely concurrent adapters in
`crates/omni-cli/tests/parallel_build.rs`, including failure isolation
(one target failing doesn't corrupt another's output). Default stays
sequential (`false`) — this is opt-in, not a silent behavior change.
See [docs/build-system.md](build-system.md#parallel-target-builds).

**What this does not do**: parallelize *within* one target's own
component graph — that remains sequential (`orchestrator::build_target`),
tracked as a real, open gap in [docs/roadmap.md](roadmap.md), not
hidden.

## 7. A declared, checked contract between frontend and backend — Implemented

`api-contract.json` (a small, custom, OpenAPI-*inspired* format — see
[ADR 0008](decisions/0008-api-contract-is-a-custom-format.md) for
exactly why it isn't real OpenAPI) is schema-validated as part of the
build when a target declares `contract:`, feeds the build's cache key
(editing the contract busts the cache — a real regression test exists
for this), and is checked against real HTTP responses from a real,
running backend in `crates/omni-cli/tests/fullstack_http.rs`. This
answers a question most hand-rolled multi-service projects answer by
eyeballing it or not at all: "does the frontend's expected API shape
match what the backend actually returns?"

## 8. Version provenance, without guessing — Implemented

Every project `rai create` scaffolds gets an `omniforge.lock`
(machine-readable) and `PROJECT_INFO.md` (human-readable) recording
the exact OmniForge version, a comparable version code, the project
schema version, a creation timestamp, and a locally-unique project id —
see [project-structure.md](project-structure.md#omniforgelock-and-project_infomd).
`rai project info/version/doctor/upgrade` let you inspect or safely
back-fill this later: `doctor` fails only on a genuine incompatibility
(a lock whose schema is *newer* than the installed CLI understands),
never on a merely-missing lock file; `upgrade` never overwrites an
existing, compatible lock, and is explicit that a back-filled
`created_at` is today's date, not a fabricated original. See
[versioning.md](versioning.md#framework-version-vs-project-version).

This is a genuinely small feature, but it's the kind of thing that's
easy to skip and annoying to reconstruct later — "which version of our
own tooling built this project" is a real question in any framework
with more than one release.

## 9. Creator/author attribution kept separate and honest — Implemented

`rai create --author <name>` sets *your project's own* author
(`omni.yaml`'s `metadata.author`, and `omniforge.lock`'s
`project_author`) — distinct from, and never overriding,
`project.framework.creator`, which always credits OmniForge's own
creator regardless of the flag. This is a small design choice, but it
avoids the common failure mode where "whose name goes in the generated
file" conflates the tool's own attribution with the project's.

## 10. A documented adapter protocol and a conformance checker — Implemented, extension story Partial

Adding a new adapter means writing an `adapter.yaml` (validated against
`specs/adapter.schema.json`), implementing `validate`/`compile` in
Rust or as a script speaking the wire protocol, and running it through
`omni_adapter_api::conformance::check_manifest_invariants` — the same
checker every shipped adapter's own test suite calls. `rai adapter
validate <path>` lets you check a manifest's shape before registering
anything. See [README.md's extension guide](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#adapter-architecture-and-extension-guide).

**What's still missing**: a scaffolded "Adapter SDK" crate or `rai
adapter create` command (tracked as Planned, not claimed otherwise),
and — as noted under benefit 2 — any third-party adapter trust/loading
mechanism. Today, extending OmniForge to a new language means adding
code to this repository and recompiling `rai`, not dropping a plugin
into a running installation.

## 11. Honest status reporting instead of silent failure — Implemented, and enforced as a project norm

`rai check`/`rai doctor` surface configuration and toolchain problems
before a build; every error carries a stable `E-...` code (see
[troubleshooting.md](troubleshooting.md)); a target with no available
adapter fails the build (`E-BUILD-ADAPTER-UNAVAILABLE`) rather than
silently producing nothing (`--allow-partial` opts into recording that
as `unsupported` and continuing). The game-engine adapters extend this
same discipline: Unreal/Unity's build-affecting operations report
`BLOCKED` with the exact missing prerequisite, never a fabricated
success, when the real engine isn't installed. This is a genuine,
load-bearing design value of the project — see
[README.md's "Honest status over impressive claims"](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#vision-and-design-philosophy) —
not incidental to it.

## 12. A documentation-coverage test that catches real drift — Implemented

`crates/omni-cli/tests/doc_coverage.rs` walks the actual `clap` command
tree and asserts every real subcommand, at every nesting depth, is
mentioned somewhere in `docs/cli-reference.md` — added specifically
because `rai game *` (12 real, tested subcommands) shipped across
several sessions with zero mention in the CLI reference before this
test existed. This is a narrow, mechanical check (presence, not
quality), but it's a real regression guard, not aspirational tooling.
This document's own new sibling — the internal-link checker added
alongside it (see [below](#automated-documentation-checks)) — follows
the same "catch the regression mechanically, don't rely on remembering
to update docs by hand" pattern.

## Costs and trade-offs (the honest other half)

- **A learning cost that only pays off with 2+ targets.** `omni.yaml`,
  the component model, adapter capabilities, and the `rai` CLI are all
  concepts to learn before writing the first line of application code.
  For a single-language, single-platform project, this is pure
  overhead — see [WHEN_TO_USE_OMNIFORGE.md's Scenario 2](WHEN_TO_USE_OMNIFORGE.md#scenario-2-a-single-language-single-platform-app).
- **Every adapter still needs its real toolchain installed.**
  OmniForge coordinates; it does not vendor or replace Python, Node,
  Go, a JDK, Gradle, an Android SDK, or a game engine. `rai doctor`
  reports what's missing, but installing it is still on you — the same
  cost you'd pay without OmniForge, just surfaced in one place instead
  of scattered across each tool's own setup docs.
- **Narrower per-target capability than the native tool.** Every
  comparison in [COMPARISON.md](COMPARISON.md) makes this concrete:
  one `Activity` for Android, console-only (or one modal dialog) for
  Windows, a non-reactive template for web. Reaching for OmniForge
  means accepting that target's current scope, not getting the full
  native framework's capability through a thinner interface.
- **No remote caching, no distributed builds, no fine-grained
  incremental builds within a target.** The local cache (benefit 5) is
  real but small in scope; a project that has outgrown this needs
  Bazel-class tooling, not OmniForge.
- **Ecosystem maturity is genuinely early.** No prebuilt binaries/
  releases yet (build from source via Cargo — see
  [installation instructions](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#installation)), no
  third-party adapter ecosystem, pre-1.0 versioning (see
  [versioning.md](versioning.md)). Treat it as what the README already
  says it is: real, tested, and narrow — not a mature, broadly-adopted
  framework yet.
- **Performance is bounded by the adapters it calls, plus a small,
  honest overhead.** OmniForge does not make `rustc`, Gradle, or
  `go build` faster — a build's wall-clock time is still dominated by
  the real toolchain. The coordination layer adds schema validation,
  cache-key hashing, and (optionally) cross-target thread scheduling on
  top — real but comparatively small costs; no benchmark numbers are
  published here because none have been rigorously measured, and this
  document avoids inventing any.
- **Adding unnecessary complexity is a real risk if misapplied.**
  Wrapping an already-complete, single-language application in
  `omni.yaml` just to say "it uses OmniForge" adds a configuration
  layer, a build-cache directory, and a CLI indirection for no
  coordination benefit — see
  [WHEN_TO_USE_OMNIFORGE.md](WHEN_TO_USE_OMNIFORGE.md) before adopting
  it for a project that doesn't actually span multiple targets.

## Automated documentation checks

Alongside this document and its two companions
([COMPARISON.md](COMPARISON.md), [WHEN_TO_USE_OMNIFORGE.md](WHEN_TO_USE_OMNIFORGE.md)),
`crates/omni-cli/tests/doc_links.rs` was added to check that every
relative Markdown link inside `docs/` (and this repository's root
`README.md`) resolves to a real file (and, for links with a `#anchor`,
a real heading in that file) — the same "catch drift mechanically"
philosophy as `doc_coverage.rs` (benefit 12), extended from CLI
commands to documentation cross-links themselves.
