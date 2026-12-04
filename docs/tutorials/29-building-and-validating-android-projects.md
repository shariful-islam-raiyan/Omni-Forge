# 29. Building and validating Android projects

## Purpose and expected outcome

Walk through the real, hands-on `rai doctor` → `rai check` → `rai build
android` flow against a real example, and inspect the real APK it
produces. This is the practical companion to
[28. Understanding the Android development workflow](28-the-android-development-workflow.md)
— read that first for the architecture.

## Prerequisites

- A real local Android SDK (at least one platform + build-tools
  installed), a JDK, and a Gradle distribution discoverable on your
  machine. If you have Android Studio installed, all three are usually
  already present.
- The `rai` CLI installed (see
  [03. Installing and verifying the RAI CLI](03-installing-and-verifying-the-cli.md)).

## Step 1: check what this machine offers

```sh
cd examples/hello-android
rai doctor
```

This genuinely probes for a usable Android SDK/JDK/Gradle combination
and reports exactly what it found (or exactly what's missing, as
`E-ANDROID-TOOLCHAIN-MISSING`, naming the specific piece). If anything
is missing, set `ANDROID_HOME`, `JAVA_HOME`, or `GRADLE_HOME` as `rai
doctor`'s output indicates, then re-run it.

## Step 2: fast, offline validation

```sh
rai check
```

This validates `omni.yaml`, the `android/app.yaml` entry file, and the
root component — entirely in-process. No Gradle is invoked here; this
step works even on a machine with no Android SDK installed at all.

## Step 3: the real build

```sh
rai build android
```

This genuinely invokes the real, locally-discovered Gradle: it
generates a complete, minimal Gradle project (one `Activity`, one
`TextView`) into `.omniforge/android-build/android/`, builds it, and
copies the resulting, verified `app-debug.apk` into
`dist/android/app-debug.apk`.

**Expected result**: a real `dist/android/app-debug.apk` file and a
`dist/android/build-manifest.json`. The first build on a machine that
has never resolved the Android Gradle Plugin or Kotlin Gradle Plugin
before will be noticeably slower (Gradle downloads them from Google's/
Maven Central's repositories); repeated builds reuse Gradle's own
incremental build state, since the scratch project directory is
deliberately not wiped between builds.

## Step 4: inspect the real artifact

```sh
unzip -l dist/android/app-debug.apk    # a real zip: AndroidManifest.xml, classes.dex, ...
cat dist/android/build-manifest.json
```

If you have the Android SDK build tools on `PATH`, `aapt2 dump badging
dist/android/app-debug.apk` reports the real declared package name, app
label, and SDK versions — this is how the claim "a real, valid APK" was
itself verified when this adapter was built, not just a file-exists
check.

OmniForge doesn't trust Gradle's exit code alone either: internally,
`rai build android` re-opens the produced APK as a real zip archive and
confirms a nonempty `AndroidManifest.xml` entry exists before reporting
success.

## What this does and doesn't prove

**Does**: a real `.kt` source file, generated from your component's
template, compiled by a real Gradle + Android Gradle Plugin + Kotlin
Gradle Plugin into a real, valid, debug-signed APK.

**Doesn't**: install or run the app on an emulator or device (no
device/emulator lifecycle management exists in this adapter), produce a
release-signed build or an `.aab`, or support a UI beyond one `Activity`
with one `TextView`.

## Common errors

| Symptom | Cause | Fix |
|---|---|---|
| `E-ANDROID-TOOLCHAIN-MISSING` | SDK, JDK, or Gradle not found | Run `rai doctor`, set the indicated environment variable |
| Gradle fails resolving AGP/Kotlin on first build | No internet access, or a corporate proxy blocking Maven Central/Google's Maven repo | Ensure network access for Gradle's dependency resolution; this is a Gradle-level requirement, not something OmniForge controls |
| Build succeeds but `aapt2 dump badging` isn't found | Android SDK build-tools aren't on `PATH` | `unzip -l` the APK instead, or add `build-tools/<version>` to `PATH` |

## Related tutorials

- [28. Understanding the Android development workflow](28-the-android-development-workflow.md)
- [16. Project validation and diagnostics](16-project-validation-and-diagnostics.md)
- [39. Debugging, troubleshooting, and CI workflows](39-debugging-troubleshooting-and-ci.md)
- [docs/EXAMPLES.md](../EXAMPLES.md) — `examples/hello-android`'s full catalog entry.
