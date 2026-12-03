# NPC AI

## Purpose

Pedestrians that walk a believable loop without the player's input.

## Architecture

A `CharacterBody3D` with a fixed, small array of waypoints, seeking
toward the current target and advancing to the next when within
`ARRIVE_RADIUS`. **This is waypoint-following, not pathfinding** — it
has no obstacle avoidance and no navmesh; it's a deliberately minimal
"basic pedestrian movement" implementation, not a general AI system.

```
CharacterBody3D (Npc, script: npc.gd)
├── CollisionShape3D (CapsuleShape3D, built in code)
└── MeshInstance3D (CapsuleMesh, built in code)
```

## Dependencies

None beyond Godot's own physics (`move_and_slide`). No navigation
server, no behavior tree.

## Configuration

`waypoints: Array[Vector3]` is settable by whatever spawns the NPC;
`examples/open-world-android/game/world/city_district.gd` currently
spawns NPCs without assigning waypoints, so each one falls back to
`npc.gd`'s own small default loop around its spawn point.

## Implementation

```gdscript
func _physics_process(delta: float) -> void:
    var target: Vector3 = waypoints[_target_index]
    var to_target := target - global_position
    to_target.y = 0.0
    if to_target.length() < ARRIVE_RADIUS:
        _target_index = (_target_index + 1) % waypoints.size()
    else:
        var dir := to_target.normalized()
        velocity.x = dir.x * WALK_SPEED
        velocity.z = dir.z * WALK_SPEED
        rotation.y = lerp_angle(rotation.y, atan2(dir.x, dir.z), ROTATION_SPEED * delta)
    move_and_slide()
```

## Example

`examples/open-world-android/game/npc/npc.gd`; six instances spawned
by `city_district.gd::_spawn_npcs`.

## Testing

Not run-verified.

## Limitations

- **No obstacle avoidance** — an NPC will walk through a building if
  its waypoints happen to pass through one (not currently an issue
  only because the default waypoint loops are small and placed away
  from buildings by luck of spawn position, not by design).
- No real pathfinding (`NavigationServer3D`) — a real next step for
  anything beyond a fixed small loop.
- No schedules, dialogue, or reaction to the player.
- No population management beyond a fixed spawn count
  (`game.yaml`'s `npc_population_cap` is declared but not enforced by
  any spawning logic that reads it).

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
If NPCs walk into geometry once tested, either hand-place waypoints
away from obstacles or replace this system with real
`NavigationAgent3D`-based pathfinding.
