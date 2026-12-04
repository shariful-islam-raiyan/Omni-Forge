# Migrating from `omni` to `rai`

OmniForge's primary CLI executable is now **`rai`**. The framework is
still called OmniForge — only the command you type changed.

## Why

Early development used `omni` as the command name. As the project moved
toward a real public release, `omni` turned out to be a common name
already used by other unrelated tools on some systems, and the project
wanted a short, distinct, `npm`/`cargo`/`go`-style command. `rai` was
chosen — distinct, easy to type, and not a generic word likely to
collide with something already on a developer's `PATH`.

The framework's own identity (OmniForge), its crate names
(`omni-core`, `omni-cli`, `omni-adapter-api`, …), its schema identifiers
(`omniforge.dev/...`), and its project manifest filename (`omni.yaml`)
are **unchanged** — only the compiled CLI binary's name changed.

## What actually changed

| Before | Now |
|---|---|
| `omni --version` | `rai --version` |
| `omni create my-app` | `rai create my-app` |
| `omni check` | `rai check` |
| `omni build web` | `rai build web` |
| `omni dev` | `rai dev` |
| `omni test` | `rai test` (and it's no longer a stub — see [docs/testing.md](testing.md)) |
| `omni package web` | `rai package web` |
| `omni doctor` | `rai doctor` |
| `omni adapter list` / `validate` | `rai adapter list` / `validate` |
| `omni seo check` / `report` | `rai seo check` / `report` |
| `cargo install --path crates/omni-cli` | unchanged — the crate is still named `omni-cli`, it just now produces two binaries: `rai` and `omni` |
| `omni.yaml` (project manifest filename) | unchanged |

## Backward compatibility: the `omni` command still works

Installing OmniForge (via any method in the README's
[Installation](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#installation) section) installs **two**
binaries from the same `omni-cli` crate, sharing 100% of the same command
logic — there is no second implementation to keep in sync:

- `rai` — the primary command. All new documentation, templates, and
  examples use this.
- `omni` — a thin compatibility shim (`crates/omni-cli/src/main_omni_compat.rs`)
  that prints a one-line deprecation warning to stderr, then runs the
  exact same code as `rai`. Every subcommand, flag, and exit code behaves
  identically.

This means existing scripts, muscle memory, or CI configuration that
still invoke `omni ...` keep working unchanged today. `omni` is
deprecated and may be removed in a future major version — if you have
automation that calls it, switch to `rai` at your convenience; there is
no urgency, but no reason to keep writing new scripts against the
deprecated name either.

## What did *not* change

- Project manifests (`omni.yaml`), component manifests (`component.yaml`),
  adapter manifests (`adapter.yaml`), and every JSON Schema under `specs/`
  — all unchanged, same filenames, same schema identifiers
  (`omniforge.dev/project/v1`, etc.).
- Existing projects need **no changes** to keep building: an `omni.yaml`
  written before this rename validates and builds identically under
  `rai`.
- Rust crate names (`omni-core`, `omni-cli`, `omni-adapter-api`,
  `omni-web-adapter`, `omni-android-adapter`, `omni-windows-adapter`) are
  unchanged — this is an internal implementation detail, not something
  `cargo install` callers need to know, but it's called out here for
  anyone reading the source.

## If `rai` conflicts with something already on your PATH

`rai` is not a common Unix/Windows system command name. If you do have an
existing `rai` on your `PATH` from something unrelated, `cargo install`
will still install OmniForge's `rai` binary to Cargo's install root
(`~/.cargo/bin` by default) — whichever one resolves first depends on
your `PATH` order. Check with `which rai` (Unix) / `Get-Command rai`
(PowerShell) before assuming which one runs, and reorder your `PATH` (or
invoke OmniForge's copy by its full path in `~/.cargo/bin`) if there's a
genuine collision. No collision has been observed or reported against
this project as of this writing.
