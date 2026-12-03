# Wanted system

## Status: Planned, not implemented

**No wanted/police-pursuit system exists anywhere in this repository.**
This is a GTA-genre-specific system (see
[`docs/game-types/gta-style-open-world.md`](../game-types/gta-style-open-world.md)'s
stage 7) with no analog yet in `examples/open-world-android`.

## Purpose (when built)

Escalating consequences for player actions the game considers
"crimes" — typically a visible wanted-level meter, increasingly
aggressive police AI response, and a way to lose the pursuit.

## Architecture (proposed, not built)

- A `wanted_level: int` tracked on a game-state singleton (this
  project already has the right pattern for this — `TouchInput` and
  `SaveSystem` are both real autoload singletons; a `GameState`
  autoload following the same convention is the natural home).
- Trigger conditions that raise it (combat with civilians/police,
  certain mission failures) — entirely project-specific logic.
- Police AI that increases in aggression/numbers as the level rises —
  depends on `docs/game-systems/npc-ai.md`'s pathfinding being real
  first (the current waypoint-loop NPCs cannot chase a moving player).
- A decay mechanic (losing the pursuit over time/distance).

## Dependencies (would need)

Real NPC pathfinding (current NPCs follow fixed loops, not the
player) — this is a hard prerequisite, not an independent system.

## Configuration

Not represented in the schema today.

## Implementation

None exists.

## Example

None exists.

## Testing

Not applicable.

## Limitations

Everything — fully planned, not implemented, and blocked on NPC AI
being more capable than it currently is.

## Troubleshooting

Not applicable.

## Roadmap to a first real version

1. Build real NPC pathfinding first (prerequisite, see
`docs/game-systems/npc-ai.md`'s roadmap). 2. A `wanted_level` game-
state value + one real trigger condition. 3. One police NPC that
chases the player when wanted_level > 0. 4. A visible wanted-level UI
indicator. 5. A decay/escape condition.
