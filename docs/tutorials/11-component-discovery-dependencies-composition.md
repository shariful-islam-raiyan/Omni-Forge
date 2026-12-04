# 11 — Component discovery, dependencies, and composition

## Purpose and expected outcome

Understand exactly how OmniForge finds your components, how it builds
and checks the dependency graph, and how one component can embed
another's rendered output via `composes`. You'll run the real
`navbar-demo` and `component-contracts-demo` examples to see this in
practice.

## Prerequisites

- [10 — Components and component specifications](10-components-and-component-specifications.md)

## Discovery

`omni_core::components::discover_components` walks immediate
subdirectories of `components.directory` (declared in `omni.yaml`);
each one containing a `component.yaml` is a candidate.

1. Directories are visited in sorted order for determinism; the
   returned list is then re-sorted by component *name*.
2. A YAML parse failure is `E-COMPONENT-YAML`; a schema failure is a
   field-specific `E-COMPONENT-SCHEMA-*` code.
3. Every `implementations.<target>.source` is resolved with a
   path-safety check (`safe_join`) against the component's own
   directory — an escaping path is `E-COMPONENT-UNSAFE-SOURCE`, and
   that one component is excluded from the result (discovery of the
   rest continues).
4. A duplicate `name` across two manifests is `E-COMPONENT-DUPLICATE`;
   the second one encountered is excluded.

A manifest with an error is **excluded**, not fatal to the whole
discovery pass — this is why `rai check` can report every problem in
one run instead of stopping at the first bad file.

## Dependencies and the resolution graph

`dependencies` is a flat list of other component names. The resolver
(`omni_core::resolver::resolve`) treats these as "must also be
resolved for the same target" and builds a dependency graph from
them. A missing dependency, one with no implementation for the
target, or one whose adapter lacks the right capability fails
resolution with the same diagnostics as if it had been requested
directly. A cycle is reported as `E-RESOLVE-CYCLE`, with the actual
cycle path printed (e.g. `a -> b -> a`) — not just "a cycle exists
somewhere."

## Composition: embedding one component's output in another's

`composes` (optional) lets a component embed another component's
fully-rendered, already-HTML-escaped output as a named placeholder in
its own template — see
[ADR 0010](../decisions/0010-component-composition-via-slots.md) for
the full design rationale.

```yaml
# ui.page's component.yaml
dependencies:
  - ui.navbar
composes:
  nav:                   # slot name -- usable as {{nav}} in ui.page's own template
    component: ui.navbar
    inputs:
      brand: "My Site"
```

Three rules, enforced at discovery time:

- `composes.<slot>.component` **must** also appear in `dependencies`
  — composition reuses the resolver's existing dependency graph and
  cycle detection rather than a second mechanism. Violating this is
  `E-COMPONENT-COMPOSE-UNDECLARED-DEPENDENCY`.
- A slot name must not collide with a declared `interface.inputs` name
  (both share the same `{{name}}` placeholder namespace). Violating
  this is `E-COMPONENT-COMPOSE-NAME-CONFLICT`.
- `composes.<slot>.inputs` are **static** values written directly in
  `component.yaml` — not interpolated from the parent component's own
  inputs. There is no way today to pass a parent's input value down
  into a slot dynamically.

**Support-status note**: only the `web-static` adapter implements
composition today (`crates/omni-web-adapter/src/lib.rs::render_component`).
`composes` is modeled generically in `omni-core`'s schema and
discovery-time validation, so another adapter *could* implement it —
but none does yet.

## Try it: `examples/navbar-demo`

```sh
cd examples/navbar-demo
rai check
rai build web
rai dev web
```

Open the printed URL. You'll see a real navigation bar (rendered by
`ui.navbar`, which has no knowledge it's being embedded) followed by
the page's own heading and body (rendered by `ui.page`). View the
page source: there is exactly one `<nav>` element — produced once, not
duplicated markup.

## Going further: outputs and events

[ADR 0018](../decisions/0018-component-outputs-and-events.md) adds two
more pieces to the composition picture, demonstrated in
`examples/component-contracts-demo`:

- **Outputs**: a component's `interface.outputs` can relabel one of
  its own declared inputs (`value: "{{input_name}}"`). A sibling
  composed slot's `inputs` may then reference that output via
  `${slot.output}`, resolved in dependency order with real cycle
  detection (`E-WEB-COMPOSE-OUTPUT-CYCLE`) and dangling-reference
  rejection (`E-WEB-COMPOSE-OUTPUT-NOT-FOUND`). This is a single
  relabeling, not a general expression language.
- **Events**: a declared `interface.events` name, written as
  `{{on:name}}` in a template, becomes a real
  `data-omni-event="name"` HTML attribute at build time. This is
  **deliberately not wired to any behavior** — there is no JavaScript
  execution engine in `web-static`, so the attribute is emitted but
  nothing handles it.

```sh
cd examples/component-contracts-demo
rai check
rai build web
```

## Common errors

| Code | Cause |
|---|---|
| `E-RESOLVE-MISSING-COMPONENT` | A named component (root or dependency) doesn't exist. |
| `E-RESOLVE-CYCLE` | Component dependencies form a cycle. |
| `E-COMPONENT-COMPOSE-UNDECLARED-DEPENDENCY` | A `composes` entry's component isn't also listed in `dependencies`. |
| `E-COMPONENT-COMPOSE-NAME-CONFLICT` | A slot name collides with a declared input name. |
| `E-WEB-COMPOSE-OUTPUT-CYCLE` / `E-WEB-COMPOSE-OUTPUT-NOT-FOUND` | A sibling slot's `${slot.output}` reference forms a cycle, or points at something that doesn't exist. |

## Related tutorials and references

- [09 — Understanding the OmniForge architecture](09-omniforge-architecture.md)
- [19 — Reusable components](19-reusable-components.md)
- [docs/component-specification.md](../component-specification.md)
- [ADR 0010](../decisions/0010-component-composition-via-slots.md), [ADR 0018](../decisions/0018-component-outputs-and-events.md)
- `examples/navbar-demo`, `examples/component-contracts-demo`
