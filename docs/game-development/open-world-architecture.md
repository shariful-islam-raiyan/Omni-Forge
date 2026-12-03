# Open-world architecture

## What Godot provides natively, and what it doesn't

Godot has no built-in equivalent of Unreal's World Partition — there is
no single "enable large-world streaming" checkbox. This is a real,
documented trade-off made in [ADR 0020](../decisions/0020-game-engine-selection.md),
not an oversight: chunked/distance-based loading in Godot is a pattern
built on real, documented primitives (`Node` add/remove, `visible`
toggling, `VisibleOnScreenNotifier3D`, `CollisionShape3D` enable/
disable), not a turn-key subsystem.

## The pattern used in `examples/open-world-android`

`world/city_district.gd` implements a lightweight sector model:

1. The district is a grid of cells, each `sector_size_m` (20m in the
   example) on a side — `game.yaml`'s `world.sector_size_m` field.
2. Each cell's geometry (a road tile, or a sidewalk+building pair) is
   generated once at startup and kept as real nodes in `_sectors: {
   Vector2i -> Array[Node3D] }`.
3. Every frame, the player's (or, if driving, the vehicle's) current
   cell is computed, and every sector within `ACTIVE_RADIUS_CELLS`
   (Chebyshev distance 1, i.e. a 3×3 window — `max_active_sectors: 9`
   in `game.yaml`, deliberately matching the code) is marked
   `visible = true`; everything else is marked `visible = false`.

This is **visibility-based culling**, not full add/remove-from-tree
streaming — a deliberately simpler first real technique, honestly
scoped as such. It demonstrates the pattern (bounded active-content
radius, independent of total world size) at a scale small enough to
verify by inspection; it is not a production-grade asset-streaming
system. The example's own README lists this explicitly as a known
scope boundary.

## Explicit limits defined for this vertical slice (`game.yaml`)

```yaml
world:
  streaming: sector-based
  sector_size_m: 20
  max_active_sectors: 9
  npc_population_cap: 6
  traffic_vehicle_cap: 1
```

These are not aspirational — `npc_population_cap: 6` is exactly the
`NPC_COUNT` spawned in `city_district.gd`, and `max_active_sectors: 9`
is exactly `(2 * ACTIVE_RADIUS_CELLS + 1)^2` with
`ACTIVE_RADIUS_CELLS = 1`. Config and code are kept in sync by
construction, not by convention alone.

## Scaling beyond this district (real next steps, not implemented)

To expand the explorable area without reproducing the "load everything
at once" failure mode this document explicitly avoids:

- **True streaming**: replace `visible = false` with
  `remove_child`/`queue_free` for far sectors and re-instantiate
  (`load(...).instantiate()`) nearby ones on a background thread
  (Godot's `ResourceLoader.load_threaded_request` is the real,
  documented API for this) — avoids holding geometry/physics shapes in
  memory for sectors nowhere near the player.
- **LOD**: Godot's real `VisibilityRange` (mesh-level, distance-based
  LOD swapping) and `GeometryInstance3D.visibility_range_*` properties
  — not used yet in this example since every mesh is a cheap primitive
  with nothing to simplify.
- **Occlusion culling**: Godot's real `OccluderInstance3D` system
  (baked occluders) — not used yet, same reason.
- **Traffic simulation limits**: `traffic_vehicle_cap` is declared in
  the schema and reserved for when AI-driven traffic vehicles are
  actually implemented (not yet — see the example's README).
- **Background loading**: `ResourceLoader.load_threaded_request`/
  `_get_status`/`load_threaded_get`, Godot's real non-blocking asset
  loading API, for whenever external (non-procedural) assets are
  introduced.

## Terrain/environment streaming

Not applicable to this vertical slice — there is no heightmap terrain,
only flat procedural ground. A future larger district would need
Godot's real terrain tooling (there is no first-party terrain system in
core Godot 4; a `Terrain3D`-style add-on or a custom heightmap mesh
would be a real, separate milestone, not attempted here).
