# OmniForge tutorials

40 tutorials, organized into seven groups, each building on the ones
before it. Every tutorial states its own prerequisites and support
status up front — some real capabilities in this project (most of the
game-engine and desktop adapters) are implemented but currently
**Blocked** on a missing real toolchain install in this project's own
reference development environment, and each relevant tutorial says so
plainly rather than implying more than actually runs.

If you want a guided order tailored to a specific goal (web, backend,
mobile, game development, or contributing) rather than reading all 40
front to back, see [LEARNING_PATHS.md](LEARNING_PATHS.md).

For the narrative "why does this exist" framing, see
[why-omniforge.md](../why-omniforge.md), [COMPARISON.md](../COMPARISON.md),
and [WHEN_TO_USE_OMNIFORGE.md](../WHEN_TO_USE_OMNIFORGE.md) — those
documents are not tutorials, they're decision-making reference.

## A. Getting started

1. [Introduction to OmniForge and RAI](01-introduction.md)
2. [Installation and environment requirements](02-installation-and-requirements.md)
3. [Installing and verifying the RAI CLI](03-installing-and-verifying-the-cli.md)
4. [Creating your first project](04-creating-your-first-project.md)
5. [Understanding the generated project structure](05-generated-project-structure.md)
6. [Understanding `omni.yaml`](06-understanding-omni-yaml.md)
7. [Understanding `omniforge.lock` and `PROJECT_INFO.md`](07-omniforge-lock-and-project-info.md)
8. [Building and running your first project](08-building-and-running-your-first-project.md)

## B. Core concepts

9. [Understanding the OmniForge architecture](09-omniforge-architecture.md)
10. [Components and component specifications](10-components-and-component-specifications.md)
11. [Component discovery, dependencies, and composition](11-component-discovery-dependencies-composition.md)
12. [Language and platform adapters](12-language-and-platform-adapters.md)
13. [Understanding adapter capabilities](13-adapter-capabilities.md)
14. [Understanding the build pipeline](14-the-build-pipeline.md)
15. [Build caching and reproducible builds](15-build-caching-and-reproducible-builds.md)
16. [Project validation and diagnostics](16-project-validation-and-diagnostics.md)

## C. Web development

17. [Creating a static web project](17-creating-a-static-web-project.md)
18. [Working with HTML, CSS, and JavaScript components](18-html-css-js-components.md)
19. [Working with reusable components](19-reusable-components.md)
20. [Building and serving a web project](20-building-and-serving-a-web-project.md)
21. [Understanding SEO support](21-seo-support.md)
22. [Creating a full-stack project and API contract](22-full-stack-project-and-api-contract.md)

## D. Backend and programming languages

23. [Understanding backend integration](23-understanding-backend-integration.md)
24. [Working with the Python adapter](24-the-python-adapter.md)
25. [Working with Node.js and JavaScript integration](25-nodejs-and-javascript-integration.md)
26. [Working with TypeScript integration](26-typescript-integration.md)
27. [Understanding Go and other language adapter integrations](27-go-and-other-language-adapters.md)

## E. Mobile and desktop

28. [Understanding the Android development workflow](28-the-android-development-workflow.md)
29. [Building and validating Android projects](29-building-and-validating-android-projects.md)
30. [Understanding desktop targets and their current support](30-desktop-targets-and-current-support.md)
31. [Understanding platform-specific project configuration](31-platform-specific-project-configuration.md)

## F. Game development

32. [Understanding OmniForge game development architecture](32-game-development-architecture.md)
33. [Using the Godot adapter](33-the-godot-adapter.md)
34. [Using the Bevy adapter](34-the-bevy-adapter.md)
35. [Using the Unity adapter](35-the-unity-adapter.md)
36. [Using the Unreal adapter](36-the-unreal-adapter.md)

## G. Advanced development

37. [Creating a custom adapter](37-creating-a-custom-adapter.md)
38. [Writing tests for an adapter or feature](38-writing-tests-for-an-adapter-or-feature.md)
39. [Debugging, troubleshooting, and CI workflows](39-debugging-troubleshooting-and-ci.md)
40. [Extending OmniForge and contributing a new capability](40-extending-and-contributing.md)

## What these tutorials are not

They are not a substitute for the authoritative reference documents —
each tutorial links out to the relevant one (`docs/cli-reference.md`,
`docs/architecture.md`, a specific ADR, a specific `specs/*.schema.json`)
rather than re-explaining it in full. If a tutorial and a reference
document ever disagree, the reference document (and, above that, the
real source code and its tests) wins — see
`OMNIFORGE_REPOSITORY_AUDIT.md`'s framing of implemented vs. documented.

## Verifying a tutorial still matches reality

Every command shown across this tutorial library was checked against
`docs/cli-reference.md` and the real CLI at the time of writing. If
you find one that's drifted (a renamed flag, a changed file path), that
is a real documentation bug — see
[docs/ISSUE_REPORTING.md](../ISSUE_REPORTING.md) for how to report it,
or [docs/FIRST_CONTRIBUTION.md](../FIRST_CONTRIBUTION.md) for how to fix
it yourself as a first contribution.
