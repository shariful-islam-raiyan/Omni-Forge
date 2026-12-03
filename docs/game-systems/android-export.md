# Android export

This is a short, system-level pointer. The full writeup — exact
requirements, sources, this machine's real toolchain state, and CI
feasibility — lives in
[`docs/game-development/android-export.md`](../game-development/android-export.md);
read that one for depth. This page exists only to satisfy this
library's "every system gets its own page" convention without
duplicating that content.

## Purpose

Produce a real, installable Android package (APK) from a game project.

## Architecture

`GameEngineAdapter::export_android` (see
[`docs/game-development/engine-adapters.md`](../game-development/engine-adapters.md)) —
implemented for `godot` (real, verification Blocked — no Godot
installed), stubbed-BLOCKED for `unreal`/`unity` (no installation/
license), and explicitly unsupported for `bevy` (needs `cargo-apk`/
the NDK, declined this session).

## Dependencies

Per engine — see `docs/game-development/android-export.md`'s exact,
sourced requirements table.

## Configuration

```yaml
target_platforms: [android]
android:
  package: dev.omniforge.yourgame
  app_label: "Your Game"
  min_sdk: 24
  target_sdk: 35
  architectures: [arm64-v8a]
```

## Implementation

`rai game build android` / `rai game export android` — see
`crates/omni-cli/src/commands/game.rs::build`.

## Example

`examples/open-world-android` (Godot, Blocked on install) is the only
project in this repository targeting Android.
`examples/bevy-2d-platformer` targets `windows` only, specifically
because its Android path is also Blocked (no NDK).

## Testing

`crates/omni-godot-adapter/tests/compile.rs::builds_a_real_android_export_end_to_end`
is a real, gated (`OMNIFORGE_RUN_GODOT_E2E=1`) test, currently
skipping on this machine.

## Limitations

No real APK has been produced, verified, installed, or launched in
this entire ecosystem as of this writing. See
`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` for the exact, current blocker.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md)
and [`docs/game-development/android-export.md`](../game-development/android-export.md).
