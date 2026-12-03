# OmniForge Game Ecosystem — Status Matrix

**Audit date**: 2026-12-03 (continuing session, same calendar day as the
previous game-development report)
**Baseline re-verified this session**: `git log` at `e69c1ee`, `main`
synced with `origin/main`, working tree clean. `cargo build --workspace`
and `cargo test --workspace` re-run from scratch (not assumed from the
prior report) — **269/269 tests passing**, matching the prior report
exactly. No drift found between what was claimed and what exists.

## Environment re-check (not assumed — checked fresh this session)

| Toolchain | Previous session | This session | Changed? |
|---|---|---|---|
| Godot | Not installed | **Still not installed** | No |
| Unreal Engine | Not installed, no Epic Launcher | **Still not installed** | No |
| Android NDK / `sdkmanager` | Missing | **Still missing** | No |
| Android SDK (platforms/build-tools/platform-tools/emulator) | Present | **Still present**, unchanged | No |
| **Unity** | Not checked / not present | **Unity 6000.5.7f1 installed** at `C:\Program Files\Unity\Hub\Editor\6000.5.7f1`, via Unity Hub | **Yes — new finding** |
| Unity Android module | n/a | **Not installed** (only `WebGLSupport`, `windowsstandalonesupport` present under `PlaybackEngines`) | n/a |
| Unity license activation | n/a | **No license file found** (`%APPDATA%\Unity\Unity_lic.ulf` / `%LOCALAPPDATA%` equivalent absent) — the editor has never been activated with a Unity ID | n/a |
| Rust/Cargo (for a Bevy integration) | Present (project's own hard dependency) | **Still present** | No |

**This session's explicit decisions** (asked directly, per this task's
own instruction not to silently download large software or alter
system configuration): the user declined to have this session install
Godot, and declined to have this session install the Android NDK/
cmdline-tools. Both remain real, environment-level blockers, not
implementation gaps — see the matrix below for exactly what that does
and does not block.

## Status legend

Per this task's own required vocabulary: **Implemented**,
**Unit tested**, **Integration tested**, **Verified with real engine**,
**Built successfully**, **Installed and launched**, **Tested on
physical device**, **Planned**, **Blocked**. A row below states the
*highest* status actually reached — e.g. "Implemented, Unit tested"
means no integration/real-engine verification has happened yet, which
is an honest, different claim from "Verified with real engine."

## Core game-engine orchestration (re-verified from the prior session)

| Component | Status | Evidence |
|---|---|---|
| `specs/game-project.schema.json` + `omni.yaml`'s `game.entry` field | Implemented, Unit tested | `crates/omni-core/src/schema.rs` tests; unchanged since last session |
| `GameEngineAdapter` contract (`crates/omni-game-api`) | Implemented, Unit tested | Unchanged |
| `godot` adapter — detection, structural validation, artifact inspection | Implemented, Unit tested, Integration tested (against the real `examples/open-world-android` project, via `rai game validate`) | Unchanged; `rai game validate` re-run this session, still passes |
| `godot` adapter — real engine invocation (import/headless-validate/export) | Implemented, **Blocked** (no real Godot binary on this machine) | `crates/omni-godot-adapter/tests/compile.rs::builds_a_real_android_export_end_to_end` exists and is gated behind `OMNIFORGE_RUN_GODOT_E2E=1`; re-run this session, still correctly skips with the reason printed |
| `unreal` adapter — installation/`.uproject`/UAT discovery | Implemented, Unit tested | Unchanged |
| `unreal` adapter — any build-affecting operation | **Blocked** (no Unreal installation) | Unchanged |
| `rai game init/validate/engines/doctor/dev/build/export/test` | Implemented, Integration tested | 9 CLI tests in `crates/omni-cli/tests/game_command.rs`, re-run this session, all pass |
| `examples/open-world-android` (world/player/vehicle/NPCs/mission/HUD/save) | Implemented, **Blocked on run-verification** (never opened in a real Godot editor) | Unchanged from last session — see that example's own README |

**Nothing above has regressed or drifted.** The prior session's
"IMPLEMENTED" rows are still accurate; nothing claimed "VERIFIED" that
wasn't actually re-checked.

## What this session adds (tracked live in `OMNIFORGE_GAME_ECOSYSTEM_PLAN.md`)

| Area | Status at the *start* of this session | Target this session |
|---|---|---|
| A third, genuinely-buildable-today engine (Bevy, pure Rust, zero new installs needed) | Not started | Implement + **actually build and run it**, since this is the one engine this environment can verify end-to-end right now |
| Unity detection (install/version/module/license-aware) | Not started | Implement real detection + module/license inspection; build/export honestly Blocked (no license, no Android module) |
| `rai game info/assets/templates` | Not started | Implement only with genuine functionality |
| `docs/game-types/*.md` (20 genre guides) | Not started | Write all 20, each honestly scoped to what OmniForge/the available engines can actually do for that genre today |
| `docs/game-types/gta-style-open-world.md` | A short mention existed in `docs/game-development/open-world-architecture.md`; no dedicated genre guide | Write the comprehensive guide this task requires |
| `docs/game-systems/*.md` (20 system guides) | Not started | Write all 20 |
| Additional starter projects | Only `examples/open-world-android` exists | Add a real, buildable Bevy starter; consider additional Godot-authored (unverified) starters if time allows |
| Master game-development docs (README index, engine comparison, toolchain/Android setup, architecture, assets, FAQ, troubleshooting, roadmap) | `docs/game-development/overview.md` + 6 other focused docs exist from last session | Reorganize/add the specific files this task names, without deleting or duplicating the existing, still-accurate docs |

## Why Godot/Unreal/Android-build status is unchanged

Both gating questions (install Godot; install the Android NDK/
cmdline-tools) were asked again this session, explicitly, given this
task's heavy emphasis on real build/install/launch/performance
evidence — and both were declined again. This is not a session that
skipped asking; it is a session that asked and received the same
answer. Every claim in this document and every doc this session writes
reflects that honestly: Priority 1 ("finish real Godot Android
integration") and Priority 2 ("make the vertical slice actually
import/run/build/testable on Android") are **environment-blocked**,
not implementation-blocked — the code to do all of this already
exists and is tested as far as it can be without the real binary.

## Unity: a new, partial opportunity, also currently blocked

Unity 6 being installed is real progress potential, but two independent
blockers remain, neither resolvable by this session alone:

1. **No Android Build Support module.** Only WebGL and Windows
   standalone support are installed. Installing the Android module
   through Unity Hub was not asked about separately because blocker #2
   makes it moot regardless.
2. **No activated license.** Unity requires a signed-in, licensed
   editor (even the free Personal tier needs a one-time Unity ID
   login/activation) before *any* build — including a batchmode
   Windows standalone build with the module already present — will
   succeed. Logging into a Unity ID is an account action only the
   user can perform interactively; it is not something this session
   can do or should attempt on the user's behalf.

This session therefore implements real Unity *detection* (installed
editor version, installed modules, license-file presence) — genuinely
useful (`rai game doctor`/`rai game engines` will report Unity
accurately) — and documents the build blocker honestly rather than
attempting a batchmode build that would simply fail.

## Next real steps requiring the user

1. Install Godot (if/when ready) — unlocks real Android export,
   install, launch, and performance measurement for the existing
   vertical slice with **zero additional code changes needed** (the
   adapter and the gated E2E test already exist and are waiting).
2. Log into Unity Hub with a Unity ID and install the Android Build
   Support module (if Unity integration is wanted) — unlocks real
   Unity build verification the same way.
3. Everything else in this document's "target this session" column is
   this session's own work to do, not the user's.
