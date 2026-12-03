# Day/night cycle

## Status: Planned, not implemented

**No day/night cycle exists anywhere in this repository.**
`examples/open-world-android`'s one `DirectionalLight3D` has a fixed
rotation (`rotation_degrees = Vector3(-55, -30, 0)`) set once in the
`.tscn` file and never changed at runtime.

## Purpose (when built)

Rotating the sun light over time to simulate a day/night cycle —
relevant to `gta-style-open-world.md`/`open-world.md`/`simulation.md`.

## Architecture (proposed, not built)

A time-of-day value (`0.0`-`24.0` or `0.0`-`1.0`) advanced each
`_process(delta)` by a configurable rate, driving the sun
`DirectionalLight3D`'s rotation and (optionally) a `WorldEnvironment`'s
sky/ambient color via interpolation between a small set of keyframes
(dawn/noon/dusk/midnight colors). This is a well-understood, common
Godot pattern — not implemented here, but architecturally simple once
`weather-system.md`'s `WorldEnvironment` dependency exists.

## Dependencies (would need)

A `WorldEnvironment` node for sky/ambient color changes (optional —
sun rotation alone is a real, if partial, day/night effect without it).

## Configuration

Not represented in the schema today; a `day_length_minutes` field
under a future `world:` sub-block would be the natural place.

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

1. A time-of-day value advanced over real time. 2. Sun rotation driven
by it (the simplest real version — already has a real light node to
animate, `city_district.tscn`'s "Sun"). 3. Sky/ambient color
interpolation via `WorldEnvironment` once that exists.
