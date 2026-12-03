# Traffic system

## Purpose

AI-driven vehicle traffic sharing the roads with the player.

## Status: Planned, not implemented

**This system does not exist in this repository.**
`examples/open-world-android` has pedestrian NPCs
(`docs/game-systems/npc-ai.md`) and one player-driven vehicle
(`docs/game-systems/vehicle-system.md`), but no AI-driven traffic
vehicle. `game.yaml`'s `world.traffic_vehicle_cap: 1` currently refers
to the *player's* one vehicle, not a traffic population — a real,
honest naming confusion worth fixing before this system is built (the
field should probably be renamed or clarified once traffic exists).

## Architecture (proposed, not built)

The most direct real path: reuse `vehicle/vehicle.gd`'s
`VehicleBody3D` body/wheel setup, replace the `_driver`-based input
read with waypoint-following steering (the same pattern
`npc/npc.gd` already uses for pedestrians, adapted to vehicle physics
instead of `move_and_slide`). Lane-following would need waypoints
placed along road centerlines, which the current procedural road-grid
generation (`city_district.gd::_build_city_grid`) does not currently
emit as data a traffic system could consume — it only emits visual/
collision geometry, not a road-graph.

## Dependencies (would need)

- A road-graph data structure (not currently generated).
- Collision/avoidance between traffic vehicles (not currently needed
  by anything else in this project).

## Configuration (proposed)

`game.yaml`'s `world.traffic_vehicle_cap` already exists in the
schema and is the natural place to cap a future traffic population.

## Implementation

None exists.

## Example

None exists.

## Testing

Not applicable — nothing to test.

## Limitations

Everything — this is a fully planned, unimplemented system. Listed
here (rather than omitted) because the mission's own documentation
requirements ask for it explicitly; this doc exists to be honest about
the gap, not to imply progress that hasn't happened.

## Troubleshooting

Not applicable.

## Roadmap to a first real version

1. Generate a real road-graph alongside (not instead of) the visual
   grid in `city_district.gd`. 2. One AI vehicle following that graph
   with simple waypoint-seeking (reuse `npc.gd`'s pattern). 3. Basic
   collision avoidance between traffic vehicles. 4. A population cap
   enforced against `game.yaml`'s `traffic_vehicle_cap`.
