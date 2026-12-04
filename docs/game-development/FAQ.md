# FAQ

**Can OmniForge build my game for me?**
No. OmniForge orchestrates a real game engine (Godot/Unreal/Unity/
Bevy) — it validates your project, invokes the real engine's real
build/export commands, and verifies the result. It does not design,
script, or render any part of your game.

**Is `examples/open-world-android` a playable GTA clone?**
No, on two counts. First, it's an original vertical slice (no
copyrighted GTA content of any kind), not a clone. Second, it has
never actually been run in a real Godot editor on this project's
development machine — see
[`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/OMNIFORGE_GAME_ECOSYSTEM_STATUS.md)
for the exact, current verification status.

**Which engine should I actually use?**
If you want to start right now with zero installs: Bevy. Otherwise,
see [`ENGINE-COMPARISON.md`](ENGINE-COMPARISON.md) for the full
breakdown and [`docs/game-types/`](../game-types/README.md) for genre-specific
recommendations.

**Why isn't Unreal/Unity "really" supported?**
Unreal needs an Epic account and a 30-100GB install; Unity needs a
Unity ID and license activation. Neither can be done by an automated
session — they're real account/interactive-UI actions only a human can
perform. The adapter code for both is real (detection, `.uproject`
validation for Unreal; install/module/license detection for Unity) —
what's missing is the installation itself, not the integration code.

**Why does Unity show as "installed" but still can't build?**
Two independent reasons: it's never been activated with a Unity ID
(even the free tier needs this), and it has no Android Build Support
module installed. Both are checked via real filesystem inspection, not
assumed — see `crates/omni-unity-adapter`.

**Can I use `rai game build android` today?**
Only if you have a real Godot installation with matching export
templates. Run `rai game doctor` first — it will tell you plainly if
not.

**Why does `bevy-2d-platformer`/`bevy-3d-thirdperson` work but
`open-world-android` doesn't?**
Bevy is a Rust library (just `cargo build`), not a separate engine
binary to install — this environment already has the Rust toolchain
needed to build it. Godot is a separate program that has to be
installed first.

**Does `main_scene: src/main.rs` make sense for Bevy?**
Bevy has no engine-native scene-file format the way Godot/Unity do;
`main_scene` is repurposed to mean "the crate's entry Rust file" for
that engine — documented in `specs/game-project.schema.json` and
`crates/omni-bevy-adapter`.

**Where do I report a real bug I found while actually running one of
these?**
Open an issue on the repository. Actually running
`examples/open-world-android` in a real Godot editor for the first
time is explicitly the most valuable next verification step this
project needs — see
[`ROADMAP.md`](ROADMAP.md).

**Is there a mission-scripting language, a dialogue tree editor, an
inventory system, etc.?**
No — see [`docs/game-systems/`](../game-systems/README.md) for exactly which
systems are real vs. planned. Several (inventory, combat, wanted
system, audio, animation, multiplayer, weather, day/night) are fully
planned, zero-code design docs today, stated as such plainly.

**Will `rai` ever support engine X?**
Possibly — `GameEngineAdapter` (`crates/omni-game-api`) is designed so
a new engine adapter is additive: implement the trait, add the engine
name to the schema's enum, add one CLI dispatch arm. No architectural
change needed.
