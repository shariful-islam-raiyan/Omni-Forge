# 05. Understanding the generated project structure

## Purpose and expected outcome

Walk through every file `rai create` scaffolds and understand what
each one is for, before you start editing any of them.

## Prerequisites

- [04. Creating your first project](04-creating-your-first-project.md)
  — have a `hello-world/` directory (or similar) ready to look at.

## The full layout

```
hello-world/
├── omni.yaml                 # the project manifest — see 06
├── omniforge.lock             # machine-readable version provenance — see 07
├── PROJECT_INFO.md            # human-readable rendering of the same provenance — see 07
├── README.md                  # a project-specific walkthrough (NOT OmniForge's own README)
├── LICENSE                    # MIT by default; replace freely
├── web/
│   └── app.yaml                # the "web" target's config: page title, root component, assets
├── lib/
│   └── components/
│       └── ui.home/
│           ├── component.yaml  # the component's contract: declared inputs
│           └── home.html.tmpl  # its web-static implementation
└── public/
    └── style.css                # a static asset, copied verbatim into dist/web/assets/
```

This builds and runs immediately — `rai check && rai build web && rai
dev web` — because it's a real, minimal, working application, not an
empty shell of configuration.

## Walking each piece

- **`omni.yaml`** — the single project manifest. Everything else in
  this file is reachable from here. See
  [06. Understanding omni.yaml](06-understanding-omni-yaml.md).
- **`omniforge.lock` / `PROJECT_INFO.md`** — written once, at creation
  time, recording exactly which OmniForge version created this
  project. See
  [07. omniforge.lock and PROJECT_INFO.md](07-omniforge-lock-and-project-info.md).
- **`web/app.yaml`** — the `web` target's own manifest (schema
  `omniforge.dev/webapp/v1`): page `title`, which component is the
  page's `root`, what inputs to pass it, which `public/` assets to
  copy in, and an optional `seo:` block. For the generated project,
  this looks like:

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

- **`lib/components/ui.home/component.yaml`** — the one component this
  project ships. Declares its `kind` (`ui`), a typed `interface`
  (inputs, some required, some with defaults), and which adapter
  implements it for the `web` target:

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

  See [10. Components and component specifications](10-components-and-component-specifications.md)
  for the full component model.

- **`lib/components/ui.home/home.html.tmpl`** — the actual template
  `web-static` renders. `{{title}}`/`{{message}}` are substituted from
  the component's resolved inputs, HTML-escaped:

  ```html
  <main class="home">
    <h1>{{title}}</h1>
    <p>{{message}}</p>
    <footer>Built with OmniForge &mdash; one project spec, multiple targets.</footer>
  </main>
  ```

- **`public/style.css`** — a plain static asset, copied verbatim into
  `dist/web/assets/` on build. Anything you put under `public/` and
  reference from `web/app.yaml`'s `public:` section is copied the same
  way.
- **`README.md`** — a project-specific walkthrough generated for *this*
  project, distinct from OmniForge's own repository README.
- **`LICENSE`** — MIT by default. This license is this project's own,
  independent of OmniForge's own license, and yours to change freely.

## Common errors

- **`E-WEB-MISSING-INPUT`**: a component's required input (like
  `ui.home`'s `title`) has no value from `web/app.yaml` and no
  default. Add it under `root.inputs`.
- **`E-WEB-ASSET-MISSING`**: a file listed under `web/app.yaml`'s
  `public:` section doesn't actually exist under `public/`.
- **`E-WEB-TEMPLATE-RENDER`**: the template references `{{something}}`
  that isn't declared in `interface.inputs`. Either declare it or fix
  the typo.

See [docs/troubleshooting.md](../troubleshooting.md) for the complete
error-code table.

## Where to go next

- [06. Understanding omni.yaml](06-understanding-omni-yaml.md)
- [10. Components and component specifications](10-components-and-component-specifications.md)

## Support status

**Verified.** This exact layout is what `rai create` produces today —
confirmed directly against `templates/basic/` (the embedded template
source) and `examples/hello-web/` (a hand-written project with the
identical shape, used in this project's own test suite).
