# Toolchain setup

What to install, per engine, to move a given `rai game *` capability
from Blocked to real. Checked against this project's own development
machine throughout — not generic internet advice.

## Bevy — nothing to install

If you can build `rai` itself, you can build a Bevy game: `cargo`/
`rustc` are already OmniForge's own hard dependency. Run `rai game
doctor` inside a Bevy `game.yaml` project to confirm.

## Godot

1. Download the editor from <https://godotengine.org/download> (no
   installer — a single portable executable).
2. Put it on `PATH`, or set the `GODOT_BIN` environment variable to its
   full path.
3. For Android export specifically: download the matching version's
   export templates from inside the editor (Editor > Manage Export
   Templates), or via Godot's own template-download CLI flag if your
   version supports it.
4. Run `rai game doctor` to confirm detection.

**Android SDK note for this project's own machine**: the Android SDK
is already mostly ready here (build-tools, platforms, platform-tools,
emulator) — see [`ANDROID-SETUP.md`](ANDROID-SETUP.md). A **default**
(non-custom) Godot Android export needs only OpenJDK 17 + Android SDK
Build-Tools/Platform beyond the engine itself — no NDK. A **custom**/
Gradle build (needed for native plugins) additionally needs Android
NDK r28b, not installed here (declined this session).

## Unreal Engine

1. Create a free Epic Games account.
2. Install the Epic Games Launcher.
3. Install Unreal Engine through it (30-100GB depending on selected
   components) — budget real time and disk space for this.
4. For Android: inside the editor, Platforms > SDK Management >
   Android > Install SDK — Unreal's own Turnkey tool installs the
   exact matching SDK/NDK/JDK for your engine version automatically.
5. Set `UNREAL_ENGINE_ROOT` to the installed engine's root directory
   (the one containing `Engine/`) if `rai game doctor` doesn't find it
   automatically.

None of this has been done on this project's own development machine
— the account/download requirement was explicitly declined this
session. The adapter's detection/`.uproject`-validation code is real
and will work the moment an installation exists.

## Unity

1. Create a free Unity ID account.
2. Install Unity Hub, then an editor version through it.
3. **Activate a license** — even the free Personal tier needs this
   one-time step; Unity Hub will prompt for it the first time you open
   the editor after installing. **This is the step this project's own
   machine is missing** (Unity 6000.5.7f1 is installed but unlicensed).
4. Install the Android Build Support module via Unity Hub's module
   manager for the installed editor version — **also missing here**.
5. Set `UNITY_EDITOR_PATH` to the real `Unity.exe`/`Unity` binary if
   `rai game doctor` doesn't find it via Unity Hub's default layout.

Neither the license activation nor the Android module install can be
done by an automated session on your behalf — they're real account/
interactive-UI actions.

## Verifying any of the above

```sh
rai game doctor     # inside a game.yaml project: checks the configured engine
rai game engines    # lists every compiled-in engine's detection status, project-independent
```
