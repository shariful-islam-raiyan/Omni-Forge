# Tutorial 22: Full-stack project and API contract

**Status:** Implemented and tested at three levels (HTTP, process
lifecycle, real browser) — this project's main proof point for
multi-target coordination.

## Purpose and expected outcome

Build and run a project with both a `web` target and a `backend` target
that talk to each other over a declared, validated API contract, using
`examples/hello-fullstack`.

## Prerequisites

- [Tutorial 20](20-building-and-serving-a-web-project.md) and
  [Tutorial 23](23-understanding-backend-integration.md).
- A Python 3 interpreter on `PATH` (this example uses `python-backend`).

## What's real here

- `svc.api` (`lib/components/svc.api/service.py`) is a real Python script.
  Run the normal way (`python service.py run-config.json` — exactly what
  `rai build backend` does), it prints a greeting and exits, like any
  other `python-backend` component. Run with `--serve <port>`, it starts a
  real stdlib `http.server` implementing `GET /api/greeting` and
  `POST /api/echo`, exactly as declared in `backend/api-contract.json`.
- `ui.home` renders through the unmodified `web-static` adapter; its
  template substitutes `{{api_base}}` into a `data-api-base` attribute
  using the ordinary `{{field}}` mechanism — no renderer change needed.
- `public/api-client.js` is a small, real, browser-side `fetch()` client,
  copied verbatim into `dist/web/assets/` — genuine JavaScript a real
  browser executes; OmniForge never executes it itself.

## The API contract (`backend/api-contract.json`)

A small, custom OmniForge format — **not OpenAPI**, and not claimed to be
(see [ADR 0008](../decisions/0008-api-contract-is-a-custom-format.md)). It
borrows familiar vocabulary (`paths`, an HTTP-method-keyed operation,
`responses`) for readability, but request/response bodies are a flat
`body` key (plain JSON Schema draft-07), not OpenAPI's
`content.<mediaType>.schema`.

```json
{
  "schema": "omniforge.dev/api-contract/v1",
  "info": { "title": "hello-fullstack backend API", "version": "1.0.0" },
  "paths": {
    "/api/greeting": {
      "get": {
        "responses": {
          "200": {
            "description": "A greeting was produced.",
            "body": {
              "type": "object",
              "required": ["greeting", "count"],
              "properties": { "greeting": { "type": "string" }, "count": { "type": "integer" } }
            }
          }
        }
      }
    }
  }
}
```

A target declares it with `contract: backend/api-contract.json` in
`omni.yaml`. Once declared, `rai build`/`rai check` schema-validate the
contract as part of building that target — an invalid contract fails the
build, and the contract's bytes are part of that target's build cache key
(editing it busts the cache). This format deliberately does **not**
support `$ref`/`components` (every body is written inline), `servers`
(the caller decides host/port), or path/query parameters — see
[docs/api-contract-format.md](../api-contract-format.md)'s "Explicitly out
of scope" section.

## Building and running it

```sh
cd examples/hello-fullstack
rai build all     # writes dist/web/ and dist/backend/ independently
rai dev            # builds both, starts backend as a real supervised
                    # process, serves web -- READY lines for each
```

`rai dev` starts the backend's `--serve <port>` mode itself (bound to the
port configured in this project's `omni.yaml`, matching `web/app.yaml`'s
baked-in `api_base`) and serves the web target's static output. Open
`http://127.0.0.1:4280`: the page's real `fetch()` call reaches the real
backend. Press Ctrl-C to stop both cleanly.

You can still run the backend by hand, outside `rai dev`'s supervision:

```sh
cd dist/backend
python app/service.py run-config.json --serve 8765
```

## What's automated vs. manually verified

- **HTTP-contract level**: `crates/omni-cli/tests/fullstack_http.rs` starts
  the real backend subprocess and makes real HTTP requests — success, an
  invalid request body, an unknown route, a startup failure, a timeout, a
  deliberate contract violation, an invalid contract failing the build, a
  contract edit busting the cache.
- **Process-lifecycle level**: `crates/omni-cli/tests/dev_lifecycle.rs`
  drives `rai dev` itself against this example — both targets starting,
  graceful shutdown really freeing the backend's port, port conflicts, a
  missing toolchain, an unexpected mid-session crash.
- **Real-browser level**: `integration-tests/browser/` drives a real
  headless Chromium against a real `rai dev` process (needs Node.js, not
  part of `cargo test`) — this is how a real CORS bug (the backend never
  sent `Access-Control-Allow-Origin`, so a real browser's cross-origin
  `fetch` silently failed) was found and fixed; "manually verified" had
  not actually caught it.

## Common errors

| Code | Cause |
|---|---|
| `E-API-CONTRACT-JSON` / `E-SCHEMA-API-CONTRACT` | The declared `contract:` file isn't valid JSON or doesn't schema-validate. |

## Related tutorials

- [Tutorial 20: Building and serving a web project](20-building-and-serving-a-web-project.md)
- [Tutorial 23: Understanding backend integration](23-understanding-backend-integration.md)
- [docs/api-contract-format.md](../api-contract-format.md), [docs/dev-workflow.md](../dev-workflow.md)
