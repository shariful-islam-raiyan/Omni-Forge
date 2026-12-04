# Learning paths

Six goal-oriented reading orders through the 40 tutorials in
[README.md](README.md). Each path lists only the tutorials relevant to
that goal, in the order they should be read — skipping a path's list
entirely and reading all 40 in numeric order also works, this is just a
shortcut for someone with a specific destination in mind.

## Beginner path (never used OmniForge before)

1. [01 — Introduction to OmniForge and RAI](01-introduction.md)
2. [02 — Installation and environment requirements](02-installation-and-requirements.md)
3. [03 — Installing and verifying the RAI CLI](03-installing-and-verifying-the-cli.md)
4. [04 — Creating your first project](04-creating-your-first-project.md)
5. [05 — Understanding the generated project structure](05-generated-project-structure.md)
6. [06 — Understanding `omni.yaml`](06-understanding-omni-yaml.md)
7. [08 — Building and running your first project](08-building-and-running-your-first-project.md)
8. [09 — Understanding the OmniForge architecture](09-omniforge-architecture.md)

Stop here and build something real with the web path below before
going further — the remaining core-concept tutorials (10–16) make more
sense once you've seen one real build.

## Web developer path

1. Beginner path above (01–09), if not already done
2. [10 — Components and component specifications](10-components-and-component-specifications.md)
3. [17 — Creating a static web project](17-creating-a-static-web-project.md)
4. [18 — Working with HTML, CSS, and JavaScript components](18-html-css-js-components.md)
5. [11 — Component discovery, dependencies, and composition](11-component-discovery-dependencies-composition.md)
6. [19 — Working with reusable components](19-reusable-components.md)
7. [20 — Building and serving a web project](20-building-and-serving-a-web-project.md)
8. [21 — Understanding SEO support](21-seo-support.md)
9. [22 — Creating a full-stack project and API contract](22-full-stack-project-and-api-contract.md) (bridges into the backend path below)

## Backend developer path

1. Beginner path above (01–09), if not already done
2. [12 — Language and platform adapters](12-language-and-platform-adapters.md)
3. [13 — Understanding adapter capabilities](13-adapter-capabilities.md)
4. [23 — Understanding backend integration](23-understanding-backend-integration.md)
5. Pick the adapter matching your language:
   [24 — Python](24-the-python-adapter.md),
   [25 — Node.js/JavaScript](25-nodejs-and-javascript-integration.md),
   [26 — TypeScript](26-typescript-integration.md), or
   [27 — Go/Rust/Java](27-go-and-other-language-adapters.md)
6. [22 — Creating a full-stack project and API contract](22-full-stack-project-and-api-contract.md)
7. [14 — Understanding the build pipeline](14-the-build-pipeline.md)
8. [15 — Build caching and reproducible builds](15-build-caching-and-reproducible-builds.md)

## Mobile and desktop developer path

1. Beginner path above (01–09), if not already done
2. [12 — Language and platform adapters](12-language-and-platform-adapters.md)
3. [28 — Understanding the Android development workflow](28-the-android-development-workflow.md)
4. [29 — Building and validating Android projects](29-building-and-validating-android-projects.md)
5. [30 — Understanding desktop targets and their current support](30-desktop-targets-and-current-support.md)
6. [31 — Understanding platform-specific project configuration](31-platform-specific-project-configuration.md)

Read 29 and 30's support-status notes carefully — Android's real
adapter is narrow (one `Activity`/one `TextView`, no release signing)
and desktop coverage outside Windows does not exist yet. These
tutorials say exactly what is and isn't real; see also
[COMPARISON.md's native-platform section](../COMPARISON.md#native-platform-development-android-javakotlin--gradle-ios-swiftxcode).

## Game developer path

1. Beginner path above (01–09), if not already done
2. [32 — Understanding OmniForge game development architecture](32-game-development-architecture.md)
3. [34 — Using the Bevy adapter](34-the-bevy-adapter.md) — read this one first among the four engine tutorials: it's the only engine verified end to end (a real `cargo build` producing a real, launched `.exe`) in this project's own reference environment, so it's the best one to actually try yourself without installing anything new.
4. [33 — Using the Godot adapter](33-the-godot-adapter.md)
5. [35 — Using the Unity adapter](35-the-unity-adapter.md)
6. [36 — Using the Unreal adapter](36-the-unreal-adapter.md)

Godot, Unity, and Unreal's tutorials describe real, tested adapter code
whose build-affecting operations are currently **Blocked** on a missing
real engine install in this project's reference environment — not
fictional features. If you have Godot/Unity/Unreal installed locally,
`rai game doctor`/`rai game engines` tell you what actually works on
*your* machine.

## Contributor path

1. Beginner path above (01–09), if not already done
2. [37 — Creating a custom adapter](37-creating-a-custom-adapter.md)
3. [38 — Writing tests for an adapter or feature](38-writing-tests-for-an-adapter-or-feature.md)
4. [39 — Debugging, troubleshooting, and CI workflows](39-debugging-troubleshooting-and-ci.md)
5. [40 — Extending OmniForge and contributing a new capability](40-extending-and-contributing.md)
6. Continue into the full developer handbook: [../DEVELOPER_GUIDE.md](../DEVELOPER_GUIDE.md),
   [../DEVELOPMENT_SETUP.md](../DEVELOPMENT_SETUP.md),
   [../ADDING_AN_ADAPTER.md](../ADDING_AN_ADAPTER.md), and the rest of
   the `ADDING_A_*.md` guides relevant to what you're building.
