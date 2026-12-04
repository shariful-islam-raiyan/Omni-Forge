# OmniForge

A language-neutral build-orchestration framework: one project
specification, one component/contract system, one CLI (`rai`) —
multiple build targets, each produced by a dedicated adapter that calls
a *real* toolchain.

Created by [Shariful Islam Raiyan](https://github.com/shariful-islam-raiyan).
Source: [github.com/shariful-islam-raiyan/Omni-Forge](https://github.com/shariful-islam-raiyan/Omni-Forge).

This website republishes this repository's own `docs/` folder — it is
not a second copy of the documentation, just a more navigable way to
read the same Markdown. If something here looks stale, the Markdown
file in the repository is the thing to fix; this site rebuilds from it.

## Where to start

- **New to OmniForge?** Read [Introduction](tutorials/01-introduction.md),
  then [Why OmniForge](why-omniforge.md) and
  [When to Use OmniForge](WHEN_TO_USE_OMNIFORGE.md) to decide if it's
  the right tool for what you're building.
- **Ready to try it?** [Getting Started](getting-started.md) and the
  [tutorial library](tutorials/README.md) (40 tutorials, organized into
  [learning paths](tutorials/LEARNING_PATHS.md) by goal) walk through
  everything hands-on.
- **Evaluating it against other tools?** [Comparison](COMPARISON.md)
  and [Benefits](BENEFITS.md) are a fair, honest accounting — including
  where other tools remain the better choice.
- **Contributing or maintaining?** Start at the
  [Developer Guide](DEVELOPER_GUIDE.md), then
  [Repository Map](REPOSITORY_MAP.md) and, if you're taking over
  maintenance, [New Maintainer Handoff](NEW_MAINTAINER_HANDOFF.md).

## What's real, what's planned

This project's documentation makes a consistent, load-bearing
distinction between **Implemented** (a passing test exercises the real
thing), **Verified** (a real external toolchain actually produced a
real artifact), **Partial**, **Planned**, and **Blocked** (real code,
waiting on a missing toolchain/environment). See
[README's status table](https://github.com/shariful-islam-raiyan/Omni-Forge#current-implementation-status)
and [the detailed roadmap](roadmap.md) for exactly what that means for
every feature — nothing on this site claims more than the real code and
its tests back up.
