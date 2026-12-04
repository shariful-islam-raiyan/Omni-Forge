# 10 — Components and component specifications

## Purpose and expected outcome

Learn the shape of `component.yaml`, the five component kinds, and
which kinds actually run today versus which are modeled for the
future. By the end, you'll be able to read and write a valid
`component.yaml` from scratch.

## Prerequisites

- [09 — Understanding the OmniForge architecture](09-omniforge-architecture.md)
- [06 — Understanding omni.yaml](06-understanding-omni-yaml.md)

## What a component is

A component is OmniForge's unit of reusable UI or service logic: a
directory containing a `component.yaml` manifest (schema
`omniforge.dev/component/v1`, validated against
`specs/component.schema.json`) plus one source file per target it
implements. See [docs/component-specification.md](../component-specification.md)
for the complete, authoritative reference — this tutorial walks the
same ground at a slower pace.

## The shape of `component.yaml`

```yaml
schema: omniforge.dev/component/v1

name: ui.home            # namespaced: ^[a-z][a-z0-9]*(\.[a-z][a-z0-9]*)+$
version: 1.0.0
kind: ui                 # ui | logic | service | library | tool

dependencies:            # optional; other component names this one needs
  - ui.layout

interface:
  inputs:
    title:
      type: string        # string | boolean | number
      required: true
    message:
      type: string
      required: false
      default: "..."
  outputs: {}             # modeled; not consumed by web-static beyond relabeling (see tutorial 11)
  events: {}              # modeled; emitted as a markup attribute (see tutorial 11)

implementations:
  web:
    adapter: web-static
    source: ./home.html.tmpl   # resolved relative to this manifest's directory
```

## The five component kinds

| Kind | Meaning | Executable today? |
|---|---|---|
| `ui` | Renders to a target's UI | Yes — via `web-static` (HTML) or `android-gradle` (one `TextView`) |
| `service` | A backend service boundary | Yes — via `python-backend`, `node-backend`, `typescript-backend`, `go-backend`, `rust-backend`, or `java-backend` |
| `logic` | Pure/business logic, no UI | Modeled in the schema; no adapter executes it yet |
| `library` | Shared code with no independent output | Modeled; no adapter executes it yet |
| `tool` | A build-time helper | Modeled; no adapter executes it yet |

**Support-status note**: all five kinds are schema-valid today — you
can write a `component.yaml` with `kind: logic` and it will pass
validation — but only `ui` and `service` have a real adapter behind
them. Modeling all five now keeps the schema stable as adapters for
the other kinds are added later, without implying they already work.

## A real, minimal example

The full version of this lives in `examples/hello-backend`:

```yaml
schema: omniforge.dev/component/v1
name: svc.greeter
version: 1.0.0
kind: service
interface:
  inputs:
    greeting:
      type: string
      required: false
      default: "Hello from the OmniForge python-backend adapter."
implementations:
  backend:
    adapter: python-backend
    source: ./service.py
```

```python
# service.py
import json, sys
config = json.load(open(sys.argv[1])) if len(sys.argv) > 1 else {}
print(config.get("greeting", "default"))
```

A component only declares **one** implementation per target — the
`implementations` map is keyed by target name, so "two implementations
for the same target" is a structural impossibility in the schema, not
a runtime tie-break you need to resolve.

## Try it yourself

```sh
cd examples/hello-backend
rai check
```

`rai check` discovers `lib/components/svc.greeter/component.yaml`,
validates it against the schema, and resolves it against the
`backend` target's adapter (`python-backend`) — all without writing
any build output.

## Common errors

| Code | Cause |
|---|---|
| `E-COMPONENT-YAML` | The manifest isn't valid YAML. |
| `E-COMPONENT-SCHEMA-*` | A field fails JSON Schema validation (one code per failing field). |
| `E-COMPONENT-SCHEMA-VERSION` | `schema:` isn't `omniforge.dev/component/v1`. |
| `E-COMPONENT-UNSAFE-SOURCE` | `implementations.<target>.source` resolves outside the component's own directory. |
| `E-COMPONENT-DUPLICATE` | Two manifests declare the same `name`. |
| `E-RESOLVE-NO-IMPLEMENTATION` | The component has no entry for the target you're building. |

See [docs/troubleshooting.md](../troubleshooting.md) for the full table.

## Related tutorials and references

- [11 — Component discovery, dependencies, and composition](11-component-discovery-dependencies-composition.md)
- [17 — Creating a static web project](17-creating-a-static-web-project.md)
- [23 — Understanding backend integration](23-understanding-backend-integration.md)
- [docs/component-specification.md](../component-specification.md) — the full reference
- `specs/component.schema.json` — the enforced schema
