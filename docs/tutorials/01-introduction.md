# 01. Introduction to OmniForge and RAI

## Purpose and expected outcome

By the end of this tutorial you'll understand, at a high level, what
OmniForge is, what `rai` is, what problem the project is trying to
solve, and — just as importantly — what it does **not** try to be. No
commands are run in this tutorial; it's orientation before you touch
the CLI.

## Prerequisites

None. This is the first tutorial in the series.

## What OmniForge is

OmniForge is a **language-neutral build-orchestration framework**: one
project manifest (`omni.yaml`), one component/contract system, and one
CLI (`rai`) that coordinates multiple build **targets** (`web`,
`backend`, `android`, `windows` today), each produced by a dedicated
**adapter** that calls a *real* toolchain — a real `rustc`, a real
Python interpreter, a real Gradle invocation.

OmniForge itself is implemented in Rust, but that's an implementation
detail, not an architectural claim: the core engine (`omni-core`) never
parses JavaScript, Python, Kotlin, or any other target language. All of
that language-specific work happens inside an adapter. See
[docs/architecture.md](../architecture.md) for the full picture.

`rai` is the command-line tool you actually type. It used to be called
`omni`; `omni` still works today as a deprecated compatibility alias —
see [docs/migration-omni-to-rai.md](../migration-omni-to-rai.md).

## The problem it's solving

A project with a web frontend, a backend service, and maybe a mobile
client normally needs several separate build tools, several
configuration formats, and hand-written glue to keep them pointed at
each other — ports, contracts, build order, dev-server lifecycles are
usually solved per-project, by hand, with scripts that don't
generalize. OmniForge's bet is that this *coordination* layer is
largely language-independent and can be built once, with real tests,
instead of re-invented per project.

For the full, honest version of this argument — including where
mature, single-purpose tools remain better than OmniForge at their own
job — read [docs/why-omniforge.md](../why-omniforge.md).

## What OmniForge is not

This matters as much as what it is:

- **Not a UI framework.** It has no virtual DOM, no component
  lifecycle, no reactivity system. Its one web adapter renders a
  deliberately tiny, non-Turing-complete template.
- **Not a game engine.** It orchestrates real engines (Godot, Unity,
  Unreal, Bevy) the same way it orchestrates Gradle — it never renders
  a frame or steps physics itself.
- **Not a universal replacement for any framework you already use.**
  React, Next.js, Flutter, Django, Bazel, and the rest all solve real
  problems OmniForge doesn't even attempt to solve. See
  [docs/COMPARISON.md](../COMPARISON.md) for a full, categorized
  comparison against the frameworks, platforms, and build tools people
  most often ask about.

## Should you actually use it?

[docs/WHEN_TO_USE_OMNIFORGE.md](../WHEN_TO_USE_OMNIFORGE.md) is a
scenario-by-scenario decision guide, each scenario backed by a real
example in this repository. The short version: OmniForge earns its
keep once a project genuinely spans two or more different
languages/platforms and you want one project file and one CLI across
them. For a single-language, single-platform project, it adds a layer
of indirection for no coordination benefit.

[docs/BENEFITS.md](../BENEFITS.md) lists every real, tested benefit —
and, just as importantly, the honest costs and trade-offs that come
with them.

## Where to go next

- [02. Installation and environment requirements](02-installation-and-requirements.md)
- [docs/architecture.md](../architecture.md) if you want the deep
  architectural picture before touching the CLI at all.
- The [tutorial index](README.md) for the full learning path.

## Support status

This tutorial is pure orientation — nothing here is a runtime claim
that needs a verification status.
