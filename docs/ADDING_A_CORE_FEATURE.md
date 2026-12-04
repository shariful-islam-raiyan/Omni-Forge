# Adding a core feature (`omni-core` / `omni-adapter-api`)

This guide is for a change that touches the language-neutral core
(`crates/omni-core`) or the adapter execution engine
(`crates/omni-adapter-api`), rather than a specific adapter. These two
crates are the one place in the codebase where the bar for caution is
highest, because every adapter — present and future — depends on their
behavior staying predictable.

## The one rule that overrides everything else here

**The core must stay language-neutral, permanently.** Per
[CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md)'s ground rules: no parsing of
JavaScript/Python/Go/Rust/Dart/COBOL source for ordinary orchestration.
If your feature needs to understand something about a specific target
language's syntax, it belongs in an adapter, not here — this is an
enforced project rule, not a style preference, and a maintainer should
reject a PR that violates it regardless of how convenient the shortcut
would be (see [MAINTAINERS_GUIDE.md](MAINTAINERS_GUIDE.md)).

## Deciding: additive field, or schema version bump?

Covered in detail in [versioning.md](versioning.md) — the short version:

| Change | Version impact |
|---|---|
| New optional manifest field, new adapter, new CLI subcommand, a schema that still validates old documents unchanged | MINOR — this is the overwhelmingly common case; most new features fit here |
| A schema's `additionalProperties: false` object gains a new **required** field | MAJOR — this project avoids this specifically by adding new fields as optional with sensible defaults |
| A document's `schema:` tag itself needs to become `v2` (an existing field's *meaning* changes incompatibly) | MAJOR, and the old version keeps validating under its own schema until explicitly retired |
| A bug fix or dependency pin with no interface change | PATCH |

Real precedent: `omni.yaml`'s `test`/`framework`/`metadata` fields were
all added without a schema version bump — new, optional, additive
fields. The adapter schema's `protocol` enum *was* migrated once
(`jsonrpc/v1` → `out-of-process/v1`), but only before any out-of-process
adapter existed to depend on the old name — see
[ADR 0005](decisions/0005-out-of-process-python-backend.md). If your
change can be additive, make it additive; a schema version bump is a
much bigger deal (see [MIGRATIONS.md](MIGRATIONS.md) for what a bump
actually obligates you to do).

## The real review bar

Per README.md's own stated vision ("Honest status over impressive
claims"): **a feature is "Implemented" only once it has a passing test
exercising the real thing** — a real subprocess, a real file write, a
real schema validation round trip — never because a type or a manifest
field merely exists. Concretely, for a core-engine change:

- A new validation rule needs a test that constructs a real invalid
  `omni.yaml`/`component.yaml` and asserts the specific diagnostic code
  it produces.
- A new resolver/graph behavior needs a test with a real multi-component
  fixture proving the behavior (see existing tests in
  `crates/omni-core/src/resolver.rs`/`graph.rs` for the pattern — they're
  colocated unit tests, not a separate `tests/` directory, since
  `omni-core` has no adapter-process boundary to test across).
- A new cache-key input needs a regression test proving a change to that
  input actually busts the cache (see
  `crates/omni-cli/tests/fullstack_http.rs::editing_the_contract_busts_the_backend_build_cache`
  for the exact shape of this kind of test).
- A new diagnostic code needs a row in
  [troubleshooting.md](troubleshooting.md) once it's real — don't
  document a code that doesn't exist yet, and don't ship a code without
  documenting it.

## Where capability-checking changes belong

If your feature changes *what the resolver checks before dispatching to
an adapter* (today: target, component kind, and operation — see
`crates/omni-core/src/resolver.rs`), remember the core's job is to check
an adapter's *declared* capability, never to assume one. A new
capability dimension needs: a schema change to `specs/adapter.schema.json`
(additive — see the table above), a resolver check before dispatch, and
a test proving an adapter that doesn't declare the new capability is
correctly rejected rather than silently invoked.

## Documentation and tests that must move together

A core feature almost always needs: a `docs/roadmap.md` row (honestly
scoped — Implemented only once tested), a mention in
[docs/ARCHITECTURE_DEEP_DIVE.md](ARCHITECTURE_DEEP_DIVE.md) if it
changes a described module's responsibility, and — if it's schema-
visible — an update to the relevant `docs/*-format.md`/
`*-specification.md` document. See
[docs/ADAPTER_API_REFERENCE.md](ADAPTER_API_REFERENCE.md) if your
change touches the `Adapter` trait or wire protocol specifically.
