# 40. Extending OmniForge and contributing a new capability

## Purpose and expected outcome

A short capstone pointing you at the right document for whatever you
want to do next — this tutorial deliberately stays brief, since the
developer-guide documents it links to cover each topic in real depth.

## Prerequisites

- Whichever tutorials matched what you've been building (see
  [docs/tutorials/README.md](README.md) and
  [docs/tutorials/LEARNING_PATHS.md](LEARNING_PATHS.md) for a guided
  route).

## Where to go next, by what you want to do

| You want to... | Start here |
|---|---|
| Add a new backend language adapter | [docs/ADDING_A_LANGUAGE.md](../ADDING_A_LANGUAGE.md) |
| Add any other kind of adapter | [docs/ADDING_AN_ADAPTER.md](../ADDING_AN_ADAPTER.md), and [37. Creating a custom adapter](37-creating-a-custom-adapter.md) |
| Add a new platform target | [docs/ADDING_A_PLATFORM.md](../ADDING_A_PLATFORM.md) |
| Add a new game engine integration | [docs/ADDING_A_GAME_ENGINE.md](../ADDING_A_GAME_ENGINE.md) |
| Add a new CLI command or flag | [docs/ADDING_A_CLI_COMMAND.md](../ADDING_A_CLI_COMMAND.md) |
| Add a core engine feature | [docs/ADDING_A_CORE_FEATURE.md](../ADDING_A_CORE_FEATURE.md) |
| Understand the whole codebase before touching anything | [docs/DEVELOPER_GUIDE.md](../DEVELOPER_GUIDE.md) and [docs/ARCHITECTURE_DEEP_DIVE.md](../ARCHITECTURE_DEEP_DIVE.md) |
| Set up your development environment | [docs/DEVELOPMENT_SETUP.md](../DEVELOPMENT_SETUP.md) |
| Find out what's already planned or missing | [docs/roadmap.md](../roadmap.md) and the root [ROADMAP.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/ROADMAP.md) |
| Actually submit a change | [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md), [docs/FIRST_CONTRIBUTION.md](../FIRST_CONTRIBUTION.md), and [docs/PULL_REQUEST_GUIDE.md](../PULL_REQUEST_GUIDE.md) |

## The non-negotiable ground rules (from CONTRIBUTING.md)

- The core (`omni-core`, `omni-adapter-api`) must stay language-neutral
  — no parsing of JavaScript/Python/Dart/Rust/COBOL source for ordinary
  orchestration. Language-specific logic belongs in an adapter crate.
- A capability is only "Implemented" once it has a passing test
  exercising the real thing — never because a type or a manifest entry
  exists.
- Adapters declare capabilities explicitly; the core checks them before
  dispatching, never assumes.
- New adapters pass the conformance suite
  (`omni_adapter_api::conformance::check_manifest_invariants`).
- Don't add a dependency without a clear need — prefer the standard
  library.

## A realistic first contribution

If you're not sure where to start, `docs/roadmap.md` and the root
`ROADMAP.md` both separate "Implemented" from "Planned"/"Blocked" for
every feature in the project. A Planned item with no environment
blocker (unlike, say, an iOS adapter, which genuinely needs a macOS
host) is usually the most approachable first contribution — see
[docs/FIRST_CONTRIBUTION.md](../FIRST_CONTRIBUTION.md) for a concrete
walkthrough of picking one and opening your first pull request.

## Related tutorials

This is the last tutorial in the numbered series — from here, the
developer guides linked above take over for anything requiring real
depth.
