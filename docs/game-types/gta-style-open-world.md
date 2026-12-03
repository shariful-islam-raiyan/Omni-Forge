# Building a GTA-inspired 3D open-world game

This is the deepest, most detailed genre guide in this library, because
it's this project's own stated end goal. **It describes how to build an
original, GTA-*inspired* game — never GTA itself.** Do not copy GTA's
characters, maps, missions, branding, music, or any extracted assets.
Everything referenced here (`examples/open-world-android`) is original.

**Read this first, honestly**: a GTA-scale game is a multi-year,
multi-person commercial undertaking. OmniForge does not and cannot
automate that away. What this guide — and the real vertical slice it's
written against — actually delivers is the *foundation*: a staged
roadmap, a real (if small) implementation of stage 1-ish content, and
the orchestration (`rai game *`) to build, validate, and eventually
export it. See the Status column throughout; it is not decoration.

## Recommended engine, and why

**Godot**, for the reasons in
[`docs/decisions/0020-game-engine-selection.md`](../decisions/0020-game-engine-selection.md):
real headless CLI automation, no Android NDK needed for a default
export, MIT license, and (the determining factor on this project's own
machine) actually installable without an account or a 30-100GB
download. Unreal's World Partition/Nanite/Lumen are genuinely better
suited to a *GTA-scale* world specifically — if a real Unreal
installation becomes available, re-read that ADR; the architecture
below does not assume Godot exclusively, since every system is
described in terms any 3D engine's physics/scene-graph primitives can
implement.

## A. World and environment

| Sub-system | Status | Where |
|---|---|---|
| Streets/intersections, buildings, sidewalks, collision | **Implemented**, run-verification Blocked | `examples/open-world-android/game/world/city_district.gd` — procedural 7×7 grid |
| Terrain, parks, bridges, water, weather, day/night | Planned | See `docs/game-systems/weather-system.md`/`day-night-cycle.md` |
| World streaming / sector loading | **Implemented** (visibility-based, not full add/remove) | `docs/game-systems/world-streaming.md`, `docs/game-types/open-world.md` |
| LOD / occlusion culling / draw-call optimization | Planned | Godot's real `VisibilityRange`/`OccluderInstance3D` — not yet used (every mesh here is a cheap primitive) |

**Build order recommendation**: ground plane → road/sidewalk grid →
buildings with real collision → sector-visibility culling (so the
*pattern* exists before the world gets big enough to need it for real)
→ spawn points → interiors (none yet) → terrain/water (none yet). This
is the order `city_district.gd` was actually built in.

## B. Player systems

| Sub-system | Status | Where |
|---|---|---|
| Third-person walk/run/jump, camera (drag-look), interact | **Implemented**, run-verification Blocked | `player/player.gd`, see `docs/game-systems/player-controller.md` + `camera-system.md` |
| Crouch, climb, swim, combat, health, stamina, animation state machine | Planned | Real next steps, not implemented |

## C. Vehicle systems

| Sub-system | Status | Where |
|---|---|---|
| One car, real `VehicleBody3D` wheel physics, steer/accelerate/brake, enter/exit, vehicle camera | **Implemented**, run-verification Blocked | `vehicle/vehicle.gd`, `docs/game-systems/vehicle-system.md` |
| Motorcycles, trucks, boats, aircraft, damage, gear systems, vehicle traffic, mobile driving UI buttons | Planned | Mobile throttle/brake buttons for the one vehicle *are* implemented in `ui/mobile_hud.gd`; multiple vehicle types/traffic are not |

## D. NPC and AI systems

| Sub-system | Status | Where |
|---|---|---|
| Pedestrians (waypoint loops) | **Implemented**, run-verification Blocked | `npc/npc.gd`, `docs/game-systems/npc-ai.md` |
| Schedules, real pathfinding/navmesh, dialogue, combat AI, police AI, traffic AI, population budgets | Planned | `npc_population_cap`/`traffic_vehicle_cap` are declared in `game.yaml` and reserved for this |

## E. Gameplay systems

