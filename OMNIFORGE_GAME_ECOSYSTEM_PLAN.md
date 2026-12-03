# OmniForge Game Ecosystem — Implementation Plan & Progress Tracker

See `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` for the full audit this plan
is based on. This file is updated after every phase — check it first
when resuming.

Priority order (as given): 1 audit+Godot Android, 2 vertical-slice
real-build, 3 reusable systems, 4 genre docs, 5 system docs, 6 starter
projects, 7 additional engines, 8 testing/CI/release readiness.
**Priorities 1 and 2 are environment-blocked this session** (Godot
install declined, twice, across two sessions) — see the status doc.
Everything below reflects that: effort is redirected to every phase
that doesn't require the missing binary, per this task's own
instruction to "complete all independent work that can be done."

## Status legend

Implemented / Unit tested / Integration tested / Verified with real
engine / Built successfully / Installed and launched / Tested on
physical device / Planned / Blocked — same vocabulary as the status
doc, used consistently.

## Phase A — Audit (Priority 1, the part that's actually completable)

| Task | Status | Commit |
|---|---|---|
| Re-verify prior session's claims | Complete | n/a (no code change) |
| Discover and document the Unity install | Complete | `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` |
| Re-ask Godot/NDK install permission | Complete (both declined) | n/a |
| Godot real Android integration finished | **Blocked** — environment | n/a |

## Phase B — Vertical slice real build (Priority 2)

| Task | Status | Commit |
|---|---|---|
| Real import/validate/export/install/launch/performance on Android | **Blocked** — needs the Godot install declined above | n/a |
| Everything not requiring the binary (schema, structural validation, CLI) | Already Complete from last session, re-verified | n/a |

## Phase C — Reusable game systems (Priority 3)

| Task | Status | Commit |
|---|---|---|
| Factor `examples/open-world-android`'s scripts into documented, reusable modules | Pending | |
| A genuinely new, verified engine integration (Bevy) as the session's real "systems" win | Pending | |

## Phase D — Additional engine integrations (Priority 7, pulled forward where zero-install-cost)

| Task | Status | Commit |
|---|---|---|
| `crates/omni-bevy-adapter` + a real, buildable Bevy starter | Pending | |
| `crates/omni-unity-adapter` (detection/module/license-aware; build Blocked) | Pending | |

## Phase E — CLI additions (Priority 9 in the mission's own numbering, pulled forward alongside the adapters that justify them)

| Task | Status | Commit |
|---|---|---|
| `rai game info` | Pending | |
| `rai game assets` | Pending | |
| `rai game templates` | Pending | |

## Phase F — Genre documentation library (Priority 4)

| Task | Status | Commit |
|---|---|---|
| `docs/game-types/gta-style-open-world.md` (deepest priority) | Pending | |
| Remaining 19 `docs/game-types/*.md` guides | Pending | |

## Phase G — System documentation library (Priority 5)

| Task | Status | Commit |
|---|---|---|
| 20 `docs/game-systems/*.md` guides | Pending | |

## Phase H — Starter projects for other genres (Priority 6)

| Task | Status | Commit |
|---|---|---|
| Bevy 2D starter (real, buildable) | Pending | |
| Additional Godot-authored starters, time permitting (unverified by execution, same honesty bar as `open-world-android`) | Pending | |

## Phase I — Master documentation (Priority 10's specific file list)

| Task | Status | Commit |
|---|---|---|
| `docs/game-development/README.md` (landing page) | Pending | |
| `ENGINE-COMPARISON.md`, `TOOLCHAIN-SETUP.md`, `ANDROID-SETUP.md`, `GAME-ARCHITECTURE.md`, `ASSET-PIPELINE.md`, `FAQ.md`, `TROUBLESHOOTING.md`, `ROADMAP.md` | Pending | |
| Root README game-development section + doc index | Pending | |

## Phase J — Testing, CI, final verification, commit/push (Priority 8)

| Task | Status | Commit |
|---|---|---|
| Tests for every new piece of real code | Pending | |
| `cargo fmt`/`clippy -D warnings`/full workspace test suite | Pending | |
| Final `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` update | Pending | |
| Session final report | Pending | |
| Push to `origin/main`, verify sync | Pending | |

## Resumption instructions if this session ends mid-plan

1. Read this file's table statuses first, then `git log` for the
   matching commit hashes.
2. Re-run `cargo test --workspace` before assuming anything — do not
   trust a "Pending" or "Complete" label here over the actual test
   suite.
3. Ask the user again whether Godot/the Android NDK are now installed
   before re-doing any environment check yourself — if either has
   changed, Phases A/B's "Blocked" rows need re-evaluation first,
   since that unlocks real verification work this plan currently can't
   do.
4. Do not re-ask about Unity module/license — that blocker needs the
   user's own Unity ID login, not a yes/no permission this session can
   act on.
