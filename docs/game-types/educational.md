# Educational

**Engine recommendation**: **Godot** — GDScript's approachable syntax
makes it a reasonable choice even for a team including non-expert
programmers (teachers, instructional designers), and its real Android
export path matters for classroom/tablet deployment.

## What this genre is

Games designed primarily to teach a concept or skill, where
measurable learning outcomes matter as much as (or more than)
entertainment value — mechanics are usually simple by design, in
service of clarity rather than challenge.

## Core systems needed

| System | Notes |
|---|---|
| Content/question data | Usually data-driven (a list of questions, concepts, or levels) rather than hand-scripted per level — not implemented anywhere here, but Godot's `Resource` system is a real, natural fit |
| Progress tracking | Often needs to report *what was learned*, not just score/completion — a genuinely different save-data shape from every other genre here |
| Feedback systems | Clear right/wrong feedback, hints — simple UI, usually simpler than `2d-rpg.md`'s needs |
| Accessibility | Larger text, simpler controls, often younger or more varied-ability users than other genres — a real design constraint to take seriously |

## Assets needed

Usually simple, clear, friendly art direction; often needs fewer
assets than other genres since clarity matters more than visual
complexity.

## Mobile considerations

Classroom/tablet deployment is common for this genre — test on
whatever device class the target classroom actually has (often older,
shared devices), not just a high-end phone.

## Performance considerations

Rarely demanding — the `low` rendering profile is almost always
sufficient, freeing engineering effort for content/UX instead.

## Testing

Beyond the usual technical testing, educational games benefit from
real testing with the actual target audience (age-appropriate
usability) — outside what any CI/automated test can verify.

## Build / Export

Same `rai game *` pipeline as every other genre.

## What OmniForge supports today / what's missing

Supported: the generic pipeline. Missing: any actual educational
content system — no data-driven question/content model exists in this
repository yet.

## Roadmap

1. Define the learning objective and how it's measured *before*
building any game content. 2. Build a data-driven content model
(don't hand-script each lesson/level). 3. Simple, accessible UI.
4. Real testing with representative target-audience users.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-educational-game }
engine: { name: godot, version: "4.7" }
game_type: 2d
target_platforms: [android]
main_scene: world/main.tscn
rendering:
  profile: low
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
