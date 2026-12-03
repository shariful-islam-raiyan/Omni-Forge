# World streaming

## Purpose

Keep only the content near the player (or vehicle) active, so a world
larger than "load everything at once" stays viable.

## Architecture

**Visibility-based sector culling** — the real, implemented pattern in
`examples/open-world-android`. This is deliberately *not* full add/
remove-from-tree streaming; see
[`docs/game-development/open-world-architecture.md`](../game-development/open-world-architecture.md)
for the complete writeup (this doc is the system-level summary; that
one is the architecture deep-dive).

Every grid cell's real/collision geometry is generated once at startup
and kept in `_sectors: { Vector2i -> Array[Node3D] }`; every frame, the
cell within Chebyshev distance 1 of the player/vehicle's current cell
is set `visible = true`, everything else `visible = false`.

## Dependencies

None beyond Godot's own `Node3D.visible` property — no custom
rendering/culling system.

## Configuration

```yaml
world:
  streaming: sector-based
  sector_size_m: 20
  max_active_sectors: 9
```

`sector_size_m` matches `city_district.gd`'s `BLOCK_SPACING` constant;
`max_active_sectors` matches `(2 * ACTIVE_RADIUS_CELLS + 1)^2` with
`ACTIVE_RADIUS_CELLS = 1` — config and code are kept in sync by
construction, not merely by convention (if you change
`ACTIVE_RADIUS_CELLS` in code, update `max_active_sectors` in
`game.yaml` to match, and vice versa).

## Implementation

```gdscript
func _update_sector_streaming() -> void:
    var focus := _get_focus_position()
    var focus_cell := Vector2i(int(round(focus.x / BLOCK_SPACING)), int(round(focus.z / BLOCK_SPACING)))
    for key in _sectors.keys():
        var active := (
            abs(key.x - focus_cell.x) <= ACTIVE_RADIUS_CELLS
            and abs(key.y - focus_cell.y) <= ACTIVE_RADIUS_CELLS
        )
        for node in _sectors[key]:
            if node.visible != active:
                node.visible = active
```

## Example

`examples/open-world-android/game/world/city_district.gd`.

## Testing

Not run-verified.

## Limitations

- Visibility toggling, not real memory unloading — a far-away sector's
  geometry stays resident in memory, just not rendered/processed; at
  this example's small scale that's fine, but it will not scale to a
  genuinely large world without real streaming (see
  `docs/game-development/open-world-architecture.md`'s "Scaling beyond
  this district" section for the real next-step design, including
  `ResourceLoader.load_threaded_request`).
- Collision shapes on invisible sectors are not explicitly disabled
  (only the `MeshInstance3D`/`StaticBody3D`'s `visible` flag is
  toggled) — whether Godot's physics engine still processes a
  `visible = false` `StaticBody3D`'s collision has not been verified
  against the real engine.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
If sector transitions are visibly abrupt once tested, increase
`ACTIVE_RADIUS_CELLS` (and update `max_active_sectors` to match) at
the cost of more simultaneously-active geometry.