| Sub-system | Status | Where |
|---|---|---|
| One mission ("Package Run": pickup → drop-off, timer, objective text, completion/failure signals) | **Implemented**, run-verification Blocked | `mission/mission_manager.gd`, `docs/game-systems/mission-system.md` |
| Checkpoints | **Implemented** (as the mission's two trigger `Area3D`s) | Same file |
| Save/load (player position + mission state + timestamp, JSON) | **Implemented**, run-verification Blocked | `autoload/save_system.gd`, `docs/game-systems/save-load.md` |
| Side missions, activities, wanted level, police pursuit, inventory, weapons, shops, economy, progression, customization, minimap/GPS, achievements | Planned | None implemented; see `docs/game-systems/wanted-system.md`/`inventory-system.md`/`combat-system.md` for the design-level guidance that exists ahead of code |

## F. Mobile Android requirements

| Sub-system | Status | Where |
|---|---|---|
| Touch UI: virtual joystick, drag-look, interact/jump buttons, vehicle throttle/brake buttons, objective HUD | **Implemented**, run-verification Blocked | `ui/mobile_hud.gd`, `docs/game-systems/mobile-controls.md` |
| Android lifecycle (pause/resume), battery/thermal awareness, resolution scaling, frame-rate management | Planned | Godot handles basic lifecycle natively; no explicit tuning done yet |
| Asset compression, texture streaming, shader optimization | Not applicable yet | No imported textures/shaders exist — every visual is a primitive mesh, see `docs/game-development/assets.md` |
| APK/AAB export, device compatibility | **Implemented, execution Blocked** | `rai game build android` — real code, no Godot installed to run it; see `docs/game-types/android-export.md`-equivalent coverage in `docs/game-development/android-export.md` |

## G. Graphics quality

**No PC/console-level graphics are promised on every Android device —
or on any device, in this vertical slice.** Every shape today is a flat-
colored primitive mesh (see `docs/game-development/assets.md` for why:
zero external assets, so zero licensing risk). PBR materials, dynamic
shadows beyond one directional light, reflections, GI, volumetrics,
particles, and post-processing are all **Planned**, not implemented.

Quality presets exist as real, declared configuration
(`game.yaml`'s `rendering.profile: low|balanced|high`), but **nothing
is measured against hardware yet** — see
`docs/game-development/mobile-optimization.md`. Define what "Ultra"
would even mean (full PBR + dynamic GI + volumetrics) only once "Low"
and "Balanced" have been run on a real device.

## H. World streaming and large-world architecture

Covered in depth in
[`docs/game-development/open-world-architecture.md`](../game-development/open-world-architecture.md)
and [`docs/game-systems/world-streaming.md`](../game-systems/world-streaming.md).
Summary: a real (if simple) sector-visibility culling pattern exists
today, sized to match `game.yaml`'s own declared `max_active_sectors`;
true background-loading streaming, asset memory budgets beyond the
implicit "everything is cheap primitives" budget, and NPC/traffic
population budgets beyond the declared caps are real, designed, **not
implemented** next steps.

## I. GTA-style development roadmap

| Stage | Status | Dependencies | Output | How to test | Completion criteria |
|---|---|---|---|---|---|
| 1. Playable prototype | **Implemented**, run-verification Blocked | Godot installed | A window opens, player visible | `rai game dev` → the real Godot editor opens | Editor opens without error (not yet confirmed on this machine) |
| 2. Player and camera | **Implemented**, run-verification Blocked | Stage 1 | Walk/run/jump/look works | Move the player in-editor | Movement feels correct, no camera clipping |
| 3. Vehicle driving | **Implemented**, run-verification Blocked | Stage 2 | Enter/drive/exit the car | Drive a lap around the district | Steering/accel/brake all respond |
| 4. Small city district | **Implemented**, run-verification Blocked | Stage 1 | The 7×7 grid exists | Walk/drive the whole district | No collision holes, sector culling doesn't pop visibly |
| 5. NPCs and traffic | **Partial** (pedestrians only, no vehicle traffic) | Stage 4 | 6 NPCs walk loops | Watch them for a full loop | No NPCs falling through the world |
| 6. Mission system | **Implemented**, run-verification Blocked | Stages 2-4 | "Package Run" completable | Trigger both checkpoints | Mission completes, save file written |
| 7. Combat and wanted system | Not started | Stage 2 | — | — | — |
| 8. Larger world | Not started | Stage 4 | — | — | — |
| 9. Interior locations | Not started | Stage 4 | — | — | — |
| 10. Advanced graphics | Not started | Stage 1 + real hardware profiling | — | — | — |
| 11. Android optimization | Not started | Stage 10 + a real device | — | — | — |
| 12. Android release preparation | Not started | Stage 11 | — | — | — |

**This game is at the end of Stage 6, pending run-verification against
a real Godot install — it is not a finished game, and no stage past 6
has been started.** Re-read this table after installing Godot and
running `rai game build android` for the first time; several rows will
change from "Blocked" to something more specific (likely "Implemented,
Built successfully" if the export works, or a new, real bug to fix if
it doesn't).

## Original-content checklist (do this for every new asset/mission/name)

- No GTA character names, vehicle names, radio stations, mission
  titles, or city/district names.
- No ripped/extracted textures, models, or audio from any commercial
  game.
- Record every asset's real source and license in
  `game/assets/LICENSES.md` the moment it's added — not after.

## See also

- [`docs/game-types/open-world.md`](open-world.md) — the non-GTA-specific
  open-world genre guide this one specializes.
- [`docs/game-types/racing.md`](racing.md),
  [`docs/game-types/vehicle-simulation.md`](vehicle-simulation.md) —
  if vehicle handling depth matters more than the open world around it.
- `examples/open-world-android/README.md` — the example this whole
  guide is written against.
