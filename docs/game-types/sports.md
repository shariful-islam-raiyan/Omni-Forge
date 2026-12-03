# Sports

**Engine recommendation**: **Unity** is the commercial sports-game
industry's common choice (strong animation/IK tooling) — this
ecosystem's Unity adapter is currently detection-only, build Blocked
(no license activated on this machine; see
[ADR 0020](../decisions/0020-game-engine-selection.md)'s sibling
status doc). **Godot** is a fully viable alternative for an indie-
scoped sports game and is the one with a real, usable adapter here.

## What this genre is

Rule-based competitive gameplay modeled on a real sport — the genre's
hard problems are usually physics (ball/puck behavior), animation
(believable human movement), and AI (teammate/opponent behavior), far
more than world-building.

## Core systems needed

| System | Notes |
|---|---|
| Ball/object physics | Real, tuned rigid-body physics (bounce, spin, friction) — Godot's `RigidBody3D` is the real starting primitive, not yet used anywhere in this repository |
| Player character physics/animation | Believable athletic movement is genuinely hard — full-body IK and animation blending are usually required, well beyond this repository's current capsule-character references |
| Rules/scoring logic | Project- and sport-specific game logic |
| Camera | Often a broadcast-style dynamic camera, a different problem from every follow-camera in this library |
| AI (teammates/opponents) | Real tactical positioning logic, not a simple waypoint loop |

## Assets needed

Rigged athlete models with sport-specific animation sets, venue/field
art, ball/equipment models.

## Mobile considerations

Simplified touch controls are standard for mobile sports games (full
athletic control schemes rarely translate well to touch) — a real
design simplification to plan for, not a limitation to fight.

## Performance considerations

Many animated characters on screen simultaneously (a full team) is the
real cost driver — animation blending cost compounds with character
count.

## Testing / Build / Export

Same `rai game *` pipeline (for Godot; Unity's build path remains
Blocked in this ecosystem until licensed).

## What OmniForge supports today / what's missing

Supported: the generic pipeline for Godot; honest Unity detection
(install found, license/module status reported) for when that becomes
available. Missing: literally every sport-specific system — ball
physics, athlete animation, rules logic. This is one of the least-
built-out genres in this library relative to its real engineering
demands.

## Roadmap

1. Prototype ball/object physics in isolation first (it's the
highest-risk system). 2. A minimal rules/scoring loop with placeholder
characters. 3. Replace placeholders with animated characters once the
core loop works. 4. Camera.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-sports-game }
engine: { name: godot, version: "4.7" }
game_type: 3d
target_platforms: [android, windows]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`, `rai
game doctor` (to check Unity's real status if evaluating that path).

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
