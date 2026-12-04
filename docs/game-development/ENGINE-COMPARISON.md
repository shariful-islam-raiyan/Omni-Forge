# Engine comparison

This compares the four engines OmniForge has adapter code for, on the
two axes that actually matter for choosing one: real engine
capability (general knowledge, not OmniForge-specific), and **this
project's own current, real integration status** (very specific, and
the part most likely to actually matter for your next step).

## Integration status (checked on this project's own development machine)

| Engine | Installed here? | Licensed/activated? | Can build here today? | OmniForge adapter |
|---|---|---|---|---|
| **Bevy** | N/A — it's a Rust crate, always available | N/A | **Yes — verified** (`examples/bevy-2d-platformer`, `examples/bevy-3d-thirdperson`) | `crates/omni-bevy-adapter`, real |
| **Godot** | No | N/A | No — not installed | `crates/omni-godot-adapter`, real, verification Blocked |
| **Unreal** | No | N/A | No — needs an Epic account + 30-100GB | `crates/omni-unreal-adapter`, detection/`.uproject`-validation only |
| **Unity** | **Yes** (6000.5.7f1) | **No** — never activated with a Unity ID | No — license + missing Android module both block it | `crates/omni-unity-adapter`, detection/module/license-aware only |

Run `rai game engines` for the live version of this table on whatever
machine you're reading this from — it will differ from the above once
any of these install states change.

## General engine capability (not OmniForge-specific)

| Capability | Godot | Unreal | Unity | Bevy |
|---|---|---|---|---|
| License | MIT, free | Free until revenue threshold, then royalty | Free tier with limits, then subscription | MIT/Apache-2.0, free |
| 3D rendering | Forward+/Mobile/Compatibility renderers | Nanite + Lumen (industry-leading) | Built-in + HDRP/URP pipelines | wgpu-based, improving each release |
| Large open-world tooling | No built-in World-Partition equivalent (see ADR 0020) | **World Partition** — purpose-built | Large-world streaming via addressables/scene management | No first-party large-world system |
| Vehicle physics | Built-in `VehicleBody3D` (arcade-grade) | Chaos Vehicles (production-grade) | Built-in `WheelCollider` | No first-party vehicle physics |
| Headless CLI automation | Real, documented (`--headless --export-*`) | Real, documented (UAT `BuildCookRun`) | Real (`-batchmode -quit`), but needs a valid license first | N/A — it's just `cargo build` |
| Android export | Real, no NDK needed for default export | Real, via Turnkey-managed SDK/NDK/JDK | Real, needs the Android module installed | Needs `cargo-apk`/`cargo-ndk` + the NDK (community tooling) |
| Editor | Yes, full | Yes, full | Yes, full | **None** — Bevy has no first-party editor; `cargo run` *is* the dev loop |
| Scripting | GDScript (dynamic) or C# | C++ and Blueprint (visual) | C# | Rust (compiled, strongly typed) |
| Team-scale fit | Solo/small teams | Small to AAA teams | Solo to large teams | Solo/small teams (younger ecosystem) |

## Which one for which goal

- **"I want to start building right now, zero installs"** → Bevy.
- **"I want a real editor, and I'm willing to install Godot"** → Godot.
- **"I need genuinely large-world tooling (true GTA scale) and have
  the time/hardware for Unreal"** → Unreal, once a real install exists.
- **"My team already knows Unity, or needs its asset-store ecosystem"**
  → Unity, once licensed and the Android module is installed.

## Full sourced rationale

See [`docs/decisions/0020-game-engine-selection.md`](../decisions/0020-game-engine-selection.md)
for the original, cited (godotengine.org/epicgames.com docs)
comparison that drove the initial Godot selection, and
[`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/OMNIFORGE_GAME_ECOSYSTEM_STATUS.md)
at the repository root for the current, live status this page
summarizes.
