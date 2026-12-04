# Android setup

This is the Android-specific complement to
[`TOOLCHAIN-SETUP.md`](TOOLCHAIN-SETUP.md). See
[`android-export.md`](android-export.md) for the full per-engine
export mechanics; this page is about getting the *SDK side* ready.

## This project's own machine, checked (not assumed)

| Component | Status here |
|---|---|
| Android Studio | Installed (2025.3) |
| Android SDK root | `%LOCALAPPDATA%\Android\Sdk`, present |
| `build-tools` | 34.0.0 through 37.0.0 present |
| `platforms` | android-36, android-36.1 present |
| `platform-tools` (`adb`) | Present |
| `emulator` | Present, with existing AVDs |
| SDK license | Already accepted |
| **Android NDK** | **Missing** |
| Standalone `cmdline-tools`/`sdkmanager` | **Missing** |

## What you actually need, per engine

- **Godot, default export**: the SDK/build-tools/platforms above are
  already sufficient on this machine. No NDK needed.
- **Godot, custom/Gradle build** (native plugins, custom permissions):
  additionally needs Android NDK r28b + CMake 3.10.2.4988404 — not
  present here.
- **Unreal**: needs Turnkey-managed NDK r27c + target SDK 34-35 —
  Unreal installs/manages this itself once the engine exists; don't
  install the NDK by hand for Unreal specifically.
- **Unity**: needs its own Android Build Support module (bundles or
  links its own Android SDK/NDK/JDK versions) — also not installed
  here.
- **Bevy**: needs `cargo-apk` or `cargo-ndk` (community crates, not
  evaluated here) plus the Android NDK — same NDK gap as Godot's
  custom-build path.

## Installing the missing NDK (if/when wanted)

Via Android Studio's own SDK Manager (Settings > Languages & Frameworks
> Android SDK > SDK Tools > NDK), or via a standalone `cmdline-tools`
download from Google and `sdkmanager --install "ndk;28.1.13356709"`.
**Not done on this machine** — declined this session (see
[`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/OMNIFORGE_GAME_ECOSYSTEM_STATUS.md)).

## Verifying

`rai doctor` reports the `android-gradle` adapter's own SDK/JDK/Gradle
discovery (used by the pre-existing, unrelated `android-gradle`
target adapter — not the game-engine path). For game projects
specifically, `rai game doctor`/`rai game build android` surface
exactly what a given engine adapter found or didn't.

## Device/emulator testing

This machine already has real AVDs configured (discovered during this
session's environment audit) — once a real APK exists from any engine
adapter, installing/launching on one of them is the next real step;
see [`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/OMNIFORGE_GAME_ECOSYSTEM_STATUS.md)
for why that hasn't happened yet (no APK exists yet — Godot isn't
installed).
