# 04. Creating your first project

## Purpose and expected outcome

Scaffold a new, real OmniForge project with `rai create`, and
understand exactly what the command does and does not do.

## Prerequisites

- [03. Installing and verifying the RAI CLI](03-installing-and-verifying-the-cli.md)
  completed — `rai --version` works.

## The command

```sh
rai create hello-world
```

`<name>` must be lowercase letters/digits/hyphens, starting with a
letter (e.g. `hello-world`, `my-app2`) — this is enforced, not a style
suggestion. `rai create` refuses to touch an existing, non-empty
directory (`E-CREATE-DIR-NOT-EMPTY`); it never deletes or overwrites
anything that's already there.

Optionally, set your own project's author:

```sh
rai create hello-world --author "Jane Dev"
```

`--author` sets **this project's own** author
(`omni.yaml`'s `metadata.author`, and the `project_author` field in
`omniforge.lock`). It has no effect on OmniForge's own
framework-creator attribution (`project.framework.creator`), which
always credits Shariful Islam Raiyan regardless of this flag — see
[07. omniforge.lock and PROJECT_INFO.md](07-omniforge-lock-and-project-info.md)
for why these two attributions are kept deliberately separate.

## Expected result

A new directory `hello-world/` containing:

```
hello-world/
├── omni.yaml
├── omniforge.lock
├── PROJECT_INFO.md
├── README.md
├── LICENSE
├── web/app.yaml
├── lib/components/ui.home/component.yaml
├── lib/components/ui.home/home.html.tmpl
└── public/style.css
```

This is a real, working `web` target, not an empty shell — see
[05. Generated project structure](05-generated-project-structure.md)
for a guided walk through every one of these files.

Today's template **only scaffolds a `web` target**. There is no `rai
create --target backend` or similar yet; adding a second target is a
manual step covered in later tutorials (see
[22. Full-stack project and API contract](22-full-stack-project-and-api-contract.md)).

## Common errors

- **`E-CREATE-DIR-NOT-EMPTY`**: pick a different name, or empty the
  existing directory yourself first — `rai create` never deletes
  existing files for you.
- **Invalid name rejected (exit 1)**: the name doesn't match
  `^[a-z][a-z0-9-]*$` — rename it (e.g. `HelloWorld` → `hello-world`).

## Where to go next

- [05. Generated project structure](05-generated-project-structure.md)
- [08. Building and running your first project](08-building-and-running-your-first-project.md)
  if you want to skip straight to `rai build`/`rai dev`.

## Support status

**Verified.** `rai create` is one of the most heavily tested commands
in the project (`crates/omni-cli/tests/cli.rs`, including a dedicated
`--author` propagation test and a full create→check→build→clean round
trip). See [docs/cli-reference.md](../cli-reference.md#rai-create-name---author-name).
