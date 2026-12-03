# Animation system

## Status: Planned, not implemented

**No animation exists anywhere in this repository.** Every character
(player, NPCs) is a static, non-animated `CapsuleMesh` — it moves (its
`Transform3D` changes) but does not visually animate (no walk cycle,
no skeletal mesh at all).

## Purpose (when built)

Visual feedback for movement/combat/interaction state — walk/run/jump/
idle cycles at minimum; attack/hit-reaction for any combat-genre game.

## Architecture (proposed, not built)

Godot's real `AnimationPlayer`/`AnimationTree` (state-machine-capable)
is the built-in tool — no custom animation system needed. Requires a
rigged, skinned mesh rather than the current primitive capsules, which
is itself the larger real blocker: animation tooling is ready to use
the moment real character art exists, but there is no real character
art in this repository (see `docs/game-development/assets.md`).

## Dependencies (would need)

A rigged 3D character model + animation clips (walk/run/jump/idle at
minimum) — none exist. This is fundamentally an asset dependency, not
a code dependency.

## Configuration

Not represented in the schema today.

## Implementation

None exists.

## Example

None exists.

## Testing

Not applicable.

## Limitations

Everything — fully planned, not implemented, and gated on real
character art existing first.

## Troubleshooting

Not applicable.

## Roadmap to a first real version

1. Source or create one rigged character model with a basic walk/run/
jump/idle animation set (original or explicitly-licensed — see
`docs/game-development/assets.md`). 2. Replace the player's
`CapsuleMesh` with it. 3. An `AnimationTree` state machine driven by
`player.gd`'s existing velocity/grounded state (the real movement
logic doesn't need to change — only what's visually displayed does).
4. Repeat for NPCs/vehicle-driver visuals.
