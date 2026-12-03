# Android export

## Via the Godot adapter (real, verification pending install)

`rai game build android [--release]` / `rai game export android
[--release]` run:

1. `validate_project` (structural, no engine needed).
2. `detect` — if no real `godot` executable is found, this stops here
   with `E-GODOT-TOOLCHAIN-MISSING` naming exactly what was checked.
3. `import_assets` — `godot --headless --path <dir> --import`.
4. `headless_validate` — `godot --headless --path <dir> --quit`.
5. `export_android` — `godot --headless --path <dir>
   --export-debug|--export-release "Android" <output.apk>`.
6. Artifact verification — the produced file is opened as a real zip
   archive and checked for a nonempty `AndroidManifest.xml` entry
   before being reported as a success.

A small `dist/game/android/build-report.json` is written regardless of
outcome (engine, platform, release flag, success, artifact path).

### Real prerequisites (per Godot's own current documentation)

- OpenJDK 17.
- Android SDK Build-Tools 35.0.1, Android SDK Platform 35.
- A **default** (non-custom) export needs neither Gradle nor the
  Android NDK — it packages Godot's own prebuilt export template APK,
  signed with an auto-generated debug keystore for debug builds. A
  **custom**/Gradle build (needed for native plugins or custom
  permissions) additionally needs Android NDK r28b (28.1.13356709) and
  CMake 3.10.2.4988404.
- The Godot editor version, its matching export templates, and the JDK
  version must all line up — mismatches are a documented, common
  failure mode.
- An `export_presets.cfg` in the project with a preset literally named
  `"Android"` (this adapter's pinned convention — see
  [engine-adapters.md](engine-adapters.md)).

Source: [Exporting for Android — Godot Engine (stable)](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html).

### This machine's actual Android toolchain state (checked, not assumed)

Android Studio 2025.3 is installed; the SDK at
`%LOCALAPPDATA%\Android\Sdk` has `build-tools` 34–37, `platforms`
android-36/36.1, `platform-tools`/`adb`, the `emulator` binary, an
accepted SDK license, and existing AVDs. **No NDK, no standalone
`sdkmanager`.** Java is Microsoft OpenJDK 21 (not the 17 Godot's docs
name — untested whether this matters for a *default*, non-Gradle
export, which per the above shouldn't invoke Gradle/the JDK directly at
all; flagged as a real open question for the first actual export
attempt, not resolved here).

## Via the Unreal adapter (BLOCKED — no installation)

Real prerequisites, documented for when an installation becomes
available:

- A real Unreal Engine installation (5.7+ recommended — Google Play
  has required API 35 for new apps/updates since 2025-08-31, and only
  UE 5.7+ targets that by default) via the Epic Games Launcher (free
  Epic account required) or a source build.
- The engine's Android platform support component.
- Android NDK r27c (27.2.12479018), target SDK 34 minimum (35
  recommended), minimum install SDK 26 — all installable through
  Unreal's own Turnkey tool (Platforms > SDK Management > Android >
  Install SDK in the editor) once the engine itself is installed.

Sources: [Android Development Requirements for Unreal Engine](https://dev.epicgames.com/documentation/en-us/unreal-engine/android-development-requirements-for-unreal-engine),
[Packaging Android Projects in Unreal Engine](https://dev.epicgames.com/documentation/unreal-engine/packaging-android-projects-in-unreal-engine).

## CI feasibility (investigated, not enabled by default)

GitHub-hosted runners do not ship Godot or Unreal. A Godot CI job is
genuinely feasible without a huge blind download — the Godot editor
binary and matching export templates for one platform are each on the
order of tens to a few hundred megabytes, small enough for a normal
Actions job, and several real open-source Godot projects already do
exactly this (download the official release zip from
`github.com/godotengine/godot/releases`, verify it extracts, run
`--headless --export-debug`). An Unreal CI job is not feasible the same
way — the engine itself is tens of gigabytes and requires an
authenticated Epic account, which cannot be provisioned as a shared,
secret-free CI credential without real licensing/security
implications.

**Decision for this milestone**: no Godot CI job was added yet. This is
a real "add it, carefully, as a separate optional/self-hosted workflow"
task for a future session, not implemented here — see
`OMNIFORGE_GAME_DEVELOPMENT_PLAN.md`'s CI phase for the exact reasoning
and what would need to change before enabling it (checksum verification
of the downloaded release, a job timeout generous enough for a cold
import, and explicit isolation from the existing core Rust gate — the
same `fail-fast`/job-isolation principle the existing `android` CI job
already follows).
