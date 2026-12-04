# Migration policy

This document covers two different things under one name, and keeps
them clearly separated:

1. **What exists today**: `rai project upgrade`, a narrow, real,
   tested command that back-fills a *missing* `omniforge.lock` file. It
   does not migrate anything between schema versions, because there is
   currently only one schema version (`project_schema_version = 1`,
   `omniforge.dev/project/v1`) for every document OmniForge reads. Do
   not describe this command as a migration engine — it isn't one.
2. **What is planned**: the policy a real schema-migration engine would
   need to follow, once a second schema version actually exists to
   migrate from. This section is explicitly a **design contract for
   future code**, not a description of anything implemented now. No
   speculative migration engine has been built merely to make this
   document look more complete — see
   [docs/roadmap.md](roadmap.md)'s "Schema version migration tooling:
   Planned" row.

## What `rai project upgrade` actually does (today, real)

Source: `crates/omni-cli/src/commands/project.rs::upgrade`.

- If a compatible `omniforge.lock` already exists, it prints "nothing
  to upgrade" and exits 0 — it **never overwrites an existing,
  compatible lock file**.
- If an existing lock reports a `project_schema_version` *newer* than
  this CLI's `CURRENT_PROJECT_SCHEMA_VERSION`, it refuses and exits 1
  with a message to upgrade `rai` itself first — it never guesses at
  how to downgrade or reinterpret a newer schema.
- If no lock exists at all (a project created before version-provenance
  tracking, or one with the file manually deleted), it creates one,
  explicitly stamping `created_at` with **today's date** and printing a
  note that this is not the project's real original creation time.
  Author is pulled from the existing `omni.yaml`'s `metadata.author` if
  present, otherwise left empty.

That's the entire real behavior. It is a back-fill utility for one
specific file, not a general migration framework. See
[docs/cli-reference.md](cli-reference.md#rai-project-infoversiondoctorupgrade)
and [docs/versioning.md](versioning.md#framework-version-vs-project-version).

## When a schema version should actually change

Per [docs/versioning.md](versioning.md#what-triggers-each-kind-of-change-concretely),
a schema version bump (e.g. `omniforge.dev/project/v1` →
`omniforge.dev/project/v2`) is reserved for a **genuinely breaking**
change to that document's meaning — not every new field. The existing,
deliberate practice (see `project.rs`'s `test`/`framework`/`metadata`
fields, all added without a version bump) is to add new fields as
optional with sensible defaults specifically so a version bump is rare.
Concretely, a version bump is warranted when:

- An existing, valid document of the old version would be
  **misinterpreted** (not merely incomplete) by code written against
  the new version.
- A field's type or meaning changes incompatibly (e.g. a string becomes
  a structured object).
- A previously-optional concept becomes mandatory in a way that makes
  old documents invalid.

A version bump is **not** warranted for: a new optional field with a
safe default, a new enum variant that old code simply never produces, a
new CLI subcommand, or a bug fix that doesn't change the document
format's meaning.

## Backward-compatibility expectations

- An old, valid document must keep validating under **its own**
  declared schema version forever — a new schema version is additive
  alongside the old one, not a replacement that invalidates it. See
  `project.rs`'s `GameConfig` field: adding `game:` as an optional block
  did not require every pre-existing `omni.yaml` to add it.
- `rai` (any future version) must be able to **read** a document
  declaring an older, still-supported schema version and either (a)
  handle it directly if the format is unchanged, or (b) explicitly
  upgrade it through a real migration step (see the contract below) —
  never silently reinterpret an old document's fields under new-version
  semantics.
- A document declaring a schema version **newer** than the running
  `rai` understands must fail clearly and safely (exactly what
  `ProjectLock::is_schema_supported()` already does for
  `project_schema_version`) — never attempt to "mostly" parse it.

## How to introduce a breaking change (the future contract)

When a second schema version for some document actually becomes
necessary, the migration code that handles it should satisfy all of the
following before being merged:

1. **The old schema version keeps its own validator.** Both
   `specs/<kind>.schema.json` (old) and a new, separate schema document
   for the new version coexist — never edit the old schema file to
   describe the new shape (see `docs/architecture.md`'s "every document
   carries an explicit `schema:` field; an unrecognized value is
   rejected... rather than silently coerced").
2. **A pure, deterministic migration function**: `old_document ->
   Result<new_document, MigrationError>`, with no side effects (no
   writing to disk inside the conversion function itself) — the caller
   decides when/whether to persist the result.
3. **Migration is opt-in and explicit for the user**, mirroring
   `rai project upgrade`'s existing posture: never silently rewrite a
   user's file as a side effect of an unrelated command (like `rai
   build`). A dedicated command or flag should trigger it.
4. **The original file is never overwritten in place without a backup
   path** — write the migrated output to a new file (or require
   `--force`/explicit confirmation) so a failed or incorrect migration
   doesn't destroy the only copy of the user's original data. This
   mirrors `rai project upgrade`'s own "never overwrite an existing,
   compatible lock" discipline, extended to "never destroy the
   pre-migration original either."
5. **A failed or interrupted migration must leave the original
   document valid and untouched.** The write step should be the last
   step, after the migration function has already produced a complete,
   validated result — never a partial, in-place rewrite that could be
   left half-done by a crash or a Ctrl-C.
6. **Tests required, mirroring `project_lock.rs`'s own test style**:
   - A round-trip test: old document → migrate → new document → verify
     every field maps correctly.
   - A rejection test: a document from an *even older* or malformed
     version fails clearly rather than being partially migrated.
   - A no-op test: running the migration against an already-current
     document either refuses cleanly or is a verified no-op — never
     double-applies.
   - A corruption-resistance test: if the migration is interrupted
     (simulate by not calling the final write step), the original file
     must be byte-identical to before the attempt.
7. **Documentation**: the new schema version gets its own entry in
   [versioning.md](versioning.md#what-triggers-each-kind-of-change-concretely)'s
   "what triggers a bump" table, a dated entry in `CHANGELOG.md`
   explaining exactly what changed and why, and (if the format is
   user-facing, like `omni.yaml`) an update to
   [upgrading.md](upgrading.md)'s practical checklist.

## Deprecation policy

- A deprecated field, command, or behavior is announced in
  `CHANGELOG.md` **before** removal, with a concrete version number for
  when removal will happen.
- A deprecated CLI command keeps working with a clear, printed warning
  for at least one MINOR release before being removed — the existing
  `omni` → `rai` rename is the real precedent: `omni` still runs every
  command `rai` does, printing one deprecation line to stderr first
  (see [migration-omni-to-rai.md](migration-omni-to-rai.md)), rather
  than being deleted outright.
- Retiring old compatibility behavior (e.g. eventually removing the
  `omni` alias) requires: a `CHANGELOG.md` entry announcing the
  timeline, a MAJOR version bump when it actually happens (removing a
  working command is a breaking change per
  [versioning.md](versioning.md#what-triggers-each-kind-of-change-concretely)),
  and the removal itself landing as its own, clearly-labeled commit —
  never silently folded into an unrelated change.

## Avoiding data loss during any migration

The non-negotiable rule, stated once so every future migration can be
checked against it: **a migration must never be the only copy of the
transformation.** Either the original file survives unchanged next to a
newly-written migrated file, or the user is required to pass an
explicit flag acknowledging in-place replacement, or (ideally) both —
automatic, silent, in-place, unconfirmed rewriting of user data is not
acceptable at any point in this project's migration story, matching
`rai project upgrade`'s own existing, tested discipline.
