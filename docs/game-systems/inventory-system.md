# Inventory system

## Status: Planned, not implemented

**No inventory system exists anywhere in this repository.** Neither
`examples/open-world-android` nor `examples/bevy-2d-platformer` has
items, a player inventory, or pickups.

## Purpose (when built)

Tracking items the player holds/can use — relevant to `2d-rpg.md`,
`survival.md`, and `gta-style-open-world.md`'s later roadmap stages.

## Architecture (proposed, not built)

A data-driven item model (Godot: a `Resource`-based `ItemData` class
per item type) plus a runtime inventory (an `Array`/`Dictionary` of
`{item_id, quantity}` on the player or a dedicated `Inventory` node) is
the real, conventional pattern — no Godot built-in inventory system
exists to adopt wholesale.

## Dependencies (would need)

- Item data resources.
- A UI grid/list to display inventory contents (see
  `docs/game-systems/graphics-and-rendering.md`'s UI notes — nothing
  specific implemented).
- Save/load integration (`docs/game-systems/save-load.md`'s existing
  JSON pattern would need to serialize item lists too).

## Configuration

Not represented in `specs/game-project.schema.json` today — adding an
`items:`/`inventory:` block would be a real, backward-compatible
schema addition (additive, optional, following the same pattern
`game.entry` itself was added to `omni.yaml` with).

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

1. Define `ItemData` as a `Resource` script (id, display name, icon,
   stackable flag). 2. A flat `Dictionary` inventory on the player.
3. A pickup `Area3D` (reusing the exact interact pattern already used
for vehicle entry) that adds an item to the inventory on interact.
4. A minimal UI list. 5. Save/load integration.
