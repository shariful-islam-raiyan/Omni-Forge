# Horror

**Engine recommendation**: **Godot** — its real-time lighting
(`DirectionalLight3D`/`OmniLight3D`/`SpotLight3D` with real-time
shadows, already used minimally in `examples/open-world-android`'s one
sun light) is the actual engine of a horror game's atmosphere; no
special engine feature is needed beyond what's already used here.

## What this genre is

Atmosphere- and tension-driven gameplay — lighting, sound design, and
pacing matter far more than mechanical complexity. Often first- or
third-person exploration with limited combat ability (or none).

## Core systems needed

| System | Notes |
|---|---|
| Player controller | Usually deliberately *slower/weaker* than an action game's — reuse `player.gd`'s movement but tune speeds down and remove/limit combat |
| Lighting | The genre's core tool — dynamic shadows, flickering lights, darkness as a mechanic. `examples/open-world-android`'s one `DirectionalLight3D` with `shadow_enabled = true` is a real (if minimal) starting point |
| Audio | Positional/ambient sound design is arguably *the* most important system in this genre — not implemented anywhere here |
| AI (if a monster/stalker exists) | Needs to feel threatening without being simplistic — a real, hard AI design problem, not implemented |
| Interaction | Item pickups, door/light switches — the same `Area3D` interact pattern used for vehicle entry generalizes directly |

## Assets needed

Atmospheric environment art (horror leans heavily on visual detail and
sound more than most genres), a monster/antagonist model if applicable.

## Mobile considerations

Touch controls for a slow, exploration-paced game are less demanding
than for an action game — `examples/open-world-android`'s existing
mobile HUD pattern (joystick + look-drag + interact) is directly
sufficient without new controls.

## Performance considerations

Real-time dynamic shadows/lighting (the genre's core visual tool) are
genuinely expensive on mobile GPUs — this is one of the few genres
where "Low" rendering profile vs. "High" will visibly change the game's
actual atmosphere, not just frame rate. Budget real device testing.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: movement/interaction foundation, basic lighting. Missing:
sound design tooling, monster AI, scripted scare/event sequencing (a
real, horror-specific "trigger a scripted moment" system, analogous to
the mission checkpoint pattern but for atmosphere/story beats instead
of objectives).

## Roadmap

1. Reuse movement, tune pacing down. 2. Build one genuinely dark,
well-lit (and well-*unlit*) environment. 3. Positional audio cues.
4. One scripted event (reuse the `Area3D` trigger pattern from the
mission system). 5. Performance-test the lighting on a real device
before adding more.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-horror-game }
engine: { name: godot, version: "4.7" }
game_type: 3d
target_platforms: [android, windows]
main_scene: world/main.tscn
rendering:
  profile: high
  shadow_quality: high
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
