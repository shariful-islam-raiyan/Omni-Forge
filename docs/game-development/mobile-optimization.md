# Mobile performance

## Performance profiles

`game.yaml`'s `rendering` and `performance_targets` blocks define
explicit, configurable profiles rather than promising one fixed
frame-rate across every device:

```yaml
rendering:
  profile: balanced       # low | balanced | high
  shadow_quality: medium  # off | low | medium | high
  draw_distance_m: 150
  renderer: mobile        # forward_plus | mobile | compatibility

performance_targets:
  profile: balanced
  target_fps: 30
  device_class: mid-range
```

`renderer: mobile` selects Godot's real Forward Mobile rendering
pipeline (`rendering/renderer/rendering_method = "mobile"` in
`project.godot`) — the path Godot's own documentation recommends for
phone-class GPUs over the full Forward+ desktop pipeline.

## What's actually been measured: nothing yet

**No performance numbers are claimed anywhere in this project.** There
is no installed Godot engine on this development machine to build or
profile `examples/open-world-android` with, so there is no FPS,
draw-call, memory, or thermal measurement to report. Any future claim
of "stable 30/60 FPS" must name the specific device/emulator it was
measured on and the build (debug/release, which rendering profile) —
per the mission's own instruction not to claim a frame rate without
measured evidence.

## What the vertical slice does to keep cost low, by construction

- Every mesh is a primitive (`BoxMesh`/`CylinderMesh`/`CapsuleMesh`) —
  cheap to rasterize, no imported high-poly models, no texture
  decompression cost.
- Sector-based visibility culling (see
  [open-world-architecture.md](open-world-architecture.md)) keeps the
  number of visible/physics-active nodes bounded regardless of total
  district size — at most a 3×3 sector window plus always-active
  gameplay actors.
- `npc_population_cap: 6` and `traffic_vehicle_cap: 1` bound the number
  of independently-simulated characters.
- No real-time shadows configuration beyond one `DirectionalLight3D`
  with `shadow_enabled = true` — no per-building shadow casters beyond
  what that one light already produces.

## A realistic device compatibility matrix (stated, not measured)

| Device class | Expected profile | Measured? |
|---|---|---|
| High-end (recent flagship SoC) | `high` | No |
| Mid-range (the `device_class` this example targets) | `balanced` | No |
| Low-end / older hardware | `low` | No |

Filling in the "Measured?" column requires an actual device or
emulator run, which is the concrete next step once Godot is installed
and a real APK exists — see `OMNIFORGE_GAME_DEVELOPMENT_REPORT.md`'s
"Next implementation phases."

## Where hardware profiling is unavailable (this session)

Stated clearly rather than guessed around: this development machine has
no installed Godot engine, no built APK, and therefore no attached or
emulated Android device has run this project. `rai game doctor`/`rai
game engines` can report Godot's install status truthfully; nothing in
this repository claims an FPS number, memory figure, or thermal result
beyond that.
