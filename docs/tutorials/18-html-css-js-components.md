# Tutorial 18: Working with HTML, CSS, and JavaScript components

**Status:** Implemented. `web-static`'s template renderer is deliberately
narrow — plain `{{field}}` substitution, no logic. This tutorial explains
exactly what it can and cannot do, so you don't expect React/Vue-style
behavior from it.

## Purpose and expected outcome

Understand how a `ui`-kind component's template works, what you can put in
it, what you can't, and how CSS/JS assets are handled separately from the
template.

## Prerequisites

- [Tutorial 17](17-creating-a-static-web-project.md) completed.

## The template mechanism

`crates/omni-web-adapter/src/template.rs` recognizes exactly one construct:
`{{identifier}}`. Per [ADR 0003](../decisions/0003-template-only-rendering.md):

- Every `{{identifier}}` **must** be a declared input (`interface.inputs`),
  a composed slot name (`composes`, see [Tutorial 19](19-reusable-components.md)),
  or an `on:<event>` reference for a declared event. An undeclared name is
  a build error (`E-WEB-TEMPLATE-RENDER`), never a silent blank.
- Every substituted **input** value is HTML-escaped automatically — you
  cannot inject raw HTML through an input, by design.
- There is **no** conditional logic (`{{#if}}`), no loop construct
  (`{{#each}}`), no include/partial mechanism beyond composition
  (Tutorial 19), and no way to execute a string as code. This is a
  deliberate, reviewed security boundary, not a missing feature on the
  roadmap — see the ADR for the full rationale (keeping the entire security
  argument for rendering to two sentences).

This means a component's template is standard HTML with a small set of
substitution points — you write real HTML, CSS classes, and `<script>`
tags exactly as you would in a static site; OmniForge does not parse or
restrict ordinary HTML outside of the `{{...}}` placeholders.

## Declaring inputs (`component.yaml`)

```yaml
interface:
  inputs:
    title:
      type: string        # string | boolean | number
      required: true
    message:
      type: string
      required: false
      default: "A default value"
```

`type` is schema-level metadata; the renderer substitutes the value as
text regardless of type (a `boolean`/`number` input is converted to its
string representation). `required: true` with no `default` means the
build fails (`E-WEB-MISSING-INPUT`) unless the target's entry file
(`root.inputs` or a composed slot's `inputs`) supplies a value.

## CSS and JavaScript: plain static assets, not compiled

CSS and JS are **not** part of the component template system at all — they
are plain files under the project's `public/` directory, declared in
`web/app.yaml`:

```yaml
public:
  css:
    - style.css
  js:
    - app.js
```

`web-static` copies each listed file verbatim into `dist/<target>/assets/`
— no bundling, no minification, no transpilation, no module resolution. A
`<script>` tag in your component's template referencing
`assets/app.js` works exactly like it would on a plain static site you
hand-wrote; OmniForge does not execute or understand JavaScript at all (it
only ships the browser the bytes). This is why `examples/hello-fullstack`'s
browser-side API client (`public/api-client.js`, see
[Tutorial 22](22-full-stack-project-and-api-contract.md)) is "real, genuine
browser-side JavaScript — OmniForge does not execute it; a real browser
does," per that example's own README.

## Common errors

| Code | Cause | Fix |
|---|---|---|
| `E-WEB-TEMPLATE-RENDER` | `{{something}}` isn't a declared input/slot/event. | Declare it, or fix the typo. |
| `E-WEB-ASSET-MISSING` | A listed CSS/JS file doesn't exist under `public/`. | Create it or remove it from `web/app.yaml`. |

## Related tutorials

- [Tutorial 17: Creating a static web project](17-creating-a-static-web-project.md)
- [Tutorial 19: Reusable components](19-reusable-components.md)
- [docs/component-specification.md](../component-specification.md), [ADR 0003](../decisions/0003-template-only-rendering.md)
