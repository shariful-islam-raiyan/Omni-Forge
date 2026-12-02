# Upgrading

The full policy (semver rules, schema/adapter compatibility, what
triggers which version bump) lives in [versioning.md](versioning.md).
This page is the short, practical checklist.

## Upgrading the `rai` CLI

```sh
rai --version                                   # 1. note your current version
# 2. read CHANGELOG.md for anything between your version and the latest
cargo install --git https://github.com/shariful-islam-raiyan/Omni-Forge \
  --branch main omni-cli --force                # 3. reinstall
rai --version                                   # 4. confirm the new version
rai doctor                                      # 5. confirm your toolchains are still detected
```

`--force` is required — `cargo install` will not silently overwrite an
existing binary otherwise. If step 3 fails, your previous binary is
untouched (Cargo builds the replacement fully before swapping it in), so
there is no broken intermediate state to recover from.

## Upgrading an existing project's `omni.yaml`

Schema changes within a version are additive-only — an existing project
keeps building unchanged against a newer `rai`. To adopt something new:

1. Find the relevant doc for the feature you want (e.g.
   [testing.md](testing.md) for `rai test`'s `test:` block).
2. Add the new optional field(s) to your `omni.yaml`.
3. Run `rai check` to confirm it still validates.

No migration script is needed, because nothing requires rewriting
existing content — see [versioning.md](versioning.md#schema-compatibility)
for why that's a deliberate design constraint, not an accident.

## Migrating from the `omni` command to `rai`

A CLI rename, not a project change — see
[migration-omni-to-rai.md](migration-omni-to-rai.md). Nothing in your
`omni.yaml` needs to change; `omni` still works today as a deprecated
alias.
