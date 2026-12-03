# ADR 0020: Godot is the selected engine for OmniForge's first game-development vertical slice; Unreal gets a design-only adapter

## Status
Accepted.

## Context

OmniForge is being extended from a web/backend/android-app/windows-desktop
build orchestrator into a genuine multi-engine *game* development
orchestrator (see `OMNIFORGE_GAME_DEVELOPMENT_PLAN.md`). The immediate
target is a real, playable, original GTA-inspired 3D open-world Android
vertical slice. OmniForge does not and will not implement its own
rendering/physics/animation engine — it orchestrates a real engine the
same way `android-gradle` orchestrates Gradle and `windows-desktop`
orchestrates `rustc`: real toolchain discovery, real subprocess
invocation through the existing `process`/`run_tool` machinery, real
artifact verification, honest `E-*` diagnostics when something is
missing.

Two engines were evaluated. This is a from-evidence decision, not a
preference: this project's own development machine (Windows 11) was
inspected directly, and current public documentation was checked for
version-specific requirements (see Sources). The decision was **not**
"which engine looks more impressive" — it was "which engine can this
project's own machine actually build and verify an Android output with,
today."

## Evidence gathered

### This machine, as found
- Godot: **not installed anywhere** on `C:\` or `D:\` (checked common
  install roots and a filename search).
- Unreal Engine: **not installed** — no Epic Games Launcher directory
  either. Installing Unreal requires an Epic Games account, the Epic
  Games Launcher, and a 30–100GB engine download; none of that can be
  done headlessly from this environment, and the user declined to
  install either engine during this session (asked explicitly — see
  below).
- Android toolchain: Android Studio 2025.3 is installed. The Android SDK
  at `%LOCALAPPDATA%\Android\Sdk` already has `platform-tools` (real
  `adb.exe`), `emulator` (real `emulator.exe`), `build-tools` 34.0.0
  through 37.0.0, `platforms\android-36` and `android-36.1`, an accepted
  SDK license, and existing AVDs under `~/.android/avd`. The Android NDK
  and a standalone `sdkmanager`/`cmdline-tools` are **not** present.
- Java: Microsoft OpenJDK **21** (`JAVA_HOME` already set to it). No
  Gradle on `PATH` (the existing `android-gradle` adapter instead
  discovers Gradle from its own wrapper cache, per ADR 0011 — not
  relevant to Godot, which does not use Gradle for a default export).
- This is the same machine ADR 0011 (`android-gradle`) and ADR 0016
  (`windows-desktop`) were verified against, so the Android SDK/JDK
  findings above are consistent with, not a new discovery contradicting,
  those ADRs.

### Godot (current stable: 4.7.2, released 2026-08-18)
- **Android export, real requirements** (per the official Godot docs for
  the current stable branch): OpenJDK 17, Android SDK Build-Tools
  35.0.1, Android SDK Platform 35, and — **only for a custom/Gradle
  build** (native plugins, custom permissions) — Android NDK r28b
  (28.1.13356709) and CMake 3.10.2.4988404. A **default** (non-custom)
  Android export does not invoke Gradle or require the NDK at all; it
  packages Godot's own prebuilt export template APK, signed with a
  debug keystore Godot can generate itself. This matters directly for
  this machine: the default export path is reachable with the Android
  SDK already installed here, plus Godot itself and its matching export
  templates (not yet installed — see below); a *custom*-build export
  would additionally need the NDK, which is not installed here yet
  either.
- 3D rendering: Forward+/Mobile/Compatibility renderers, GLES3-class
  mobile rendering path designed for this exact use case (mobile 3D).
  CSG/GridMap/MeshLibrary primitives and a real glTF import pipeline for
  external 3D assets.
- Open-world/streaming: no built-in "World Partition"-equivalent
  automatic large-world streaming system exists in Godot core. Chunked
  loading is a pattern developers implement themselves (`Node` add/
  remove by distance, `VisibleOnScreenNotifier3D`, custom sector
  loading) — real, buildable, but not a one-checkbox engine feature.
  Honest consequence: OmniForge's open-world architecture doc
  (`docs/game-development/open-world-architecture.md`) documents a
  sector-based pattern built on Godot's real primitives, not a
  turn-key engine subsystem.
- Vehicle/character physics: Godot Physics (and Jolt, bundled as of
  4.3+) provide real `CharacterBody3D`/`VehicleBody3D` nodes — a genuine,
  documented vehicle physics node exists, not something that must be
  hand-rolled from a generic rigid body.
- CLI/headless: `godot --headless --export-release/--export-debug
  <preset> <path>`, `--headless --check-only`, `--import` are real,
  documented, scriptable CLI operations — exactly what an adapter needs
  to drive non-interactively. This is the single biggest practical
  advantage for OmniForge's orchestration model.
- License: MIT. No seat/revenue licensing, no account required to
  download or run.
- Footprint: the editor binary is tens of megabytes; export templates
  for one platform are on the order of a few hundred megabytes — both
  small enough to fetch in a normal CI job or developer machine, unlike
  Unreal's engine download.

Sources: [Exporting for Android — Godot Engine (stable)](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html), [Godot (game engine) — Wikipedia](https://en.wikipedia.org/wiki/Godot_(game_engine)).

### Unreal Engine (current: 5.7–5.8 line)
- Android packaging: current requirements are NDK r27c
  (27.2.12479018), target SDK 34 minimum (35 recommended; Google Play
  has required API 35 for new apps/updates since 2025-08-31, meaning
  only UE 5.7+ is viable for Play Store publishing going forward),
  minimum install SDK 26. Unreal's **Turnkey** tool automates installing
  the exact SDK/NDK/JDK combination a given engine release needs —
  genuinely better *version-matching automation* than Godot's "match it
  yourself" approach, but it still needs the multi-gigabyte Unreal
  Engine installation present first.
- 3D rendering and open-world: Lumen, Nanite, and **World Partition**
  are real, purpose-built large-open-world systems — this is Unreal's
  single strongest, most relevant advantage for a GTA-scale open world
  specifically. Vehicle physics (Chaos Vehicles) and full C++/Blueprint
  dual-mode scripting are mature and production-proven (used by actual
  shipped open-world titles).
- Build automation: the Unreal Automation Tool (UAT,
  `RunUAT.bat`/`.sh`) and Unreal Build Tool (UBT) are real, scriptable,
  documented CLI entry points (`BuildCookRun`) — a genuine equivalent to
  Godot's `--headless --export-*`.
- Installation reality: requires an Epic Games account and the Epic
  Games Launcher (or a source build from GitHub, which itself requires
  linking an Epic/GitHub account), a 30–100GB install depending on
  selected feature/platform support, and mobile packaging specifically
  needs the engine's Android platform support component installed on
  top of that. None of this is available on this machine, and
  installing it was explicitly **declined** for this session (see
  "Decision inputs" below) — not a capability gap in Unreal itself, but
  a real, current constraint on what can be verified here.
- Hardware/build-time requirements: Epic's own documentation recommends
  a multi-core CPU, 32GB+ RAM, and an SSD for comfortable iteration;
  cook/package times for even a small project are materially longer
  than Godot's export step.

Sources: [Android Development Requirements for Unreal Engine](https://dev.epicgames.com/documentation/en-us/unreal-engine/android-development-requirements-for-unreal-engine), [Packaging Android Projects in Unreal Engine](https://dev.epicgames.com/documentation/unreal-engine/packaging-android-projects-in-unreal-engine), [UE5.7.4 Android SDK/NDK/JDK setup thread](https://forums.unrealengine.com/t/community-tutorial-ue5-7-4-android-sdk-ndk-jdk-setup-2026-full-working-guide-with-proof-unreal-engine-mobile-build/2705877).

### Decision inputs specific to this session
Before any download or install, the user was asked explicitly:
1. Whether to proceed with Godot given Unreal's infeasibility here →
   confirmed **Godot only**.
2. Whether OmniForge's own automation should download and run the
   Godot editor + export templates (new executable content on this
   machine) → the user chose to **install Godot themselves** instead.
   This ADR's recommendation and the adapter built against it therefore
   assume Godot is made available later (via `PATH`, a documented env
   var, or a configured path in `game.yaml`), and every operation that
   needs a real Godot binary is explicitly marked **BLOCKED** (not
   faked, not skipped silently) until that happens — see
   `OMNIFORGE_GAME_DEVELOPMENT_REPORT.md` for the exact current state.

## Decision

**Godot is selected for the first verified Android vertical slice.**
Reasons, in order of weight:

1. **Actually installable in this environment without a multi-day,
   multi-account, 30–100GB commitment.** This is not a minor
   convenience — it is the difference between "an adapter that can be
   verified end-to-end on real hardware this project already has" and
   "an adapter whose build/export path is permanently theoretical."
2. **CLI/headless automation is a first-class, native feature**
   (`--headless --export-*`/`--check-only`/`--import`), matching
   exactly how every other OmniForge adapter is built (`android-gradle`
   shells out to Gradle; `windows-desktop` shells out to `rustc`).
   Unreal's UAT/UBT are comparably real, but require the engine
   installation this environment does not have.
3. **Default Android export needs no NDK**, which matters directly
   here: this machine's Android SDK is otherwise ready (SDK
   platforms/build-tools/platform-tools/emulator all present), but has
   no NDK installed yet. Godot's non-custom export path avoids that gap
   entirely for the vertical slice; a custom/Gradle build (needed later
   for native plugins) would need the NDK, tracked as a real
   prerequisite, not silently assumed.
4. **License and distribution simplicity.** MIT, no account, no
   per-seat terms to track in a build-orchestration tool that might
   run unattended in CI.
5. **Maintainability for a one-person-adapter effort.** A Godot
   adapter's surface (one editor binary, documented CLI flags, a
   `project.godot` text format) is dramatically smaller than wrapping
   UBT/UAT's C++ build graph.

**Unreal's genuine advantages are not dismissed**: World Partition and
Nanite/Lumen are real, meaningful advantages for a *GTA-scale* open
world specifically, and Chaos Vehicles/UAT are production-grade. This
ADR does not claim Godot is "better" in general — it claims Godot is
the right choice **for this environment, for this vertical slice,
right now**. The adapter interface (`GameEngineAdapter`, see
`crates/omni-game-api`) is deliberately engine-agnostic so a second,
real Unreal adapter can be completed later without redesigning the
contract, once an actual Unreal installation is available to verify
against.

## Consequences

- A real `omni-godot-adapter` crate is implemented against the
  `GameEngineAdapter` contract: detection, version probing, project
  validation, headless import, Android export invocation, and artifact
  inspection are all real code calling a real (eventually
  user-installed) `godot` executable through the existing
  `process::run_tool` discipline (no shell, controlled env, enforced
  timeout) — see `crates/omni-godot-adapter`.
- Because Godot is not installed on this machine during this session,
  every operation requiring the real binary reports
  `E-GODOT-TOOLCHAIN-MISSING` (naming exactly what's missing and how to
  fix it) rather than a fabricated success. Code paths not requiring the
  binary (schema validation, project-file structure checks, manifest
  conformance) are implemented and verified now.
- A real `omni-unreal-adapter` crate exists with genuine installation/
  `.uproject` detection logic, but every build/export/test operation
  explicitly returns a `BLOCKED` capability result — documented, not
  hidden — until a real Unreal installation exists to verify against.
- This decision is revisitable: if Unreal becomes available in a future
  session (the engine installed, Epic account linked), the same
  `GameEngineAdapter` contract is the integration point, and this ADR
  should be updated (not silently superseded) with the new evidence.
