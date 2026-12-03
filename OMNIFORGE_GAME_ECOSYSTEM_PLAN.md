# OmniForge Game Ecosystem — Implementation Plan & Progress Tracker

See `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` for the full audit and final
feature matrix. **This session is complete** — every phase below is
either Done or honestly Blocked on an environment dependency the user
twice declined to resolve (Godot install, Android NDK). Read this file
first when resuming a future session; it names exactly what's left.

Priority order (as given): 1 audit+Godot Android, 2 vertical-slice
real-build, 3 reusable systems, 4 genre docs, 5 system docs, 6 starter
projects, 7 additional engines, 8 testing/CI/release readiness.
**Priorities 1 and 2 are environment-blocked** (Godot install
declined, twice, across two sessions). Effort was redirected to every
phase that doesn't require the missing binary, per this task's own
instruction to "complete all independent work that can be done."

## Status legend

Implemented / Unit tested / Integration tested / Verified with real
engine / Built successfully / Installed and launched / Tested on
physical device / Planned / Blocked — same vocabulary as the status
doc, used consistently.

## Phase A — Audit (Priority 1, the part that's actually completable)

| Task | Status | Commit |
|---|---|---|
| Re-verify prior session's claims | Complete | `b86f1c0` |
| Discover and document the Unity install | Complete | `b86f1c0` |
| Re-ask Godot/NDK install permission | Complete (both declined) | n/a |
| Godot real Android integration finished | **Blocked** — environment | n/a |

## Phase B — Vertical slice real build (Priority 2)

| Task | Status | Commit |
|---|---|---|
| Real import/validate/export/install/launch/performance on Android | **Blocked** — needs the Godot install declined above | n/a |
| Everything not requiring the binary (schema, structural validation, CLI) | Complete, re-verified | `b86f1c0` |

## Phase C — Reusable game systems (Priority 3)

| Task | Status | Commit |
|---|---|---|
| Factor `examples/open-world-android`'s scripts into documented, reusable modules | Done via `docs/game-systems/*.md` (each system doc documents the real module + its API) | `297590e` |
| A genuinely new, verified engine integration (Bevy) as the session's real "systems" win | **Done — built and launched, real evidence** | `86d9439` |

## Phase D — Additional engine integrations (Priority 7, pulled forward where zero-install-cost)

| Task | Status | Commit |
|---|---|---|
| `crates/omni-bevy-adapter` + a real, buildable Bevy starter | **Done.** `examples/bevy-2d-platformer` built (5m45s) and launched | `86d9439` |
| `crates/omni-unity-adapter` (detection/module/license-aware; build Blocked) | **Done.** Found the real Unity 6000.5.7f1 install in a passing test | `86d9439` |

## Phase E — CLI additions

| Task | Status | Commit |
|---|---|---|
| `rai game info` | Done, real | `86d9439` |
| `rai game assets` | Done, real (file count/size + budget check) | `86d9439` |
| `rai game templates` | Done, real (lists all 3 shipped starters) | `86d9439`, `0f4de97` |

## Phase F — Genre documentation library (Priority 4)

| Task | Status | Commit |
|---|---|---|
| `docs/game-types/gta-style-open-world.md` (deepest priority) | Done | `036a43f` |
| Remaining 19 `docs/game-types/*.md` guides | Done | `036a43f` |

## Phase G — System documentation library (Priority 5)

| Task | Status | Commit |
|---|---|---|
| 20 `docs/game-systems/*.md` guides | Done | `297590e` |

## Phase H — Starter projects for other genres (Priority 6)

| Task | Status | Commit |
|---|---|---|
| Bevy 2D starter (real, buildable) | **Done — built, launched** | `86d9439` |
| A second Bevy starter (3D third-person) | **Done — built, launched** | `0f4de97` |
| Additional Godot-authored starters | Not done this session (time/priority trade-off — two real, verified Bevy starters were judged more valuable than more unverified Godot content) | n/a |

## Phase I — Master documentation

| Task | Status | Commit |
|---|---|---|
| `docs/game-development/README.md` (landing page) | Done | `0f4de97` |
| `ENGINE-COMPARISON.md`, `TOOLCHAIN-SETUP.md`, `ANDROID-SETUP.md`, `GAME-ARCHITECTURE.md`, `ASSET-PIPELINE.md`, `FAQ.md`, `ROADMAP.md` | Done | `d3e6fb9` |
| `TROUBLESHOOTING.md` | Merged into the existing `troubleshooting.md` (same file on this case-insensitive filesystem) rather than creating a colliding duplicate | `d3e6fb9` |
| Root README game-development section + doc index | Done | `d3e6fb9` |

## Phase J — Testing, CI, final verification, commit/push (Priority 8)

| Task | Status | Commit |
|---|---|---|
| Tests for every new piece of real code | Done — 294 passing workspace-wide (`--no-fail-fast`), up from 269 at session start | throughout |
| `cargo fmt`/`clippy -D warnings`/full workspace test suite | Done, clean | n/a (verification, no commit) |
| Final `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` update | Done | this commit |
| Session final report | This file + the status doc + the final chat summary | this commit |
| Push to `origin/main`, verify sync | Done after this commit | this commit |
| Godot/Unreal CI jobs | Not added — same reasoning as the prior session (feasible for Godot, not attempted; infeasible for Unreal) | n/a |

## What's genuinely left for a future session

1. **Install Godot** → re-run `OMNIFORGE_RUN_GODOT_E2E=1 cargo test -p
   omni-godot-adapter` → real Android export/install/launch/
   performance evidence, zero code changes needed.
2. **License Unity + install its Android module** (user-only action)
   → real Unity build verification becomes possible.
3. Bevy Android export (`cargo-apk`/`cargo-ndk` + the NDK).
4. Audio and animation systems (currently silent/non-animated
   everywhere) — the single highest-value next content gap.
5. A real Unreal build/export path, once licensed.
6. Multiplayer — the least-built-out area in the whole ecosystem.

## Resumption instructions

1. Read `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`'s final feature matrix
   first, then this file's phase tables.
2. Re-run `cargo test --workspace --no-fail-fast` before assuming
   anything.
3. Ask the user again whether Godot/the Android NDK/a licensed Unity
   are now available before re-doing any environment check yourself.
