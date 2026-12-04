# 09 — Understanding the OmniForge architecture

## Purpose and expected outcome

By the end of this tutorial you'll be able to name OmniForge's five
architectural layers, explain which crate owns which responsibility, and
know exactly where to look in the source tree when you need to change
something. This is the mental model every later tutorial in this series
assumes.

## Prerequisites

- [01 — Introduction to OmniForge and RAI](01-introduction.md)
- A local clone of the repository (see
  [02 — Installation and environment requirements](02-installation-and-requirements.md))
  so you can open the files this tutorial references.

## The five layers

OmniForge's full, authoritative architecture reference is
[docs/architecture.md](../architecture.md) — this tutorial is a guided
walk through it, not a replacement for it. Go there for the complete
data-flow diagram and the rationale behind each design trade-off
(`docs/architecture.md#why-these-trade-offs`).

1. **Specification layer** (`specs/*.schema.json`) — versioned JSON
   Schemas for every document OmniForge reads: `omni.yaml`,
   `component.yaml`, `adapter.yaml`, the web app manifest, build
   reports, and the API contract format. Every document carries an
   explicit `schema:` field; an unrecognized value is rejected, never
   silently coerced.
2. **Core engine** (`crates/omni-core`) — loads and validates
   `omni.yaml`, discovers and validates component manifests, resolves
   which implementation serves which target, detects dependency
   cycles, and runs the local build cache. This crate **never parses**
   JavaScript, Python, Dart, Rust, or any other target language — only
   OmniForge's own specification documents. Language-specific work
   belongs in an adapter, by enforced project rule (see
   [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md)).
3. **Adapter interface and execution engine** (`crates/omni-adapter-api`)
   — the `Adapter` trait every adapter implements, the versioned
   request/response wire types for out-of-process adapters, the
   process-spawning engine (`process.rs`) that enforces no-shell/
   controlled-env/timeout discipline, and the long-lived dev-server
   process manager (`devserver.rs`) used by `rai dev`.
4. **Adapters** — connect the core to a real toolchain. See
   [12 — Language and platform adapters](12-language-and-platform-adapters.md)
   for the three implementation styles and a full list of what exists
   today.
5. **Build orchestrator and dev runtime** (`crates/omni-cli`) — ties a
   loaded project, discovered components, and the adapter registry
   together into one target's build (`orchestrator.rs`), and `rai dev`'s
   build-then-serve-everything flow (`devrun.rs`).

## The data flow, in one picture

```mermaid
flowchart TD
    A[omni.yaml] -->|load + validate| B(omni-core::loader)
    B --> C(omni-core::components::discover_components)
    C --> D(omni-core::resolver::resolve)
    D -->|ResolvedBuildPlan| E(orchestrator::build_target)
    E -->|cache hit?| F{BuildCache}
    F -->|yes: restore| G[dist/<target>/*]
    F -->|no| H(Adapter::compile)
    H --> G
    E -->|re-verify every reported artifact exists| I[dist/build-report.json]
```

This is a simplified version of the diagram in
[docs/architecture.md](../architecture.md#data-flow-for-rai-build-web-vs-rai-build-backend),
which also shows the `web` vs. `backend` target paths split out
explicitly (in-process `WebStaticAdapter` vs. a spawned
`python-backend` process).

## Why this matters for a contributor

The layering answers a question you'll hit constantly once you start
changing code: **"where does this belong?"**

- Need to add a new field to the project manifest? Layer 1
  (`specs/project.schema.json`) plus `crates/omni-core/src/spec/`.
- Need to change how components resolve or how cycles are detected?
  Layer 2 (`crates/omni-core/src/resolver.rs`, `graph.rs`).
- Need to change how an out-of-process adapter is spawned or times
  out? Layer 3 (`crates/omni-adapter-api/src/process.rs`).
- Need to add a new language or platform? Layer 4 — a new adapter
  crate. See [37 — Creating a custom adapter](37-creating-a-custom-adapter.md).
- Need a new CLI command or to change build orchestration? Layer 5
  (`crates/omni-cli/src/commands/`, `orchestrator.rs`).

If a change seems to require touching `omni-core` to understand a
target language's syntax, that's a signal the design is wrong — the
fix almost always belongs in an adapter instead.

## Common errors

This tutorial is conceptual, not hands-on, so there's no command to
run yet. If you're reading source and something doesn't match this
description, trust the source — this document (like all of OmniForge's
docs) can drift, and `docs/architecture.md` plus the actual crate it
describes are the final word.

## Related tutorials and references

- [10 — Components and component specifications](10-components-and-component-specifications.md)
- [12 — Language and platform adapters](12-language-and-platform-adapters.md)
- [14 — The build pipeline](14-the-build-pipeline.md)
- [docs/architecture.md](../architecture.md) — the full reference
- [docs/decisions/](../decisions/README.md) — every non-obvious design decision, with rationale
