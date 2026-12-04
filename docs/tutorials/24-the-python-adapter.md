# Tutorial 24: The Python adapter (`python-backend`)

**Status:** Implemented and tested — the first, most thoroughly proven
out-of-process adapter.

## Purpose and expected outcome

Build and run `examples/hello-backend`, and understand exactly what
happens when `rai build backend` runs: a real, separate Python process,
speaking a documented wire protocol.

## Prerequisites

- A Python 3 interpreter on `PATH` as `python3`, `python`, or (Windows)
  `py`. Run `rai doctor` to confirm which one `rai` found.

## The component

```yaml
# lib/components/svc.greeter/component.yaml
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

The entry file (`backend/service.json`, schema
`omniforge.dev/backend-app/v1`) is adapter-owned plain JSON, not
core-validated — chosen specifically so `python-backend` stays
stdlib-only (no PyYAML dependency):

```json
{
  "schema": "omniforge.dev/backend-app/v1",
  "service": "svc.greeter",
  "inputs": { "greeting": "Hello from hello-backend!" }
}
```

## Building and running it

```sh
cd examples/hello-backend
rai check                  # spawns the real adapter process in validate mode
rai build backend           # really invokes python, writes dist/backend/
cat dist/backend/output.txt # the script's real captured stdout
```

`dist/backend/app/service.py` plus `run.sh`/`run.bat` form a runnable
package independent of OmniForge:

```sh
cd dist/backend
python3 app/service.py run-config.json   # or: ./run.sh
```

## What actually happens under the hood (the wire protocol)

`rai` spawns a real, separate Python interpreter process and sends it one
line of JSON on stdin, then closes stdin:

```jsonc
{
  "protocol": "omniforge.dev/adapter-protocol/v1",
  "request_id": "...",
  "operation": "compile",
  "project_root": "/abs/path",
  "target": "backend",
  "component": "svc.greeter",
  "source_files": ["/abs/path/lib/components/svc.greeter/service.py"],
  "entry_path": "/abs/path/backend/service.json",
  "output_dir": "/abs/path/dist/backend",
  "config": { "components": [ /* ... */ ] },
  "timeout_ms": 30000
}
```

The adapter process replies with one line of JSON on stdout:

```jsonc
{
  "protocol": "omniforge.dev/adapter-protocol/v1",
  "request_id": "...",
  "status": "ok",
  "diagnostics": [],
  "artifacts": ["app/service.py", "run-config.json", "output.txt", "run.sh", "run.bat", "build-manifest.json"]
}
```

`rai` then re-verifies every listed artifact actually exists on disk
before trusting the result — an adapter's say-so is never sufficient on
its own. See [docs/adapter-protocol.md](../adapter-protocol.md) for the
full protocol and the enforced rules (no shell, controlled environment,
enforced timeout, protocol discipline checked not assumed).

## Common errors

| Code | Cause |
|---|---|
| `E-ADAPTER-TOOLCHAIN-MISSING` | None of `python3`/`python`/`py` could be started. |
| `E-PYADAPTER-MISSING-INPUT` | A required input has no value in `backend/service.json` and no default. |
| `E-PYADAPTER-EXECUTION-FAILED` | `service.py` exited non-zero (the diagnostic includes its stderr tail). |

## Related tutorials

- [Tutorial 23: Understanding backend integration](23-understanding-backend-integration.md)
- [Tutorial 13: Adapter capabilities](13-adapter-capabilities.md)
- [docs/adapter-protocol.md](../adapter-protocol.md), [docs/component-specification.md](../component-specification.md)
