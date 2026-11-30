# ADR 0018: Component outputs and events — real, bounded, not a runtime

## Status
Accepted.

## Context
Before this milestone, `ComponentInterface::outputs`/`events` were
schema-accepted but read by no adapter — `docs/roadmap.md`'s own
"Component system" table said so plainly: "Schema + types exist; neither
shipped adapter reads or emits them." [ADR 0010](0010-component-composition-via-slots.md)
flagged this explicitly as unsolved, alongside a second, related gap: a
composed slot's `inputs` were static YAML values only, with no way for
one sibling slot to use another sibling's result.

Any fix has to be judged against the exact same bar
[ADR 0003](0003-template-only-rendering.md) and ADR 0010 already set: no
conditionals, no loops, no mechanism that takes an arbitrary string and
executes it. `web-static` has no JavaScript execution engine and this
milestone does not add one — so an "output" cannot be a *computed*
runtime value, and an "event" cannot be *wired* to any actual behavior.
Anything claiming otherwise would be exactly the kind of overclaiming
this project's own culture (see `IMPLEMENTATION_VERIFICATION.md`) exists
to avoid.

## Decision

### Outputs: a bounded relabeling, not an expression language
A component may declare `interface.outputs`:

```yaml
interface:
  inputs:
    label: { type: string, required: true }
  outputs:
    shown_label: { type: string, value: "{{label}}" }
```

`value` must be **exactly** one `{{input_name}}` placeholder — naming one
of this component's own declared `inputs`, nothing else. Validated
statically in `crates/omni-core/src/components.rs` via
`extract_single_placeholder` (`E-COMPONENT-OUTPUT-INVALID-REFERENCE` for
anything else: surrounding text, multiple placeholders, or a name that
isn't a declared input). This is deliberately *not* a general expression
— no concatenation, no computation — the same bounded-substitution bar
every other part of this renderer holds itself to.

### Sibling slot output references: real data flow between composed children, still zero new execution
A composed slot's `inputs` may reference a **sibling** slot's declared
output:

```yaml
composes:
  badge:
    component: ui.badge
    inputs: { label: "Featured" }
  caption:
    component: ui.caption
    inputs: { text: "${badge.shown_label}" }   # <- sibling output reference
```

`${slot.output}` (exact match, same bounded-syntax bar) is resolved
against the *already-rendered* sibling's computed output value.
`crates/omni-web-adapter/src/lib.rs::render_component` now:
1. Computes each component's own declared outputs right after its inputs
   are validated (from the *raw*, not-yet-HTML-escaped input values, so
   relabeling doesn't double-escape).
2. Topologically orders sibling slots by these references
   (`order_compose_slots`) before rendering any of them, so a slot that
   depends on another's output is rendered after it — proven by a test
   (`a_sibling_slot_can_reference_another_slots_declared_output`) using
   slot names chosen so plain alphabetical order would get it backwards.
3. Detects cycles among sibling references with a real DFS
   (`E-WEB-COMPOSE-OUTPUT-CYCLE`) — the same class of guarantee the
   resolver's own dependency-cycle detection gives at the whole-project
   level, scoped down to one `composes` map.
4. Rejects a reference to a slot/output that doesn't exist
   (`E-WEB-COMPOSE-OUTPUT-NOT-FOUND`) rather than silently passing the
   literal `${...}` string through.

A referenced output's value is still only ever composed of: a recursive
call to this exact same renderer, computed from a declared input's raw
value. Nothing new reaches the page that didn't already flow through
`template.rs`'s existing escaping discipline.

### Events: a validated markup contract, not a wired behavior
A component may declare `interface.events`:

```yaml
interface:
  events:
    click:
      description: "Fired when the button is activated."
      payload: {}   # optional; documents the event's shape, not enforced
```

A template may then write `{{on:click}}` anywhere, which expands to a
real `data-omni-event="click"` HTML attribute. This needed **zero**
changes to `template.rs`: `render_component` simply seeds the existing
`values`/`declared` maps with an `on:<event>` entry per declared event,
whose value is a fixed `SlotValue::Raw` string built only from the
event's own already-schema-validated name — never from input or request
data. Using an undeclared event name (`{{on:foo}}` with no matching
declaration) is caught by `template::render`'s pre-existing "undeclared
placeholder" check, with no new error path needed.

**What this is not:** no JavaScript is generated, no listener is
attached, no behavior is wired. `payload` is a documented contract for a
hand-written or future JS layer to read off the emitted attribute — it is
not validated at any runtime, because no runtime exists in this adapter
to validate it against. Stating this precisely matters more than the
feature itself: a vague "events are now supported" claim would be the
exact overclaiming this project's documentation culture rejects.

## Consequences
- `examples/component-contracts-demo` is real, buildable, and proves
  both mechanisms together: a `ui.badge` component's `shown_label` output
  flows into a sibling `ui.caption` component's `text` input
  (`<p class="caption">Currently showing: Featured</p>` in the real
  built HTML), and a `ui.button` component's declared `click` event comes
  out as `<button ... data-omni-event="click">` — inspected directly in
  `dist/web/index.html`, not assumed from a successful exit code.
- 7 new tests: 3 in `crates/omni-core/src/components.rs` (output value
  validation) + 1 helper-function unit test, 6 in
  `crates/omni-web-adapter/tests/compile.rs` (sibling output reference,
  cycle rejection, dangling-reference rejection, event emission,
  undeclared-event rejection — plus the pre-existing composition test
  still passing unchanged).
- Backward compatible: every field here is additive and optional
  (`#[serde(default)]`); no existing component manifest in this
  repository declared `outputs`/`events` before this milestone (verified:
  zero matches), so nothing changes for them.
- **Still not solved, and not claimed to be** (same honesty this ADR
  opened with): multiple candidate implementations per target
  (`docs/roadmap.md`'s pre-existing "Blocked" row, unchanged), a
  general component-to-component expression language (outputs remain a
  single relabeling, not arithmetic/concatenation), payload *runtime*
  validation (no runtime exists), and reusable *versioned* component
  registries/distribution (today a component is just a directory under
  one project's own `lib/components/` — no fetching, no registry, no
  version resolution across projects). A generic `omni test` runner for
  components is also unchanged — still Partial, as before.
