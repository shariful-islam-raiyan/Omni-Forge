# Tutorial 23: Understanding backend integration

**Status:** Implemented. Six interchangeable adapters exist for the
`backend` target.

## Purpose and expected outcome

Understand the `backend` target's shape, why six different adapters can
all target it, and how to pick one for a given component.

## Prerequisites

- [Tutorial 12](12-language-and-platform-adapters.md) completed.

## One target, six adapters

Unlike `web` (one adapter, `web-static`) or `android` (one adapter,
`android-gradle`), the `backend` target has **six** real, interchangeable
adapters, each a `service`-kind component can pick via
`implementations.backend.adapter`:

| Adapter | Language | Execution model | OS verification |
|---|---|---|---|
| `python-backend` | Python | Interpreted | Implemented |
| `node-backend` | JavaScript | Interpreted | Implemented (Windows verified; macOS/Linux unverified) |
| `typescript-backend` | TypeScript | Type-checked (`tsc --strict`), then interpreted | Implemented (Windows verified; macOS/Linux unverified) |
| `go-backend` | Go | Compiled to a native executable, run directly | Implemented (Windows verified; macOS/Linux unverified) |
| `rust-backend` | Rust | Compiled to a native executable, run directly | Implemented |
| `java-backend` | Java | Compiled to `.class` bytecode, run with `java -cp` | Implemented (Windows verified; macOS/Linux unverified) |

"Implemented (Windows verified; macOS/Linux unverified)" means: the code
is real and tested on Windows, but this project's own development machine
is Windows-only, so macOS/Linux-specific code paths (e.g. toolchain-alias
discovery) have not been exercised on a real macOS/Linux machine. This is
stated explicitly in each adapter's own ADR rather than left implicit.

## Why so many adapters share one mechanism

Every adapter above is wrapped in the same generic `ProcessAdapter`
(`crates/omni-adapter-api/src/process.rs`) — a language-neutral,
out-of-process execution engine that spawns a real interpreter/compiler,
speaks a versioned JSON wire protocol, enforces a timeout, and verifies
every claimed artifact actually exists. `node-backend`, `typescript-backend`,
`go-backend`, and `rust-backend` were each added with **zero** changes to
this mechanism's public surface — concrete proof the protocol really is
language-neutral, not something the next four examples happen to have in
common by coincidence. See [Tutorial 12](12-language-and-platform-adapters.md)
and [docs/adapter-protocol.md](../adapter-protocol.md).

## The convention every `backend` component source follows

Regardless of language, a `service`-kind component's script/source is
invoked as `<interpreter-or-binary> <source> <run-config.json>`, where
`run-config.json` is the component's merged, validated inputs as a flat
JSON object. The script is expected to run to completion (it is **not**
treated as a long-running server during a build) and exit — its captured
stdout and a copy of itself become build artifacts under `dist/backend/`.
A separate, optional `--serve <port>` convention (used by
`examples/hello-fullstack`'s `python-backend` component) lets the *same*
script also act as a real long-running HTTP server when `rai dev` starts
it that way — see [Tutorial 22](22-full-stack-project-and-api-contract.md).

## Picking an adapter

There is no "best" adapter here — pick based on which language your
backend logic is actually written in, and which toolchain is on your
machine:

- Interpreted (Python/Node/TypeScript) — faster to iterate, no compile
  step, needs the interpreter installed at runtime.
- Compiled, run directly (Go/Rust/Java) — no interpreter needed to *run*
  the output, but needs the compiler installed at *build* time; `dev`
  (live-reload serving) is **not** declared by any of these three, because
  the generic dev-serve convention assumes an interpreter-based launcher —
  a real, open gap, not a silent workaround.

## Related tutorials

- [Tutorial 24: The Python adapter](24-the-python-adapter.md)
- [Tutorial 25: Node.js and JavaScript integration](25-nodejs-and-javascript-integration.md)
- [Tutorial 26: TypeScript integration](26-typescript-integration.md)
- [Tutorial 27: Go and other language adapters](27-go-and-other-language-adapters.md)
- [docs/adapter-protocol.md](../adapter-protocol.md), [docs/component-specification.md](../component-specification.md)
