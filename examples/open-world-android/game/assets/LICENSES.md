# Asset sources and licenses

**This vertical slice uses no external/downloaded assets at all.**

Every visual in this example -- the ground plane, road tiles,
sidewalks, buildings, the player capsule, the vehicle body and wheels,
the NPC capsules, and the mission checkpoint markers -- is a Godot
built-in primitive mesh (`BoxMesh`, `CylinderMesh`, `CapsuleMesh`) with
a flat `StandardMaterial3D` color, generated procedurally by this
project's own scripts (see `world/city_district.gd`, `player/player.gd`,
`vehicle/vehicle.gd`, `npc/npc.gd`).

This was a deliberate choice, not an oversight:

- It needs no external asset download, so there is nothing whose
  source, integrity, or license needs verifying for this milestone.
- It guarantees, trivially and by construction, that nothing here is a
  copyrighted GTA (or any other) character, map, texture, or model.
- The one real cost is appearance: this looks like placeholder
  geometry, not production art, because it is placeholder geometry.

`icon.svg` (the project icon) was authored directly for this project as
a simple vector shape; it is original and license-free to use/modify
within this repository.

## If/when richer original art is added later

Any future asset (3D models, textures, audio) added to this project
must:
- be either authored originally for this project, or sourced from a
  license explicitly compatible with this repository's MIT license
  (e.g. CC0, or a license allowing redistribution);
- have its source URL and exact license recorded in this file, per
  asset;
- never be a GTA (or other commercial game's) extracted/ripped asset.

No asset has been added under this section yet.
