# Multiplayer system

## Status: Planned, not implemented

**No networking code exists anywhere in this repository.** See
[`docs/game-types/multiplayer.md`](../game-types/multiplayer.md) for
the genre-level (cross-cutting) discussion this system-level doc
complements.

## Purpose (when built)

Shared, synchronized game state across multiple real clients.

## Architecture (proposed, not built)

Godot's real, built-in high-level multiplayer API
(`MultiplayerAPI`, `ENetMultiplayerPeer`, `MultiplayerSynchronizer`)
is the documented, built-in starting point for a Godot project — no
custom networking engine needed. For `examples/bevy-2d-platformer`,
Bevy has no first-party networking; a community crate (`bevy_replicon`
+ `renet`, not evaluated here) would be the real equivalent choice.

## Dependencies (would need)

A transport layer (ENet for Godot; a UDP-based crate for Bevy), and —
for anything beyond turn-based play — a real client-prediction/
reconciliation model (see `docs/game-types/multiplayer.md`'s
difficulty-tier table).

## Configuration

Not represented in the schema today. A future `networking:` block
(model: `none`/`turn-based`/`client-server`, max players, etc.) would
be the natural, additive schema extension.

## Implementation

None exists.

## Example

None exists.

## Testing

Not applicable. When built, this is the system most in need of
testing under *simulated* bad network conditions (latency, jitter,
packet loss) — no tooling for this exists anywhere in this project.

## Limitations

Everything — fully planned, not implemented. This is, by a wide
margin, the least-built-out system in this entire documentation
library, stated plainly rather than implied otherwise.

## Troubleshooting

Not applicable.

## Roadmap to a first real version

1. Pick the simplest possible networked interaction (two Godot clients
seeing each other's position) using `ENetMultiplayerPeer` directly, no
gameplay yet. 2. Decide server-authoritative vs. client-predicted
explicitly, in writing, before writing gameplay-specific networked
code. 3. Only then attempt a real networked gameplay feature.
