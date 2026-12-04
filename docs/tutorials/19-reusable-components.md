# Tutorial 19: Reusable components (composition, outputs, and events)

**Status:** Implemented, `web-static` only. Component composition
(`composes`), outputs, and events are real, tested features — but narrower
than a JS component framework's equivalent. Read the "What this is not"
section before assuming client-side-framework-style behavior.

## Purpose and expected outcome

Learn how to write a component once (e.g. a navbar) and embed its rendered
output inside another component, and how sibling components can pass a
computed value between each other.

## Prerequisites

- [Tutorial 18](18-html-css-js-components.md) completed.

## Composition: embedding one component inside another

A component's `component.yaml` may declare `composes`:

```yaml
name: ui.page
dependencies:
  - ui.navbar
composes:
  nav:                      # slot name -- usable as {{nav}} in this
                             # component's own template
    component: ui.navbar
    inputs:
      brand: "My Site"
```

Rules, enforced at component discovery time:

- `composes.<slot>.component` **must** also be listed in `dependencies` —
  composition reuses the resolver's existing dependency graph and cycle
  detection rather than a second mechanism
  (`E-COMPONENT-COMPOSE-UNDECLARED-DEPENDENCY` if you forget).
- A slot name can't collide with a declared input name
  (`E-COMPONENT-COMPOSE-NAME-CONFLICT`) — both share the same `{{name}}`
  placeholder namespace.
- `composes.<slot>.inputs` are **static values written in `component.yaml`**
  — not interpolated from the parent component's own inputs. There is no
  way today to pass a value the parent received down into a slot
  dynamically; see [ADR 0010](../decisions/0010-component-composition-via-slots.md)'s
  "Consequences" section.

`ui.page`'s template then uses `{{nav}}` exactly like a plain input, except
its value is `ui.navbar`'s real, recursively-rendered, already-escaped
HTML — not a scalar string.

**Try it**: `examples/navbar-demo` is a complete, buildable example.

```sh
cd examples/navbar-demo
rai check
rai build web
rai dev web
```

Open the printed URL and view source: there is exactly one `<nav>` element,
produced once by `ui.navbar`, embedded into `ui.page`'s output — not
duplicated markup.

## Outputs: a bounded relabeling, not a computed value

A component may declare `interface.outputs`:

```yaml
interface:
  inputs:
    label: { type: string, required: true }
  outputs:
    shown_label: { type: string, value: "{{label}}" }
```

`value` must be **exactly** one `{{input_name}}` placeholder naming one of
this component's own inputs — nothing else (no concatenation, no
computation). This is validated statically
(`E-COMPONENT-OUTPUT-INVALID-REFERENCE` for anything else).

## Sibling slot output references: real data flow, still zero code execution

A composed slot's `inputs` may reference a **sibling** slot's declared
output using `${slot.output}`:

```yaml
composes:
  badge:
    component: ui.badge
    inputs: { label: "Featured" }
  caption:
    component: ui.caption
    inputs: { text: "${badge.shown_label}" }
```

The renderer topologically orders sibling slots by these references before
rendering any of them, detects cycles among them
(`E-WEB-COMPOSE-OUTPUT-CYCLE`), and rejects a dangling reference
(`E-WEB-COMPOSE-OUTPUT-NOT-FOUND`).

**Try it**: `examples/component-contracts-demo` proves both outputs and
sibling references together — `ui.badge`'s `shown_label` output flows into
`ui.caption`'s `text` input, producing
`<p class="caption">Currently showing: Featured</p>` in the real built
`dist/web/index.html`.

## Events: a validated markup contract, not wired behavior

A component may declare `interface.events`:

```yaml
interface:
  events:
    click:
      description: "Fired when the button is activated."
      payload: {}
```

A template may then write `{{on:click}}`, which expands to a real
`data-omni-event="click"` HTML attribute. Using an undeclared event name
is caught by the same "undeclared placeholder" check as any other
`{{...}}` reference.

## What this is NOT

Read this carefully before assuming more than the real implementation does:

- **No JavaScript is generated and no listener is attached.** An event's
  `data-omni-event` attribute is markup only; wiring it to actual behavior
  is your own hand-written JS, outside OmniForge's scope — see
  [ADR 0018](../decisions/0018-component-outputs-and-events.md).
- **Outputs are not an expression language.** No arithmetic, no string
  concatenation — exactly one `{{input_name}}` relabeling.
- **`composes.<slot>.inputs` cannot read the parent's own inputs.** Only
  static values and sibling-output references are supported.
- **Only `web-static` implements any of this.** No other adapter reads
  `composes`/`outputs`/`events` today.

## Common errors

| Code | Cause |
|---|---|
| `E-COMPONENT-COMPOSE-UNDECLARED-DEPENDENCY` | A `composes` target isn't also in `dependencies`. |
| `E-COMPONENT-COMPOSE-NAME-CONFLICT` | A slot name collides with a declared input name. |
| `E-COMPONENT-OUTPUT-INVALID-REFERENCE` | An output's `value` isn't exactly one `{{input_name}}`. |
| `E-WEB-COMPOSE-OUTPUT-CYCLE` | Sibling slot output references form a cycle. |
| `E-WEB-COMPOSE-OUTPUT-NOT-FOUND` | A `${slot.output}` reference names a slot/output that doesn't exist. |

## Related tutorials

- [Tutorial 11: Component discovery, dependencies, and composition](11-component-discovery-dependencies-composition.md)
- [docs/decisions/0010](../decisions/0010-component-composition-via-slots.md), [docs/decisions/0018](../decisions/0018-component-outputs-and-events.md)
- `examples/navbar-demo`, `examples/component-contracts-demo`
