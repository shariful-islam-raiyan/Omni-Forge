# 28. Understanding the Android development workflow

## Purpose and expected outcome

Understand what the `android-gradle` adapter actually does, how it fits
into OmniForge's architecture, and exactly how narrow its current scope
is, before you try to build anything with it. By the end you'll know
what `rai build android` really produces and what it deliberately does
not.

## Prerequisites

- [01. Introduction to OmniForge and RAI](01-introduction.md)
- [12. Language and platform adapters](12-language-and-platform-adapters.md)
- A real local Android SDK, JDK, and a discoverable Gradle distribution
  for the *next* tutorial ([29](29-building-and-validating-android-projects.md))
  — this tutorial itself needs no toolchain, it's conceptual.

## What `android-gradle` is

`android-gradle` is the adapter behind the `android` target. It is
registered as an **in-process** adapter (its decision-making — what
project to generate, how to invoke Gradle, how to interpret the result
— is Rust code compiled into `rai`), but it genuinely shells out to a
real, locally-discovered Gradle to do the actual Android build. This is
a third adapter style, distinct from `web-static` (pure in-process, no
subprocess at all) and `python-backend` (out-of-process, speaking
OmniForge's own JSON wire protocol): in-process Rust that safely invokes
a real external build tool which does *not* speak OmniForge's protocol.
See [ADR 0011](../decisions/0011-android-gradle-adapter.md) for the full
design rationale.

## Toolchain discovery

Unlike a single interpreter such as `python3`, Android's toolchain is
normally installed by Android Studio into locations that are real and
usable but not automatically on `PATH`:

| Piece | How it's found |
|---|---|
| **SDK** | `ANDROID_HOME`/`ANDROID_SDK_ROOT` if set and valid (contains `platforms/` and `build-tools/`); else the per-OS default Android Studio install location (`%LOCALAPPDATA%\Android\Sdk` on Windows, `~/Library/Android/sdk` on macOS, `~/Android/Sdk` on Linux). |
| **JDK** | `JAVA_HOME` if valid; else a `java` found on `PATH`; else (Windows only) Android Studio's bundled JBR at its documented default install path. |
| **Gradle** | `GRADLE_HOME`/a plain `gradle` on `PATH`; else the newest-looking distribution already extracted into Gradle's own wrapper cache (`~/.gradle/wrapper/dists/*/*/gradle-*/bin/gradle`). The adapter never downloads Gradle itself — it reuses one that running any Gradle wrapper (Android Studio does this automatically) has already cached. |

Run `rai doctor` at any time to see exactly what this adapter found on
your machine, or `E-ANDROID-TOOLCHAIN-MISSING` naming exactly what's
missing.

## `validate()` is fast and offline; `compile()` does the real build

`rai check` for an `android` target parses and schema-validates the
entry file, resolves the root component, checks declared inputs, and
renders the Kotlin template — entirely in-process, no toolchain
required. Only `rai build android` detects the toolchain and invokes
Gradle for real. This means `rai check` works even on a machine with no
Android SDK installed; a missing toolchain only surfaces at `rai doctor`
or an actual build.

## What a component looks like for Android

A component's `implementations.android.source` is a tiny template file
(e.g. `message.kt.tmpl`), the Android equivalent of `web-static`'s
`.html.tmpl` template (see
[18. HTML, CSS, and JavaScript components](18-html-css-js-components.md)
and [ADR 0003](../decisions/0003-template-only-rendering.md) for the
same discipline applied to HTML): only `{{field}}` placeholders, every
placeholder must be a declared input, and every substituted value is
escaped for safe inclusion in a Kotlin string literal (including
escaping `$`, which would otherwise trigger Kotlin's own string-template
interpolation). No logic, no loops, no conditionals.

## The verified build recipe (pinned, not user-configurable)

Gradle 8.14.3 (and, separately, 9.3.1), Android Gradle Plugin 8.7.3,
Kotlin Gradle Plugin 2.0.21, `compileSdk`/`targetSdk` 36, `minSdk` 24,
JVM target 17. These plugin/SDK versions are pinned literals in the
adapter's own source, not configurable per-project — a deliberate,
honest scope limit so there is exactly one verified combination, not a
version-negotiation matrix. (`min_sdk`/`target_sdk`/`compile_sdk` *are*
configurable in the `android-app` entry schema; the Gradle/AGP/Kotlin
plugin versions used to build them are not.)

## What's real here, and what isn't

**Implemented and Verified (Windows)**:

- A complete, minimal Gradle project (one `Activity`, one `TextView`) is
  generated into `.omniforge/android-build/android/`.
- A real, locally-discovered Gradle is genuinely invoked.
- The resulting `app-debug.apk` is opened as a real zip archive and
  confirmed to contain a nonempty `AndroidManifest.xml` before being
  copied into `dist/android/` and reported as a success — never trusted
  on Gradle's exit code alone.

**Implemented but not independently verified**: the same toolchain
discovery logic for macOS/Linux default install paths — implemented the
same way Android Studio documents its own locations, but not exercised
on an actual macOS/Linux machine.

**Not implemented, and not claimed anywhere in this project**:

- Emulator or device install/launch (no device lifecycle management
  exists).
- Release signing or `.aab` output (debug-signed APK only).
- Any UI beyond one `Activity` with one `TextView` — this is not a
  general Android UI framework.
- A second candidate AGP/Gradle/Kotlin version — only the one verified
  combination above is ever used.

## Common errors

- **`E-ANDROID-TOOLCHAIN-MISSING`** — one of SDK/JDK/Gradle wasn't found.
  Run `rai doctor` to see exactly which, then set `ANDROID_HOME`,
  `JAVA_HOME`, or `GRADLE_HOME` as needed.
- **A Gradle version-compatibility error on first build** — the first
  build on a machine that has never resolved AGP/Kotlin before is slower
  because Gradle downloads them; an unexpected incompatibility is a real
  environment finding to investigate, not something this tutorial can
  predict for your machine.

## Related tutorials

- [29. Building and validating Android projects](29-building-and-validating-android-projects.md) — the hands-on walkthrough.
- [12. Language and platform adapters](12-language-and-platform-adapters.md)
- [37. Creating a custom adapter](37-creating-a-custom-adapter.md) — `android-gradle` is a worked example of the "in-process, shells out to a real tool" adapter style.
- [docs/EXAMPLES.md](../EXAMPLES.md) — catalog entry for `examples/hello-android`.
