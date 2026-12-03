# Combat system

## Status: Planned, not implemented

**No combat system exists anywhere in this repository.** No health,
damage, weapons, or hit detection exist in `examples/open-world-android`
or `examples/bevy-2d-platformer`.

## Purpose (when built)

Relevant to `3d-action-adventure.md`, `fps.md`, `third-person-shooter.md`,
and `gta-style-open-world.md`'s stage 7 ("Combat and wanted system").

## Architecture (proposed, not built)

- **Hit detection**: `Area3D` hitboxes/hurtboxes (the same primitive
  already used for the mission checkpoints and vehicle interact zones
  — this project already has three independent real uses of `Area3D`
  for "did X overlap Y" logic, so a combat hitbox is architecturally
  the same pattern again, not a new mechanism).
- **Health**: a simple `health: float` + `take_damage(amount)` on
  whatever `CharacterBody3D` can be hurt (player, NPC/enemy).
- **Weapons**: either melee (an `Area3D` that activates briefly during
  an attack animation) or ranged (a raycast or spawned projectile).

## Dependencies (would need)

An animation state machine (`docs/game-systems/animation-system.md` —
also not implemented) for attack/hit-reaction timing to feel correct;
combat without animation feedback reads as broken even if the
underlying logic is correct.

## Configuration

Not represented in the schema today.

## Implementation

None exists.

## Example

None exists.

## Testing

Not applicable.

## Limitations

Everything — fully planned, not implemented.

## Troubleshooting

Not applicable.

## Roadmap to a first real version

1. Health + `take_damage` on the player and one enemy type.
2. One melee attack using a timed `Area3D` hitbox. 3. A hit-reaction
(even just a color flash, before real animation exists). 4. A death/
respawn flow.
