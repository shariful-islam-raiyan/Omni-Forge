# Compatibility matrix

OmniForge has more than one thing that could reasonably be called "the
version." This page lists every one of them, how each is computed, and
which ones currently move together versus independently — so a question
like "will this project still build after I upgrade `rai`?" has one
place with a direct answer. The policy behind *why* these numbers change
the way they do is [versioning.md](versioning.md); this page is the
reference table, not a restatement of that policy.

## The six version axes

| Axis | Where it lives | Who sets it | How it's compared |
|---|---|---|---|
| **OmniForge framework version** | `[workspace.package].version` in the root `Cargo.toml` — the single source of truth, read at compile time via `env!("CARGO_PKG_VERSION")` (`crates/omni-core/src/version.rs::FRAMEWORK_VERSION`) | The project maintainer, once per release | String (`0.2.0`), plus a derived comparable integer `framework_version_code()` = `MAJOR*1_000_000 + MINOR*1_000 + PATCH` |
| **`rai` CLI version** | Identical to the framework version — `rai --version` prints `FRAMEWORK_VERSION` directly. There is no separate CLI-version concept; `omni-cli` is versioned as part of the same Cargo workspace | Same as above | Same as above |
| **Project schema version** (`omni.yaml`) | The `schema: omniforge.dev/project/v1` tag inside `omni.yaml` itself, validated against `specs/project.schema.json` | Bumped by a maintainer only when a genuinely breaking change to the project-manifest format ships | Exact string match; an unrecognized value fails validation (`E-SCHEMA-PROJECT`) rather than being coerced |
| **`project_schema_version`** (in `omniforge.lock`) | A plain integer (`CURRENT_PROJECT_SCHEMA_VERSION = 1` today, `crates/omni-core/src/spec/project_lock.rs`) — the numeric counterpart of the string tag above, kept separate so compatibility can be checked with a `<=` integer comparison instead of parsing a string tag | Same as above | `ProjectLock::is_schema_supported()`: `self.project_schema_version <= CURRENT_PROJECT_SCHEMA_VERSION` |
| **Adapter protocol version** | The `protocol:` field in every `adapter.yaml` (`in-process/v1` or `out-of-process/v1`), plus the out-of-process wire protocol's own `omniforge.dev/adapter-protocol/v1` schema tag checked on every request/response round trip (`docs/adapter-protocol.md`) | A maintainer, only if the wire protocol itself needs a breaking change — every existing out-of-process adapter script would need updating, so this has stayed deliberately stable | Exact string match on the manifest field; the wire protocol's own schema tag is checked per-message |
| **Per-adapter version** | Each `adapter.yaml`'s own `version:` field (every shipped adapter is `0.1.0` today — `adapters/*/adapter.yaml`) | A maintainer, per adapter, independently of the framework version | Not currently used for any compatibility *gate* — it feeds the build cache key (`docs/caching.md`: "target name, adapter id, adapter version"), so bumping it invalidates cached output for that adapter, but nothing in the resolver refuses to run an adapter based on its version number today |
| **Generated project's own version** | `omni.yaml`'s `project.version` field (whatever a user sets, e.g. `0.1.0`) | The person using OmniForge, for *their* project | Has **no relationship whatsoever** to any OmniForge version above — `rai --version` and a project's `project.version` are completely independent numbers; a build does not stamp "built by OmniForge vX.Y.Z" into any output artifact |

## What can drift independently, today

- **Framework version vs. project schema version**: a project created by
  an older `rai` keeps its `omniforge.lock`'s `framework_version` frozen
  at whatever created it, while the installed `rai` keeps moving forward
  — `rai project info`/`doctor` compare the two and report
  compatibility; see [versioning.md#framework-version-vs-project-version](versioning.md#framework-version-vs-project-version).
- **Project schema version is currently always `1` everywhere** — there
  is exactly one schema generation in existence, so "drift" here is
  theoretical until a second one is introduced (see
  [MIGRATIONS.md](MIGRATIONS.md) for what that would require).
- **Per-adapter version vs. framework version**: every shipped adapter
  is pinned at `0.1.0` regardless of the framework's own `0.2.0` —
  these were never designed to move in lockstep, and nothing in the
  code assumes they do.
- **Generated project version vs. everything else**: by design, this
  number means nothing to OmniForge itself; it exists purely for the
  project owner's own release tracking.

## What is *not* yet a real, enforced compatibility boundary

Being honest about the limits of the matrix above:

- **No adapter-protocol compatibility negotiation beyond the schema tag
  check.** If the wire protocol ever needed a `v2`, there is no
  negotiation mechanism (no "adapter declares it speaks v1 or v2, core
  picks one") — a protocol bump today would mean every adapter updates
  together, in the same release. See [MIGRATIONS.md](MIGRATIONS.md) for
  why this is a deliberate, documented gap rather than an oversight.
- **No per-adapter semantic-versioning policy is enforced.** Nothing
  requires an adapter's `version:` field to follow semver, and nothing
  reads it to decide compatibility with anything else — it is
  informational plus a cache-key input, not a gate.
- **No cross-machine reproducibility guarantee.** Two machines building
  the same project with the same `rai` version are not guaranteed
  byte-identical output — see `docs/roadmap.md`'s "Reproducibility
  check" row (Partial: cache-hit-on-rebuild is tested, a byte-for-byte
  cross-OS diff has not been attempted).

## Checking compatibility yourself

```sh
rai --version                 # installed framework/CLI version
rai project info              # this project's recorded vs. installed version, and whether they're compatible
rai project doctor             # exit 1 only on a genuine incompatibility (project schema newer than this rai)
rai doctor                     # environment/toolchain check — a different question entirely, see versioning.md
```

See [docs/cli-reference.md](cli-reference.md#rai-project-infoversiondoctorupgrade)
for the exact semantics of each `rai project` subcommand.
