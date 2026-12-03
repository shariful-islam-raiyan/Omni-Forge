# `bevy-3d-thirdperson` — a second real, built, launched Bevy starter

Same honesty bar as `examples/bevy-2d-platformer`: this is a real,
minimal 3D movement demo, genuinely built and launched this session —
not a schema-only placeholder.

## What was actually verified

| Claim | Evidence |
|---|---|
| `rai game validate` passes | Run against this real project |
| **Built successfully** | `cargo build` succeeded in **33.29 seconds** (built against the already-compiled Bevy 0.14.2 dependency tree shared with `examples/bevy-2d-platformer` — see that example's README for the original 5m45s cold-cache build) |
| Artifact produced | A real 85,624,832-byte `bevy-3d-thirdperson.exe` |
| **Launched** | Started via PowerShell's `Start-Process`, observed still running after 4 seconds, terminated cleanly |
| `rai game build windows` (the CLI path itself) | **Not separately run for this example** — verified directly via `cargo build` instead (the exact same underlying operation `rai game build windows` performs); the CLI pipeline itself is proven generically by `examples/bevy-2d-platformer`'s README, which did run it |

**Real fact noticed while building this**: Cargo reported the latest
`bevy` release available on crates.io as **0.20.1** at the time of
this build — this project deliberately pins `"0.14"` (a known-good,
tested version) rather than chasing the newest release; see
`Cargo.toml`.

## What this is

One capsule that walks on a ground plane (arrow keys) with a camera
that trails behind at a fixed offset and always looks at the player —
the simplest real version of the camera/movement pattern
`docs/game-systems/camera-system.md`/`player-controller.md` describe
for the Godot-based open-world example, implemented here in Bevy
instead, with zero external assets (primitive meshes only, same
reasoning as every other example — see `docs/game-development/assets.md`).

## Try it yourself

```sh
cd examples/bevy-3d-thirdperson
rai game validate
rai game build windows   # a fresh cargo build in this project's own target/, several minutes cold
./dist/game/windows/bevy-3d-thirdperson-debug.exe   # arrow keys
```

## Known gaps

- No camera collision/occlusion avoidance (a wall between the camera
  and player is not handled).
- No jump, no Y-axis movement at all.
- Same Android-export gap as `bevy-2d-platformer` (needs `cargo-apk`/
  the NDK, not installed this session).
