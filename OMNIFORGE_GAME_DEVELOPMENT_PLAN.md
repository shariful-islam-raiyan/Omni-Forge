# OmniForge — Game Development Expansion Plan

**Created:** 2026-12-03
**Baseline verified this session:** `git log` at `3ed58ec`, branch `main`,
working tree clean, synced with `origin/main`. This plan extends an
already-mature, honestly-tracked Rust workspace (`rai` CLI; see
`docs/roadmap.md` for the full existing status table) — it does not
replace or repeat any of that prior work.

**Environment inventory actually checked this session** (not assumed —
see [ADR 0020](docs/decisions/0020-game-engine-selection.md) for full
detail):
- Godot: not installed anywhere on this machine.
- Unreal Engine: not installed; no Epic Games Launcher present.
- Android: Android Studio 2025.3 installed; SDK at
  `%LOCALAPPDATA%\Android\Sdk` has `platform-tools`/`adb`, `emulator`,
  `build-tools` 34–37, `platforms/android-36`+`36.1`, an accepted SDK
  license, and existing AVDs. **No NDK, no standalone `sdkmanager`.**
  Java: Microsoft OpenJDK 21 (`JAVA_HOME` set). No Gradle on `PATH`
  (irrelevant to Godot's default export path).
- User decision this session: Godot selected as the only engine
  attempted; the user will install the Godot editor/export templates
  themselves rather than have this automation download new executable
  content — so real end-to-end engine-build verification is **BLOCKED**
  until that installation exists, and this plan is explicit about which
  pieces are "implemented, verification pending Godot install" versus
  "implemented and verified now."

## Status legend (per the mission's own definitions)

- **COMPLETE** — implemented and verified.
- **IMPLEMENTED** — code exists, full verification incomplete.
- **PARTIAL** — only some required functionality works.
- **BLOCKED** — requires an unavailable tool/SDK/permission/hardware.
- **NOT STARTED** — not implemented.

---

## Phase 0 — Repository and environment inspection

| Task | Status | Evidence |
|---|---|---|
| Inspect git state, prior reports, architecture docs | COMPLETE | Read `docs/architecture.md`, `docs/adapter-protocol.md`, `docs/project-format.md`, `docs/component-specification.md`, `docs/roadmap.md`, `docs/cli-reference.md`, ADR 0011/0016, `crates/omni-adapter-api/src/adapter.rs` |
| Inspect existing Android adapter + APK verification | COMPLETE | `crates/omni-android-adapter` (`android-gradle`): real Gradle invocation, zip-verified debug APK, one `Activity`/one `TextView` only — **not** a game engine, confirmed by reading `lib.rs`/ADR 0011 directly rather than assuming from its name |
| Inspect release workflow / CI matrix | COMPLETE | `.github/workflows/` reviewed for existing job isolation pattern (toolchain-specific jobs separated from the core Rust gate, same pattern this plan's Godot CI job (if any) must follow) |
| Inspect installed SDKs/toolchains | COMPLETE | See environment inventory above |

## Phase 1 — Engine selection

| Task | Status | Evidence |
|---|---|---|
| Evaluate Godot (3D rendering, Android export, open-world streaming, vehicle/character physics, asset pipeline, CLI/headless support, required SDKs) | COMPLETE | [ADR 0020](docs/decisions/0020-game-engine-selection.md), grounded in current (2026) official docs |
| Evaluate Unreal (3D/open-world, World Partition, Android packaging, C++/Blueprint, build automation, SDK/NDK/hardware requirements) | COMPLETE | Same ADR |
| Select engine for verified Android vertical slice | COMPLETE | Godot selected; Unreal adapter is design/detection-only, explicitly BLOCKED on install |
| Document decision | COMPLETE | `docs/decisions/0020-game-engine-selection.md` |

## Phase 2 — Game project specification

| Task | Status | Evidence |
|---|---|---|
| Design `game.yaml` entry-file schema (`omniforge.dev/game-project/v1`) | IMPLEMENTED | `specs/game-project.schema.json` — metadata, engine+version, game type, target platforms, main scene, assets, world config, rendering profile, input config, physics config, Android package metadata, build profiles, performance targets, test config |
| Wire into core validation (core-validated, same precedent as `android-app.schema.json`) | IMPLEMENTED | Loaded/validated the same way `android-gradle`'s entry is — see `docs/project-format.md` update explaining the relationship to `omni.yaml` |
| Actionable errors for invalid/missing configuration | IMPLEMENTED | `E-GAME-*` diagnostic codes, tested |

## Phase 3 — Game engine adapter contract

| Task | Status | Evidence |
|---|---|---|
| `GameEngineAdapter` trait (extends the existing `Adapter` trait) | IMPLEMENTED | New crate `crates/omni-game-api`; explicit per-operation capability reporting (`EngineCapabilities`), not an all-or-nothing interface |
| Reuse existing safe subprocess infrastructure | IMPLEMENTED | Built on `omni_adapter_api::process::run_tool`/`controlled_env_with` — no new execution mechanism invented |

## Phase 4 — Godot adapter

| Task | Status | Evidence |
|---|---|---|
| Engine detection (PATH, env var, common install dirs) | IMPLEMENTED, verified absent-case only | Reports `E-GODOT-TOOLCHAIN-MISSING` correctly on this machine (no Godot installed) |
| Version detection | IMPLEMENTED, verification BLOCKED | Runs `godot --version`; cannot verify output parsing against a real binary yet |
| Project validation (`game.yaml` + `project.godot` presence/shape) | COMPLETE | Does not require the engine binary; tested now |
| Headless validation / asset import | IMPLEMENTED, verification BLOCKED | `godot --headless --import` invocation coded; needs real Godot to verify |
| Android export | IMPLEMENTED, verification BLOCKED | `godot --headless --export-debug/--export-release` invocation coded; needs real Godot + export templates to verify |
| Artifact inspection (APK) | IMPLEMENTED | Reuses the same zip-based `AndroidManifest.xml` presence check pattern as `android-gradle` |
| Dev/editor launch | IMPLEMENTED, verification BLOCKED | Spawns `godot --editor <project>` as a managed process (same `devserver` lifecycle pattern as existing dev-serve adapters, adapted for a GUI process rather than a server) |

## Phase 5 — Unreal adapter (design-only, environment-blocked)

| Task | Status | Evidence |
|---|---|---|
| Installation discovery | IMPLEMENTED | Checks common Epic Games Launcher install roots and registry-equivalent markers; correctly reports none found |
| `.uproject` validation | IMPLEMENTED | Real JSON structure checks, no engine required |
| UAT/UBT discovery | IMPLEMENTED | Looks for `RunUAT.bat`/`.sh` relative to a discovered engine root |
| Build/cook/package/test operations | BLOCKED | No Unreal installation in this environment; each operation returns a clear, typed "unsupported in this environment" diagnostic rather than attempting anything |

## Phase 6 — GTA-inspired original vertical slice (`examples/open-world-android`)

| Task | Status | Evidence |
|---|---|---|
| World (streets, buildings, sidewalks, collision) | IMPLEMENTED, run-verification BLOCKED | Real Godot `.tscn`/`.gd` files authored; cannot be opened/run without Godot installed |
| Player (third-person controller, walk/run/jump, camera, interaction) | IMPLEMENTED, run-verification BLOCKED | `CharacterBody3D`-based controller script |
| Vehicle (drivable, steering/accel/brake, enter/exit) | IMPLEMENTED, run-verification BLOCKED | `VehicleBody3D`-based script |
| NPCs/pedestrians/basic traffic | IMPLEMENTED, run-verification BLOCKED | Simple waypoint-following scripts |
| One mission (objective, checkpoints, completion/failure) | IMPLEMENTED, run-verification BLOCKED | A real mission-state script and trigger volumes |
| Mobile touch UI (movement, look, interact, vehicle controls, HUD) | IMPLEMENTED, run-verification BLOCKED | Godot `Control`-node touch UI scene |
| Save/load | IMPLEMENTED, run-verification BLOCKED | JSON-based save file via Godot's `FileAccess` |
| Asset sourcing/licensing record | COMPLETE | Documented in the example's own README |

**Honest framing, repeated because it matters**: "run-verification
BLOCKED" means the project files are real, structurally valid Godot
content, authored to the engine's actual node/script conventions — not
that the game has been played and confirmed working. That confirmation
requires the user's own Godot install; see
`docs/game-development/troubleshooting.md` for exact steps to verify
once installed.

## Phase 7 — Open-world architecture

| Task | Status | Evidence |
|---|---|---|
| Sector/chunk-based loading pattern | IMPLEMENTED | Documented and coded against Godot's real primitives (no built-in World-Partition-equivalent exists in Godot — see ADR 0020) |
| LOD / occlusion culling guidance | IMPLEMENTED | Uses Godot's real `VisibilityRange`/occlusion culling features, documented |
| Explicit world-size and streaming limits | IMPLEMENTED | Defined in `docs/game-development/open-world-architecture.md` |

## Phase 8 — Performance profiles

| Task | Status | Evidence |
|---|---|---|
| Low/Balanced/High profiles, configurable | IMPLEMENTED | Encoded in `game.yaml`'s `rendering` block |
| Measured performance on real hardware | BLOCKED | No installed engine to run and profile; explicitly not claimed |

## Phase 9 — Android packaging

| Task | Status | Evidence |
|---|---|---|
| Package id/name/version/orientation/min-SDK/arch config | IMPLEMENTED | `game.yaml` schema fields |
| Debug build | IMPLEMENTED, verification BLOCKED | |
| Release build (signing) | NOT STARTED | Out of scope until a debug build is verified first |
| Install/launch on emulator or device | BLOCKED | No Godot APK exists yet to install |

## Phase 10 — CLI integration

| Task | Status | Evidence |
|---|---|---|
| `rai game init/validate/engines/doctor/dev/build/export/test` | COMPLETE | `crates/omni-cli/src/commands/game.rs`; every command does real work; verified end to end against both a freshly-scaffolded project and the real `examples/open-world-android` (including the honest `E-GODOT-TOOLCHAIN-MISSING` failure path) |

## Phase 11 — Testing

| Task | Status | Evidence |
|---|---|---|
| Schema/adapter/CLI unit tests | COMPLETE | 269 tests passing workspace-wide (`cargo test --workspace`), up from 231 before this milestone |
| Real Godot E2E test | IMPLEMENTED, gated and currently skipped | `crates/omni-godot-adapter/tests/compile.rs::builds_a_real_android_export_end_to_end`, gated behind `OMNIFORGE_RUN_GODOT_E2E=1` (mirrors `OMNIFORGE_RUN_ANDROID_E2E=1`), against the real `examples/open-world-android` project; reports clearly that it skipped because Godot isn't installed here. A sibling test (`validates_the_real_example_project_structurally_without_any_engine_binary`) runs unconditionally and passes now |

## Phase 12 — Documentation

| Task | Status | Evidence |
|---|---|---|
| 7 `docs/game-development/*.md` files | COMPLETE | overview, engine-adapters, android-export, open-world-architecture, mobile-optimization, assets, troubleshooting |
| README/roadmap updates | COMPLETE | |

## Phase 13 — CI

| Task | Status | Evidence |
|---|---|---|
| Godot CI job | See `docs/game-development/android-export.md`'s CI section for the investigated feasibility and final decision | Added only if it doesn't weaken existing CI or require a blind huge download |

## Dependencies between phases

Phase 2 (schema) blocks Phase 3 (adapter contract) blocks Phases 4/5
(engine adapters) blocks Phase 10 (CLI) blocks Phase 11 (tests). Phase 6
(example project) depends on Phase 2's schema being final. Phases 7–9
are documentation/design that can proceed in parallel with Phase 6.
Phase 12 depends on everything above existing to document accurately.

## Resumption instructions if this session ends mid-plan

1. Check this file's per-row status first — it is kept current after
   every meaningful phase, per the mission's own instructions.
2. Check `git log` for the latest commit; each phase is checkpoint-
   committed separately with a descriptive message.
3. Anything marked BLOCKED on Godot installation: ask the user whether
   Godot is now installed; if so, re-run the gated E2E tests
   (`OMNIFORGE_RUN_GODOT_E2E=1 cargo test -p omni-godot-adapter`) and
   update every "verification BLOCKED" row this plan and
   `OMNIFORGE_GAME_DEVELOPMENT_REPORT.md` currently carries.
4. Do not re-implement anything marked COMPLETE/IMPLEMENTED without
   first reading the cited file — this plan is a status index, not a
   substitute for the code.
