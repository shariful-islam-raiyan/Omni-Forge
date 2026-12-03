# Performance optimization

## Purpose

Keep a game's resource usage (CPU, GPU, memory, battery/thermal on
mobile) within an explicit, configurable budget rather than an
implicit, unmeasured one.

## Architecture

Three independent real mechanisms exist today, none of them tied
together into one measured pipeline yet:

1. **Declared rendering/performance profiles** — `game.yaml`'s
   `rendering.profile`/`performance_targets.target_fps` (schema-
   validated, not yet runtime-enforced — see
   `docs/game-systems/graphics-and-rendering.md`).
2. **Sector-based visibility culling** — bounds the number of active
   nodes regardless of world size (see
   `docs/game-systems/world-streaming.md`) — this is a genuinely real,
   working optimization technique, just not yet measured against a
   real frame budget.
3. **Real asset-size budgeting** — `rai game assets` (real filesystem
   inspection, see `crates/omni-cli/src/commands/game.rs::assets`)
   checks total asset directory size against `game.yaml`'s
   `assets.max_size_mb`, today.

## Dependencies

None beyond what's already described above.

## Configuration

```yaml
performance_targets:
  profile: balanced
  target_fps: 30
  device_class: mid-range
assets:
  max_size_mb: 50
```

## Implementation

`rai game assets`'s real budget check:

```rust
let total_mb = total_bytes as f64 / (1024.0 * 1024.0);
let over_budget = max_size_mb.is_some_and(|budget| total_mb > budget);
```

## Example

`rai game assets` run against `examples/open-world-android` (see
`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`'s evidence); no `max_size_mb` is
currently set on that example, so nothing is checked against a budget
yet in practice.

## Testing

`crates/omni-cli/tests/game_command.rs::game_assets_reports_real_file_count_and_size_for_the_example`
is a real, passing integration test for the asset-budget mechanism.
**No FPS/memory/thermal measurement has ever been performed** — there
is no built artifact to measure (see
`docs/game-development/mobile-optimization.md`).

## Limitations

- `performance_targets`/`rendering.profile` are declared but not yet
  enforced at runtime or export time.
- No actual profiling tool integration (no FPS counter overlay, no
  memory/draw-call reporting) exists in any example.
- `rai game assets`'s budget check is the one piece of this system
  that's genuinely real and measured today — everything else is
  declared intent.

## Troubleshooting

See [`docs/game-development/mobile-optimization.md`](../game-development/mobile-optimization.md).

## Real next step

Once a real build exists (post-Godot-install), add a real in-game FPS/
memory overlay (Godot's `Performance` singleton is the built-in,
real source for this — `Performance.get_monitor(Performance.TIME_FPS)`
etc.) and record actual numbers against the declared targets, rather
than leaving `performance_targets` purely aspirational.
