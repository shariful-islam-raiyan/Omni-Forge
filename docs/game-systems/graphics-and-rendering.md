# Graphics and rendering

## Purpose

Configurable rendering quality (profiles, shadows, draw distance,
renderer choice) rather than one fixed, unscalable visual target.

## Architecture

`game.yaml`'s `rendering:` block maps toward Godot's real project
settings (`project.godot`'s `[rendering]` section,
`renderer/rendering_method`), but **the mapping is currently only
partial** — `project.godot` hardcodes `rendering_method = "mobile"`
directly; `game.yaml`'s `rendering.profile`/`shadow_quality`/
`draw_distance_m` are declared schema fields with no code yet reading
them to adjust anything at runtime or at export time. This is an
honest, real gap: the *configuration surface* exists (validated by
schema), the *behavior* it should drive does not yet.

## Dependencies

None beyond Godot's own renderer settings.

## Configuration

```yaml
rendering:
  profile: balanced       # low | balanced | high
  shadow_quality: medium  # off | low | medium | high
  draw_distance_m: 150
  renderer: mobile        # forward_plus | mobile | compatibility
```

## Implementation

`project.godot`:

```ini
[rendering]
renderer/rendering_method="mobile"
renderer/rendering_method.mobile="mobile"
textures/vram_compression/import_etc2_astc=true
```

This is a real, static Godot mobile-renderer configuration — it is
not currently varied based on `game.yaml`'s `rendering.profile`.

## Example

`examples/open-world-android/game/project.godot`,
`examples/open-world-android/game/game.yaml`'s `rendering:` block.

## Testing

Not run-verified — no rendering has ever actually happened (no Godot
install). No FPS/draw-call measurement exists; see
`docs/game-development/mobile-optimization.md` and
`docs/game-systems/performance-optimization.md`.

## Limitations

- `rendering.profile`/`shadow_quality`/`draw_distance_m` are
  schema-validated but not yet wired to any real runtime or export-
  time behavior change.
- Every visual in the shipped example is a flat-colored primitive
  mesh — there is no PBR material, dynamic shadow casting beyond one
  light, reflection, or post-processing to actually scale between
  quality levels yet.
- No LOD, no occlusion culling (see
  `docs/game-development/open-world-architecture.md`'s "Scaling beyond
  this district" section).

## Troubleshooting

See [`docs/game-development/mobile-optimization.md`](../game-development/mobile-optimization.md).

## Real next step

Wire `rendering.profile` to something real at export/runtime — e.g.
setting `ProjectSettings` shadow/quality values from a preprocessing
step in the `godot` adapter before export, or at minimum generating
three real `project.godot` variants (low/balanced/high) and selecting
one at export time. Neither exists yet.
