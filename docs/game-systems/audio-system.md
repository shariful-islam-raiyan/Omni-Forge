# Audio system

## Status: Planned, not implemented

**No audio exists anywhere in this repository.**
`examples/open-world-android` and `examples/bevy-2d-platformer` are
both completely silent — no music, no SFX, no ambient sound.

## Purpose (when built)

Music, SFX (footsteps, vehicle engine, interact/jump cues, mission
feedback), and (for `horror.md`) positional ambient audio.

## Architecture (proposed, not built)

Godot's real, built-in audio nodes (`AudioStreamPlayer` for 2D/
non-positional, `AudioStreamPlayer3D` for positional) plus audio bus
routing (music/SFX/UI volume groups) — no custom audio engine needed,
same "orchestrate the real engine's own system" principle as
everything else in this project.

## Dependencies (would need)

Real audio asset files (`.ogg`/`.wav`) — none exist in this repository
(see `docs/game-development/assets.md`: the current example
deliberately has zero external assets, audio included).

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

1. Source or create a small set of original SFX (jump, interact,
mission complete) — original or explicitly-licensed per
`docs/game-development/assets.md`'s rules, never ripped from another
game. 2. One `AudioStreamPlayer` per SFX, triggered from the existing
signal points (`TouchInput.jump_pressed`, `MissionManager.mission_completed`,
etc. — the signal plumbing already exists, audio is just a new
listener on it). 3. Background music via a looping
`AudioStreamPlayer`. 4. Audio bus volume groups + a settings UI.
