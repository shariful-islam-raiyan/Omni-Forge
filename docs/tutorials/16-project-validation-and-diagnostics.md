# 16 — Project validation and diagnostics

## Purpose and expected outcome

Learn to use `rai check` and `rai doctor` to catch problems before a
build, and understand the stable `E-...` diagnostic code system well
enough to self-serve most error messages without asking anyone for
help.

## Prerequisites

- [08 — Building and running your first project](08-building-and-running-your-first-project.md)

## `rai check`: validate without building

```sh
rai check
rai check --target web
rai check --json
```

`rai check` validates `omni.yaml`, discovers and validates every
component, and resolves each enabled (or the one named) target's
adapter — without writing any build output. For a target whose
adapter needs a real toolchain probe (e.g. a backend adapter), this
really invokes it in validate mode, not a dry-run simulation. Exit 1
if any target fails validation.

Run this before every build while you're learning the project format
— it's faster than a full build and gives you the same diagnostics.

## `rai doctor`: check your environment, not your project

```sh
rai doctor
```

Checks the local Rust toolchain and every built-in adapter's declared
external tool requirements, actually invoking each one (trying every
known alias — e.g. `python3`/`python`/`py` for a Python-based
adapter) rather than assuming from `PATH` alone. This answers "is my
*machine* missing something," as distinct from `rai check`'s "is my
*project* misconfigured."

**Support-status note**: there are three different "doctor" commands
in OmniForge, checking three different things — don't confuse them:

| Command | Checks |
|---|---|
| `rai doctor` | Your machine's toolchains (Rust, Python, Node, Go, JDK, Gradle, Android SDK, as relevant) |
| `rai game doctor` | Whether the *configured game engine* is installed, for a `rai game *` project |
| `rai project doctor` | Whether a project's `omniforge.lock` version provenance is compatible with the installed CLI |

## The diagnostic code system

Every error OmniForge prints carries a stable code (`E-...`) and,
usually, a concrete suggestion. Diagnostics that reference a file
include its path; diagnostics tied to a component or target are
tagged accordingly and show up that way in `--json` output (`rai
check --json`, `dist/build-report.json`).

A selection of the most common codes (the full table is
[docs/troubleshooting.md](../troubleshooting.md)):

| Code | Meaning | Fix |
|---|---|---|
| `E-PROJECT-NOT-FOUND` | No `omni.yaml` in the current directory or any parent. | Run inside a project, or `rai create <name>` first. |
| `E-SCHEMA-PROJECT` | `omni.yaml` failed JSON Schema validation. | The message includes the failing JSON pointer (e.g. `/targets/web/enabled`). |
| `E-PROJECT-UNKNOWN-TARGET` | A key under `targets:` isn't a recognized target name. | Fix the typo, or note the target is modeled but has no adapter yet. |
| `E-COMPONENT-DUPLICATE` | Two `component.yaml` files declare the same `name`. | Rename one. |
| `E-RESOLVE-NO-IMPLEMENTATION` | A component has no `implementations.<target>` entry. | The message lists which targets it *does* support. |
| `E-RESOLVE-CYCLE` | Component dependencies form a cycle. | The message prints the actual cycle path. |
| `E-ADAPTER-TOOLCHAIN-MISSING` | A required external tool couldn't be started. | Install it; `rai doctor` confirms exactly what's missing. |

## A practical workflow

1. `rai check` first, always — it catches configuration and
   resolution problems without touching `dist/`.
2. If `rai check` passes but a build still fails, the problem is
   almost always in the adapter's real execution (a script error, a
   missing toolchain) — the diagnostic's explanation usually includes
   the underlying tool's own stderr tail.
3. `rai doctor` tells you whether a failure is "my project is
   misconfigured" versus "a tool an adapter needs isn't installed."

## Try it: break something on purpose

```sh
cd examples/hello-web
# Edit web/app.yaml and reference a component that doesn't exist, then:
rai check
```

You should see `E-RESOLVE-MISSING-COMPONENT` naming exactly the
component you referenced. Revert the edit before building for real.

## Related tutorials and references

- [14 — The build pipeline](14-the-build-pipeline.md)
- [39 — Debugging, troubleshooting, and CI workflows](39-debugging-troubleshooting-and-ci.md)
- [docs/troubleshooting.md](../troubleshooting.md) — the full code table
