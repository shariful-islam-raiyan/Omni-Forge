# OmniForge — Game Development Expansion Report

**Date**: 2026-12-03
**Final commit this session**: `d383fb9` (branch `main`)
**Session commits** (in order): `c0551d0`, `7359f30`, `eb891bb`, `d383fb9`

---

## 1. Starting repository state

Clean, on `main`, synced with `origin/main` at `3ed58ec` ("docs: final
completion report, confirming CI is green across all OSes"). A mature
Rust workspace (`rai` CLI) with real, honestly-tracked adapters:
`web-static`, `python-backend`/`node-backend`/`typescript-backend`/
`go-backend`/`rust-backend`/`java-backend` (all `backend` target),
`android-gradle` (real Gradle → verified debug APK, one `Activity`/one
`TextView` only), `windows-desktop`. Environment inventory checked
before any code change (not assumed): Godot — not installed anywhere
on this machine. Unreal Engine — not installed, no Epic Games Launcher
present. Android: Android Studio 2025.3 installed; SDK at
`%LOCALAPPDATA%\Android\Sdk` has `build-tools` 34–37, `platforms`
android-36/36.1, `platform-tools`/`adb`, the `emulator` binary, an
accepted license, and existing AVDs — but no NDK and no standalone
`sdkmanager`. Java: Microsoft OpenJDK 21. No Gradle on `PATH`
(irrelevant to Godot's default export path).

## 2. Selected engine and reasons

**Godot**, for the first verified Android vertical slice. Reasons, in
order of weight: (1) actually installable in this environment without
an Epic account and a 30–100GB download; (2) genuine CLI/headless
automation (`--headless --export-*`/`--check-only`/`--import`) matching
exactly how every other OmniForge adapter is built; (3) a default
Android export needs no NDK, which matters directly here since this
machine has no NDK installed; (4) MIT license, no account, no per-seat
terms; (5) a dramatically smaller adapter surface than wrapping UBT/UAT.
Full writeup: [`docs/decisions/0020-game-engine-selection.md`](docs/decisions/0020-game-engine-selection.md).

## 3. Alternative engine evaluation

Unreal Engine's genuine advantages were not dismissed: World Partition
and Nanite/Lumen are real, meaningful advantages for a GTA-scale open
world specifically, and Chaos Vehicles/UAT are production-grade. Real,
current (2026) requirements were researched and cited, not assumed:
Godot 4.7.2 stable needs OpenJDK 17, Android SDK Build-Tools 35.0.1,
Platform 35, and (only for a custom/Gradle build) NDK r28b. Unreal
5.7/5.8 needs NDK r27c, target SDK 34–35, and Turnkey-managed
SDK/NDK/JDK install — but needs the 30–100GB engine installation first,
which was explicitly declined for this session. See ADR 0020's Sources
section for the exact citations.

## 4. New architecture

- `specs/game-project.schema.json` (`omniforge.dev/game-project/v1`) —
  core-validated (same precedent as `android-app.schema.json`).
- `omni.yaml` gained one new, additive, optional top-level field:
  `game: { entry: <path> }` — not a second, disconnected manifest; see
  `docs/project-format.md`'s new "Game projects" section.
- `crates/omni-game-api` — a standalone `GameEngineAdapter` trait
  (deliberately *not* `omni_adapter_api::Adapter`, because a real
  engine project isn't decomposed into OmniForge components; see the
  crate's own module doc for the full reasoning).
- `rai game *` commands call `GameEngineAdapter` directly — not routed
  through `orchestrator::build_target`/the component resolver.

## 5. Adapter capabilities

| Operation | `godot` | `unreal` |
|---|---|---|
| Detect engine | ✅ Implemented, verified (absent case) | ✅ Implemented, verified (absent case) |
| Version probe | ✅ Implemented, verification Blocked | ❌ Not supported |
| Structural project validation | ✅ Implemented, verified | ✅ Implemented, verified (`.uproject`) |
| Asset import | ✅ Implemented, verification Blocked | ❌ Not supported |
| Headless validation | ✅ Implemented, verification Blocked | ❌ Blocked |
| Editor launch | ✅ Implemented, verification Blocked | ❌ Blocked |
| Android export | ✅ Implemented, verification Blocked | ❌ Blocked |
| Windows export | ✅ Implemented, verification Blocked | ❌ Blocked |
| Test execution | ✅ Implemented, verification Blocked | ❌ Not supported |
| Artifact inspection | ✅ Implemented, verified (APK zip + EXE header checks) | ⚠️ Implemented, no real verification logic yet |

"Verification Blocked" = real code exists and calls the real Godot CLI
via `run_tool`, but has never run against a real `godot` binary in this
session (none is installed). "Blocked" (Unreal) = the operation
returns `E-UNREAL-ENGINE-NOT-INSTALLED` and never attempts anything.

## 6. Implemented CLI commands

`rai game init`, `rai game validate [--json]`, `rai game engines
[--json]`, `rai game doctor`, `rai game dev`, `rai game build
<android|windows> [--release]`, `rai game export android|windows
[--release]`, `rai game test`. All verified end to end against both a
freshly `rai game init`-scaffolded project and the real
`examples/open-world-android` — including the honest
`E-GODOT-TOOLCHAIN-MISSING` failure path, since Godot isn't installed
here.

## 7. Prototype gameplay features (`examples/open-world-android`)

World (procedural 7×7 street/building/sidewalk grid with real
collision), third-person player (walk/run/jump/camera/interact), one
drivable `VehicleBody3D` (real wheel physics, enter/exit), six
waypoint-following NPCs, one "Package Run" mission (two checkpoints, a
3-minute timer, objective/completion/failure signals), a procedurally-
built mobile touch HUD (virtual joystick, drag-look, interact/jump/
vehicle buttons), and JSON save/load. Uses **zero external/downloaded
assets** by design — every shape is a Godot primitive mesh, documented
in `game/assets/LICENSES.md`.

## 8. Android build status

**Not attempted.** `rai game build android` was run against the real
example and failed cleanly at the engine-detection step
(`E-GODOT-TOOLCHAIN-MISSING`) because no Godot executable exists on
this machine. No export was attempted past that point.

## 9. APK/AAB artifact path and inspection evidence

None exists. `inspect_artifact`'s real zip/`AndroidManifest.xml`
verification logic is unit-tested against hand-crafted zip files
(`crates/omni-godot-adapter/src/artifact.rs`'s test suite), proving the
*verification logic* is real, but there is no real exported APK to run
it against yet.

## 10. Actual device/emulator testing

None performed. This machine has Android emulator AVDs available
(discovered during environment inspection), but with no APK produced,
there was nothing to install or launch.

## 11. Performance measurements and device information

None. No build exists to measure. `game.yaml` declares explicit
`low`/`balanced`/`high` rendering profiles and a `performance_targets`
block, but no FPS, draw-call, memory, or thermal number is claimed
anywhere in this project — see `docs/game-development/mobile-optimization.md`.

## 12. Test results

**269 tests passing, 0 failing**, workspace-wide (`cargo test
--workspace`), up from 231 before this session. Breakdown of what this
session added: 6 (`omni-game-api` manifest schema/loader) + 12
(`omni-godot-adapter` unit: toolchain detection, structural validation,
artifact inspection) + 6 (`omni-unreal-adapter`: installation/
`.uproject`/UAT discovery, BLOCKED-not-faked proof) + 2 (`omni-core`
schema: `GameProject` accept/reject, `omni.yaml`'s `game:` block) + 9
(`omni-cli` CLI integration, including one tying the real example to
the suite) + 2 (`omni-godot-adapter` real end-to-end test file —
structural validation runs and passes unconditionally; the real-export
half is gated behind `OMNIFORGE_RUN_GODOT_E2E=1` and currently skips,
reporting exactly why). `cargo fmt --check` and `cargo clippy
--workspace --all-targets -- -D warnings` are both clean.

## 13. CI status

No new CI job was added this session. Investigated and documented as
feasible (Godot's release zip is small enough for a normal Actions job,
several real open-source Godot projects already do this in CI) but
intentionally deferred — see `docs/game-development/android-export.md`'s
CI section for the exact reasoning and what a future job would need
(checksum verification, a generous cold-import timeout, isolation from
the core Rust gate). Existing CI is unmodified and unweakened by this
session's changes.

## 14. Documentation added

`OMNIFORGE_GAME_DEVELOPMENT_PLAN.md`,
`docs/decisions/0020-game-engine-selection.md`, seven
`docs/game-development/*.md` files (overview, engine-adapters,
android-export, open-world-architecture, mobile-optimization, assets,
troubleshooting), a new "Game projects" section in
`docs/project-format.md`, a new game-engine-adapter paragraph in
`docs/architecture.md`, a new "Game development" section in
`docs/roadmap.md`, README updates (status tables + a new walkthrough
section + TOC entries), and a CHANGELOG entry — this report itself.

## 15. Commit hashes and remote status

| Commit | Summary |
|---|---|
| `c0551d0` | Game-engine orchestration foundation: schema, `omni-game-api`, `omni-godot-adapter`, `omni-unreal-adapter`, `rai game` CLI |
| `7359f30` | `examples/open-world-android` |
| `eb891bb` | Documentation |
| `d383fb9` | Gated real Godot E2E test |

All four commits exist locally on `main`. **Not yet pushed to
`origin/main`** at the time this report was written — pushing is the
final step of this session, performed immediately after this report is
committed (see the session's final actions for confirmation that the
push happened and the remote is in sync).

## 16. Unsupported features and blockers

- Unreal Engine: entirely blocked on installation (Epic account,
  30–100GB) — by explicit user decision this session, not a technical
  dead end.
- Real Android export, APK verification, device/emulator install and
  launch, and any performance measurement: all blocked on a real local
  Godot installation, which the user will provide themselves (declined
  having this automation download and run new executable content).
- Traffic (AI-driven) vehicles, LOD, occlusion culling, true
  add/remove-from-tree world streaming (as opposed to the visibility-
  based culling implemented): designed and documented, not implemented
  — see `docs/game-development/open-world-architecture.md`.
- Release signing for the Android export: declared in `game.yaml`
  (`build_profiles.release`), no real keystore configured.
- A Godot CI job: investigated, deferred.

## 17. Next implementation phases

1. **Install Godot 4.7+ on this (or another) development machine**,
   then run `rai game doctor`/`rai game engines` to confirm detection,
   and `OMNIFORGE_RUN_GODOT_E2E=1 cargo test -p omni-godot-adapter` to
   get the first real, automated verification of the entire pipeline
   (import → headless validate → export → artifact verify) for free —
   the test is already written and waiting.
2. Once a real APK exists: install it on one of this machine's existing
   AVDs (or a physical device) and launch it — the first real
   install/launch evidence.
3. Measure real performance (FPS, draw calls, memory) on that
   device/emulator and update `docs/game-development/mobile-optimization.md`
   with named, dated numbers — never claim a frame rate without this.
4. Open the project in a real Godot editor at least once to confirm
   every hand-authored `.gd`/`.tscn` file actually parses and runs as
   intended; fix whatever a real editor flags.
5. Decide on and, if adopted, add the Godot CI job described in
   `docs/game-development/android-export.md`.
6. Consider a second real engine (Unreal) only once an actual licensed
   installation is available to verify against — the `GameEngineAdapter`
   contract does not need to change to add it.

---

## Status table (per the mission's own required separation)

| Area | Architecture designed | Code implemented | Engine build successful | Android export successful | APK verified | Installed and launched | Performance measured |
|---|---|---|---|---|---|---|---|
| Game project schema (`game.yaml`) | ✅ | ✅ | n/a | n/a | n/a | n/a | n/a |
| `GameEngineAdapter` contract | ✅ | ✅ | n/a | n/a | n/a | n/a | n/a |
| Godot adapter | ✅ | ✅ | ❌ | ❌ | ❌ | ❌ | ❌ |
| Unreal adapter | ✅ (detection/design only) | ✅ (detection/design only) | ❌ | ❌ | ❌ | ❌ | ❌ |
| `rai game` CLI | ✅ | ✅ | n/a | n/a | n/a | n/a | n/a |
| `examples/open-world-android` | ✅ | ✅ | ❌ | ❌ | ❌ | ❌ | ❌ |
