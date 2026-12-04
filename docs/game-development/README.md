# Game development with OmniForge — start here

This is the entry point into this project's entire game-development
documentation. If you're new to game development, to OmniForge, or
both, read this page top to bottom before jumping into a genre guide.

**One honest sentence to start with**: OmniForge orchestrates real
game engines; it does not replace them, and nothing documented here
has produced a finished, shippable game. What exists is a real
foundation — see [`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/OMNIFORGE_GAME_ECOSYSTEM_STATUS.md)
at the repository root for the exact, current, itemized state.

## 1. What game development means

Making a game means building, at minimum: something the player sees
and controls (rendering + input), something that reacts to their
actions (game logic), and a way to package that into something that
runs on a target device (a build/export pipeline). Different genres
emphasize different pieces — see [2. How to choose a genre](#6-how-to-choose-a-game-genre)
below.

## 2. What a game engine does

A game engine (Godot, Unity, Unreal, Bevy, ...) provides the actual
runtime: a renderer, a physics engine, an audio mixer, an input
system, and (for most of them) an editor to author scenes/levels. This
is real, substantial software that takes a team of engineers years to
build — which is exactly why OmniForge orchestrates one rather than
reimplementing any part of it.

## 3. What OmniForge does and does not do

**Does**: project configuration (`game.yaml`, schema-validated),
engine detection, real subprocess orchestration (headless validation,
asset import, builds, exports), artifact verification, and a
consistent CLI (`rai game *`) across every supported engine.

**Does not**: render a single frame, step physics, play a sound, or
make any creative decision about your game. See
[`docs/game-development/overview.md`](overview.md) for the fuller
architectural explanation of this boundary.

## 4. How OmniForge talks to game engines

Through the `GameEngineAdapter` trait (`crates/omni-game-api`) — one
implementation per engine (`crates/omni-godot-adapter`,
`crates/omni-unreal-adapter`, `crates/omni-bevy-adapter`,
`crates/omni-unity-adapter`), each doing real, engine-specific work
(real CLI flags for Godot, real `cargo` invocations for Bevy, real
filesystem detection for Unity) behind one common interface. See
[`docs/game-development/engine-adapters.md`](engine-adapters.md).

## 5. Which engines actually work today, on this project's own machine

| Engine | Install status here | Build status here |
|---|---|---|
| **Bevy** | Always available (it's a Rust crate — `cargo`/`rustc` already exist) | **Real, verified** — `examples/bevy-2d-platformer` and `examples/bevy-3d-thirdperson` both built and ran |
| **Godot** | Not installed (declined — see the ecosystem status doc) | Blocked, code exists and is tested as far as possible without the binary |
| **Unreal** | Not installed (needs an Epic account + 30-100GB) | Blocked, detection/`.uproject`-validation only |
| **Unity** | Installed (6000.5.7f1) but **not licensed**, no Android module | Blocked — this adapter deliberately never attempts an unlicensed batchmode build |

Full detail: [`docs/decisions/0020-game-engine-selection.md`](../decisions/0020-game-engine-selection.md)
and [`ENGINE-COMPARISON.md`](ENGINE-COMPARISON.md).

## 6. How to choose a game genre

Browse [`docs/game-types/`](../game-types/README.md) — 20 guides, one per
genre, each with an engine recommendation and an honest "what's
implemented vs. planned" breakdown. If you want the project's own
flagship target, go straight to
[`docs/game-types/gta-style-open-world.md`](../game-types/gta-style-open-world.md).
If you want to see something real and already working, start with
[`docs/game-types/2d-platformer.md`](../game-types/2d-platformer.md)
(Bevy, genuinely built and run this session).

## 7. How to choose an engine

See [`ENGINE-COMPARISON.md`](ENGINE-COMPARISON.md) for the full,
sourced comparison. Short version: Bevy if you want to start building
*right now* with zero installs; Godot if you want a real editor and
are willing to install it; Unreal/Unity only if their real
prerequisites (an Epic account + large download; a Unity ID + license
activation) are things you're ready to do yourself.

## 8. What software needs to be installed

See [`TOOLCHAIN-SETUP.md`](TOOLCHAIN-SETUP.md) for the full per-engine
breakdown, and [`ANDROID-SETUP.md`](ANDROID-SETUP.md) specifically for
Android export prerequisites.

## 9. How to create a game project

```sh
rai create my-project      # scaffolds the base rai project
cd my-project
rai game init              # scaffolds a minimal Godot game.yaml + project
# edit omni.yaml to add:
#   game:
#     entry: game/game.yaml
rai game validate
```

Or copy a real starter directly — see
[`#11-example-projects--starter-templates`](#11-example-projects--starter-templates)
below.

## 10. How to add assets, develop gameplay, test, build, optimize, and publish

- Assets: [`ASSET-PIPELINE.md`](ASSET-PIPELINE.md)
- Gameplay systems: [`docs/game-systems/`](../game-systems/README.md) (20 guides)
- Testing: `rai game test`, plus each genre/system guide's own Testing
  section
- Building for Android: [`ANDROID-SETUP.md`](ANDROID-SETUP.md) +
  [`android-export.md`](android-export.md)
- Building for desktop: `rai game build windows` (real, verified for
  Bevy today)
- Performance/optimization: [`mobile-optimization.md`](mobile-optimization.md),
  [`docs/game-systems/performance-optimization.md`](../game-systems/performance-optimization.md)
- Publishing: **not covered** — no example in this repository has
  reached a publishable state; see
  [`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/OMNIFORGE_GAME_ECOSYSTEM_STATUS.md)

## 11. Example projects / starter templates

Run `rai game templates` for the live, authoritative list. As of this
writing:

| Template | Engine | Genre | Verified? |
|---|---|---|---|
| `examples/bevy-2d-platformer` | Bevy | 2D platformer | **Built and launched** this session |
| `examples/bevy-3d-thirdperson` | Bevy | 3D third-person movement | **Built** this session (see its own README) |
| `examples/open-world-android` | Godot | GTA-inspired open-world | Schema/CLI-validated; engine execution Blocked |

## 12. A learning path for beginners

1. Read this page fully (you just did).
2. Build and run `examples/bevy-2d-platformer` yourself — it's real,
   it works, and it's the fastest way to see the whole pipeline
   (`rai game validate` → `build windows` → run the `.exe`) succeed on
   your own machine.
3. Pick a genre from `docs/game-types/` that matches what you actually
   want to build.
4. Read that genre's recommended engine section, then
   `TOOLCHAIN-SETUP.md` for exactly what to install.
5. `rai game init` (Godot) or copy a Bevy starter's `Cargo.toml` shape,
   and start replacing placeholder content with your own.
6. Reference `docs/game-systems/` for each system you need, in the
   order your genre guide's roadmap suggests.

## See also

- [`FAQ.md`](FAQ.md) · [`TROUBLESHOOTING.md`](troubleshooting.md) ·
  [`ROADMAP.md`](ROADMAP.md) · [`GAME-ARCHITECTURE.md`](GAME-ARCHITECTURE.md)
- [`../../OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/OMNIFORGE_GAME_ECOSYSTEM_STATUS.md) —
  the authoritative, current feature-by-feature status matrix.
