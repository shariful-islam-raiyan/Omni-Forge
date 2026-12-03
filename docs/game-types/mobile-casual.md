# Mobile casual

**Engine recommendation**: **Godot** — lightweight, exports cleanly to
Android (the real, working `rai game build android` path, pending a
local Godot install), and well-suited to simple 2D/light-3D casual
mechanics without the overhead heavier genres need.

## What this genre is

Short-session, simple-mechanic games designed around mobile's actual
constraints: touch-first input, short play sessions, low battery/
thermal budget, broad device compatibility (not just high-end phones).

## Core systems needed

| System | Notes |
|---|---|
| Touch input | Simple tap/swipe/drag — much simpler than the dual-joystick/drag-look pattern in `examples/open-world-android`; most casual games need less input surface, not more |
| Session/progression | Short levels, often with a meta-progression layer (stars, currency) — not implemented anywhere here |
| Ads/monetization (if applicable) | Entirely outside OmniForge's scope — a real SDK integration (ad network, IAP) is project-specific, no built-in support |
| Minimal UI | Simple menus, not the heavy UI of `2d-rpg.md`/`strategy.md` |

## Assets needed

Usually lightweight — simple sprites/icons, short SFX/music loops.
Small asset budgets are a genre feature, not a limitation — see
`docs/game-development/assets.md`'s `max_size_mb` budget field, which
matters most for exactly this genre (users expect a small download).

## Mobile-specific considerations (this genre's entire point)

- **Broad device compatibility** matters more here than in any other
  genre — casual games are played on low-end phones more than any
  other category. Target the `low` rendering profile as the *default*,
  not an afterthought.
- Battery/thermal budget matters because sessions may be long/repeated
  throughout a day, even if each session is short.
- Small download size (APK/AAB size) directly affects install
  conversion — budget assets explicitly (`rai game assets` reports
  real file-size totals against a configured budget today).

## Performance considerations

This is the genre where "it must run acceptably on a 3-year-old
budget phone" is a real requirement, not a nice-to-have — the
opposite performance posture from `horror.md`'s "high-end visuals are
part of the point."

## Testing / Build / Export

Same `rai game *` pipeline; `rai game assets` (real file-count/size
inspection against `game.yaml`'s `assets.max_size_mb`) is especially
relevant for this genre.

## What OmniForge supports today / what's missing

Supported: the `low` rendering profile concept, the real asset-budget
check. Missing: any actual casual-game content/mechanic — this
repository's only real content example (`open-world-android`) is
deliberately the opposite of casual (longer-session, 3D, higher
device requirements).

## Roadmap

1. Pick one simple, provably-fun mechanic before building anything
else. 2. Target `low` rendering profile from day one. 3. Keep the
asset budget explicit and checked (`rai game assets`) throughout
development, not just at the end.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-casual-game }
engine: { name: godot, version: "4.7" }
game_type: 2d
target_platforms: [android]
main_scene: world/main.tscn
rendering:
  profile: low
assets:
  directory: assets
  max_size_mb: 50
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game assets`, `rai game
build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
