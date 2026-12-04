# Maintainers guide

Written for whoever has merge rights on this repository — currently
the project's creator, [Shariful Islam Raiyan](https://github.com/shariful-islam-raiyan),
and anyone else explicitly granted collaborator/admin access. If you're
contributing without merge rights, see
[docs/CONTRIBUTION_WORKFLOW.md](CONTRIBUTION_WORKFLOW.md) instead.

## Reviewing a pull request

Check, roughly in this order:

1. **Does the core stay language-neutral?** `omni-core` and
   `omni-adapter-api` must never gain code that parses a specific
   target language (JavaScript, Python, Go, Dart, C++, GDScript, ...).
   If a PR adds that kind of logic to either crate, it almost certainly
   belongs in an adapter crate instead — this is the single most
   structurally important rule in [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md).
2. **Is every new claim of "Implemented" backed by a passing test
   exercising the real thing?** A new type, a manifest field, or a doc
   sentence is not enough — look for a real subprocess invocation, a
   real HTTP request, a real compiled artifact, matching the status
   vocabulary in [docs/roadmap.md](roadmap.md). If a PR's own
   description says something works but the tests only check a stub,
   ask for either the real test or an honest "Partial"/"Planned" label.
3. **Does a new adapter pass the conformance suite?**
   (`omni_adapter_api::conformance::check_manifest_invariants` — see
   [docs/adapter-protocol.md](adapter-protocol.md#conformance).) Check
   the PR's test file calls it.
4. **Are capabilities checked before dispatch, not assumed?** The
   resolver (`omni_core::resolver::resolve`) is the single place that
   should be verifying an adapter declares a target/kind/operation
   before it's invoked — a PR that adds a new path bypassing this check
   is a real architectural regression, not a style nit.
5. **Are there dependency additions that weren't clearly necessary?**
   [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md) asks contributors to prefer
   the standard library; a new `Cargo.toml` dependency should have an
   obvious reason in the PR description.
6. **Is documentation updated in the same PR**, not deferred? See
   [docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md) for the checklist
   a submitter should already have run through.
7. **Do `doc_coverage.rs` and `doc_links.rs` still pass?** These catch
   an undocumented CLI subcommand or a broken internal doc link
   mechanically — if CI is green here, that specific class of gap is
   ruled out; it is not a substitute for actually reading the
   documentation change.

## Deciding whether a change needs a new ADR

This repository records non-obvious design decisions as numbered
Architecture Decision Records under `docs/decisions/` (20 exist today
— `0001-crate-count.md` through `0020-game-engine-selection.md`; check
the directory for the current count and the next free number before
writing one). Write a new ADR when a PR does any of the following, not
for routine feature additions:

- Chooses one of several plausible designs for a reason that isn't
  obvious from the code alone (e.g. why `web-static` renders
  in-process while `python-backend` is out-of-process — ADR 0002).
- Changes or supersedes an earlier decision (write a new ADR that says
  so explicitly, as [ADR 0009](decisions/0009-unified-dev-process-lifecycle.md)
  did for [ADR 0007](decisions/0007-backend-dev-server-is-example-scoped.md)
  — don't silently edit the old one).
- Picks a scope boundary that a future contributor might reasonably
  question (e.g. why the API contract format is deliberately not
  OpenAPI — [ADR 0008](decisions/0008-api-contract-is-a-custom-format.md)).

A routine new adapter following an already-established pattern (a
sixth backend language shaped just like the first five) generally
doesn't need its own ADR unless it makes a new kind of trade-off.

## Merging

Prefer squash-merge or a clean merge commit per the repository's
existing history style (`git log --oneline` to see the convention in
use) — avoid merging a branch with a long, noisy "fix review comments"
commit history if GitHub's squash option is available and the
contributor hasn't asked to preserve individual commits for a reason.

## Handling a breaking change

A breaking change (an existing valid `omni.yaml` stops building, a
documented CLI command's behavior changes incompatibly, a schema's
existing fields change meaning) is a MAJOR version bump under this
project's semver policy — see [docs/versioning.md](versioning.md) and
[docs/COMPATIBILITY.md](COMPATIBILITY.md). Before merging one:

- Confirm it's genuinely necessary — this project's own practice,
  documented in `CONTRIBUTING.md` and `docs/versioning.md`, is to avoid
  breaking changes where realistically possible even pre-1.0.
- Confirm `CHANGELOG.md` calls it out loudly, not as a one-line note
  among routine additions.
- Confirm there's a migration path documented (or explicitly "there is
  none, and here's why") per [docs/MIGRATIONS.md](MIGRATIONS.md).

## Release responsibilities

See [docs/RELEASE_PROCESS.md](RELEASE_PROCESS.md) for the full
lifecycle and [docs/RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for the
concrete pre-flight list. For day-to-day repository upkeep beyond a
single release (dependency updates, CI health, schema evolution), see
[docs/MAINTENANCE_PLAYBOOK.md](MAINTENANCE_PLAYBOOK.md).

## Handling security reports

Private vulnerability reports arrive via GitHub's Security Advisories
flow (see [SECURITY.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/SECURITY.md)) — never discuss an unpatched
vulnerability in a public issue or PR. Triage, fix, and coordinate
disclosure timing privately; only make the advisory public once a fix
is released.
