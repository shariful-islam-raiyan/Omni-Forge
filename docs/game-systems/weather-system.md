# Weather system

## Status: Planned, not implemented

**No weather system exists anywhere in this repository.**
`examples/open-world-android` has one static `DirectionalLight3D`
("Sun") with no variation over time.

## Purpose (when built)

Dynamic rain/fog/overcast conditions — relevant to
`gta-style-open-world.md`, `open-world.md`, and `horror.md` (weather
as atmosphere).

## Architecture (proposed, not built)

- A weather-state singleton (same autoload pattern as `TouchInput`/
  `SaveSystem`) tracking the current condition and a transition timer.
- Visual implementation via Godot's real `WorldEnvironment` node
  (fog density, sky parameters) and a particle system for rain —
  neither is used anywhere in this project yet.
- Gameplay effects (reduced visibility, slippery vehicle handling in
  rain) are optional and should come after the purely visual version
  works.

## Dependencies (would need)

`WorldEnvironment` + `GPUParticles3D` — real Godot nodes, unused so
far in this codebase.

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

1. Add a `WorldEnvironment` node with fog support. 2. A weather-state
singleton with 2-3 states (clear/overcast/rain). 3. A rain particle
effect. 4. (Optional) gameplay effects once the visual version is
confirmed working in a real editor.
