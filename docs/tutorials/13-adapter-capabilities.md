# 13 — Understanding adapter capabilities

## Purpose and expected outcome

Learn exactly what an adapter declares about itself, and how the
resolver uses those declarations to refuse an invalid request
*before* ever calling into the adapter. This explains why you'll
sometimes see `E-RESOLVE-CAPABILITY` instead of a confusing adapter-side
failure.

## Prerequisites

- [12 — Language and platform adapters](12-language-and-platform-adapters.md)

## What an `adapter.yaml` manifest declares

Every adapter manifest (schema `omniforge.dev/adapter/v1`, validated
against `specs/adapter.schema.json`) declares:

- `id`, `version` — its identity.
- `protocol` — `in-process/v1` or `out-of-process/v1`.
- `capabilities` — the **languages**, **component kinds**, **targets**,
  and **operations** it supports.
- `requires` — external tools it needs (e.g. a Python interpreter, a
  Gradle distribution), used by `rai doctor` to check availability.

`python-backend`, for example, declares exactly `validate` and
`compile` as its supported operations — nothing else — because that's
exactly what its script implements. Sending it any other operation
(`package`, `test`, `run`) gets a structured
`E-PYADAPTER-UNSUPPORTED-OPERATION` response, not a crash or a silent
no-op.

## Capability checks happen before the adapter is ever called

The resolver (`omni_core::resolver::resolve`) checks, per component,
**before** invoking any adapter method:

1. the referenced adapter id exists (`E-RESOLVE-NO-ADAPTER`);
2. that adapter declares the requested target (`E-RESOLVE-CAPABILITY`);
3. that adapter declares the component's kind (`E-RESOLVE-CAPABILITY`);
4. that adapter declares the `compile` operation (`E-RESOLVE-CAPABILITY`).

This is a deliberate design choice: an adapter is **never invoked**
for a target/kind/operation it didn't declare support for. The check
happens in the core, not by convention inside each adapter — so a new
adapter gets this protection automatically just by writing an
accurate manifest.

## The optional `dev` capability

Beyond the always-present `validate`/`compile` operations, an adapter
manifest can declare an optional `dev` block describing how to start
its build *output* as a long-lived development server:

```yaml
# adapters/python-backend/adapter.yaml
dev:
  args: ["--serve", "{port}"]
  ready_stdout_prefix: "LISTENING"
  ready_timeout_ms: 10000
  stop_grace_ms: 3000
```

This is deliberately **not** a new wire-protocol operation — `compile`
stays bounded and run-to-completion. If a manifest declares `dev`,
the adapter's build output must follow the "runnable-package
convention" (one entry-point file under `app/` plus a
`run-config.json` at the output root). See
[docs/adapter-protocol.md](../adapter-protocol.md#dev-serve-capability-adapteryamls-optional-dev-block)
for the full mechanism and [ADR 0009](../decisions/0009-unified-dev-process-lifecycle.md)
for why it's shaped this way.

**Support-status note**: `python-backend` and `node-backend` both
declare `dev`; `go-backend`, `rust-backend`, and `java-backend` don't
— the generic dev-serve convention assumes an interpreter-based
launcher, which doesn't fit a compiled, standalone binary. This is a
real, tracked gap (see `docs/roadmap.md`), not an oversight.

## Try it: inspecting real capabilities

```sh
rai adapter list --json
```

This prints every compiled-in adapter's protocol tag, declared
capabilities, and external requirements as machine-readable JSON — the
exact data the resolver checks against.

## Conformance checking

`omni_adapter_api::conformance::check_manifest_invariants` validates
an adapter's manifest for internal consistency: non-empty id/version/
targets/operations, only known operation/kind names, a recognized
protocol tag. Every shipped adapter's own test suite calls this; a
new adapter should too (see
[38 — Writing tests for an adapter or feature](38-writing-tests-for-an-adapter-or-feature.md)).

## Common errors

| Code | Cause |
|---|---|
| `E-RESOLVE-NO-ADAPTER` | The adapter id doesn't exist in the registry at all. |
| `E-RESOLVE-CAPABILITY` | The adapter exists but doesn't declare this target, kind, or operation. |
| `E-PYADAPTER-UNSUPPORTED-OPERATION` | (Example from `python-backend`) An operation was sent that the adapter's own manifest doesn't declare. |
| `E-DEVSERVER-ARTIFACT-LAYOUT` | An adapter declares `dev`, but its build output doesn't follow the runnable-package convention — an adapter bug, not a project misconfiguration. |

## Related tutorials and references

- [12 — Language and platform adapters](12-language-and-platform-adapters.md)
- [37 — Creating a custom adapter](37-creating-a-custom-adapter.md)
- [docs/adapter-protocol.md](../adapter-protocol.md) — full reference
- `specs/adapter.schema.json`
