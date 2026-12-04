# Tutorial 17: Creating a static web project

**Status of what you're building:** Implemented and tested. The `web-static`
adapter is the only web adapter OmniForge has; it renders one static HTML
page per `web` target, with copied CSS/JS/assets. There is no routing, no
client-side framework, and no server-side rendering — see
[Tutorial 09](09-omniforge-architecture.md) and
[docs/COMPARISON.md](../COMPARISON.md) for how this compares to a real
frontend framework.

## Purpose and expected outcome

By the end of this tutorial you will have a working OmniForge project with
one `web` target, understand the three files that make it up
(`web/app.yaml`, a component's `component.yaml` + template, and
`public/style.css`), and have built and served it with `rai`.

## Prerequisites

- A working `rai` installation (see
  [Tutorial 03](03-installing-and-verifying-the-cli.md)).
- No other toolchain is required — `web-static` runs in-process, inside the
  `rai` binary itself. No Python, Node, or any other interpreter is needed
  for this specific target.

## Walkthrough using `examples/hello-web`

This repository ships a complete, minimal example rather than asking you to
type every file from scratch. Open it:

```sh
cd examples/hello-web
```

### `omni.yaml` — the project manifest

Declares one enabled target, `web`, using the `web-static` adapter (see
[Tutorial 06](06-understanding-omni-yaml.md) for the full shape).

### `web/app.yaml` — the target's entry file

```yaml
schema: omniforge.dev/webapp/v1

title: "Hello, OmniForge"

root:
  component: ui.home
  inputs:
    title: "Hello, OmniForge!"

public:
  css:
    - style.css

seo:
  description: "A minimal, real static site built by OmniForge's web-static adapter."
  site_url: "https://example.com"
```

- `root.component` names the one component that renders this page's
  content (`ui.home`).
- `root.inputs` supplies values for that component's declared inputs —
  here, just `title`. Any input the component declares as `required` and
  has no default **must** appear here, or the build fails with
  `E-WEB-MISSING-INPUT`.
- `public.css` lists real files under `public/` to copy into the build
  output's `assets/` directory. A listed file that doesn't exist fails with
  `E-WEB-ASSET-MISSING`.
- `seo` is optional — see [Tutorial 21](21-seo-support.md) for what it
  controls.

### The component: `lib/components/ui.home/`

`component.yaml` declares the component's inputs:

```yaml
schema: omniforge.dev/component/v1
name: ui.home
version: 1.0.0
kind: ui
interface:
  inputs:
    title:
      type: string
      required: true
    message:
      type: string
      required: false
      default: "This page was rendered by the OmniForge web-static adapter from a validated component template."
implementations:
  web:
    adapter: web-static
    source: ./home.html.tmpl
```

`home.html.tmpl` is the actual template:

```html
<main class="home">
  <h1>{{title}}</h1>
  <p>{{message}}</p>
  <footer>Built with OmniForge &mdash; one project spec, multiple targets.</footer>
</main>
```

Every `{{name}}` must be a declared input (or, for a composed component, a
declared slot — see [Tutorial 19](19-reusable-components.md)). An
undeclared placeholder fails the build with `E-WEB-TEMPLATE-RENDER`, and
every substituted value is HTML-escaped automatically — see
[Tutorial 10](10-components-and-component-specifications.md) and
[ADR 0003](../decisions/0003-template-only-rendering.md) for why this is
deliberately not a full templating language (no conditionals, no loops, no
script execution).

## Building and serving it

```sh
rai check        # validates the project without writing dist/
rai build web     # writes dist/web/
rai dev web       # serves dist/web/ on an auto-picked port
```

**Expected result**: `rai dev web` prints a line like
`READY web http://127.0.0.1:<port>`. Opening that URL in a browser shows an
`<h1>` with the configured title, a `<p>` with the component's default
message, and `public/style.css` applied. Press Ctrl-C to stop.

`rai clean` removes `dist/` (never the cache under `.omniforge/` — see
[Tutorial 15](15-build-caching-and-reproducible-builds.md)).

## Common errors

| Code | Cause | Fix |
|---|---|---|
| `E-WEB-MISSING-INPUT` | A required input (e.g. `title`) has no value in `root.inputs` and no default. | Add it under `web/app.yaml`'s `root.inputs`. |
| `E-WEB-ASSET-MISSING` | A file listed in `public.css`/`public.js` doesn't exist. | Create the file or remove it from the list. |
| `E-WEB-TEMPLATE-RENDER` | The template uses `{{something}}` that isn't a declared input. | Declare it in `interface.inputs`, or fix the typo. |

Full table: [docs/troubleshooting.md](../troubleshooting.md).

## Related tutorials

- [Tutorial 06: Understanding omni.yaml](06-understanding-omni-yaml.md)
- [Tutorial 10: Components and component specifications](10-components-and-component-specifications.md)
- [Tutorial 18: HTML, CSS, and JavaScript components](18-html-css-js-components.md)
- [Tutorial 20: Building and serving a web project](20-building-and-serving-a-web-project.md)
- [docs/project-format.md](../project-format.md), [docs/component-specification.md](../component-specification.md)
