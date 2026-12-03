# Multiplayer (cross-genre)

This guide covers networking as a cross-cutting concern, since
"multiplayer" isn't a gameplay genre by itself — pair it with whichever
genre guide matches your actual game (`fps.md`, `racing.md`,
`strategy.md`, etc.) for gameplay-specific guidance.

**Engine recommendation**: **Godot** has a real, built-in high-level
multiplayer API (`MultiplayerAPI`, `MultiplayerSynchronizer`,
`ENetMultiplayerPeer`) — a genuine, documented starting point. **Bevy**
has no first-party networking; community crates (`bevy_replicon`,
`renet`) exist but are not evaluated or integrated in this ecosystem.
Neither is implemented in any example here.

## What this needs, regardless of genre

| System | Notes |
|---|---|
| Transport | Godot's `ENetMultiplayerPeer` (UDP-based, built in) is the real, documented default; WebSocket/WebRTC variants exist for web deployment |
| State replication | Deciding what's server-authoritative vs. client-predicted is the central design question — gets harder the more real-time/competitive the genre is (see `fps.md`'s note on lag compensation) |
| Lobby/matchmaking | Entirely project-specific; nothing built-in solves this generically |
| Save/load | Server-side persistence if the game has any, rather than (or in addition to) client-local save files |

## Genre-specific networking difficulty (roughly, easiest to hardest)

1. Turn-based (strategy, RPG) — just send completed turns; easiest.
2. Cooperative, non-competitive (survival, simulation) — moderate;
   occasional desync is tolerable.
3. Real-time competitive (racing, strategy with real-time combat) —
   needs real client-prediction/reconciliation.
4. Twitch-reflex competitive (FPS, fighting games) — needs lag
   compensation and rollback-quality netcode; the hardest tier, and
   the one most likely to need an engine/middleware built for it.

## Mobile considerations

Mobile networks have higher and more variable latency than wired
connections — budget for this in whichever prediction/reconciliation
model is chosen, don't assume desktop-measured latency numbers apply.

## Testing

Networked gameplay needs testing under *simulated* bad network
conditions (packet loss, latency, jitter) in addition to normal
testing — not yet tooled anywhere in this project.

## What OmniForge supports today / what's missing

OmniForge's `rai game *` pipeline doesn't change for multiplayer
games — it's still "validate this project, build it for this
platform." **No multiplayer-specific tooling, testing harness, or
example exists anywhere in this repository.** This is the single
largest, most honestly-stated gap in this documentation library.

## Roadmap

1. Choose a genre + difficulty tier from the table above before
starting. 2. Prototype the simplest possible networked interaction
(two clients seeing each other move) before any real gameplay.
3. Decide the authority model explicitly (server-authoritative vs.
client-predicted) in writing before implementing it.

## Relevant `rai` commands

Unchanged from the base genre — `rai game validate`/`build`/`test`.
Nothing multiplayer-specific exists in the CLI.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
No multiplayer-specific entries exist yet since nothing is implemented.
