# Tutorial 20: Building and serving a web project

**Status:** Implemented and tested.

## Purpose and expected outcome

Understand the difference between `rai build web` (a one-shot, file-writing
build) and `rai dev` (a long-running local dev server), and how ports are
chosen.

## Prerequisites

- [Tutorial 17](17-creating-a-static-web-project.md) completed.

## `rai build web`: one-shot, writes files, then exits

```sh
cd examples/hello-web
rai build web
```

Writes `dist/web/index.html`, copied assets under `dist/web/assets/`, and
contributes to the shared `dist/build-report.json` (schema
`omniforge.dev/build-report/v1`). This command never starts a server and
never leaves a process running — it is safe to run in a CI pipeline.

## `rai dev`: builds, then serves, then waits for Ctrl-C

```sh
rai dev            # every enabled target that supports dev serving
rai dev web         # just the web target
```

For a `web`-like (in-process) target, `rai dev` serves `dist/<target>` with
a built-in static file server running on a background thread it owns
directly: GET-only, no TLS, one thread per connection, a 10-second
per-connection read timeout. This is **explicitly a local development
convenience, not a production web server** — see
[docs/dev-workflow.md](../dev-workflow.md)'s "Development vs. production"
section.

Each target that starts prints a line as soon as it's ready:

```
READY web http://127.0.0.1:4280
```

Press Ctrl-C (Ctrl-Break on Windows) to stop every managed target cleanly.

## Choosing a port

Three ways, in priority order:

1. `--port web=<port>` on the command line.
2. `omni.yaml`'s `targets.web.dev.port`.
3. **Default**: an OS-assigned free ephemeral port — printed in the
   `READY` line, never hardcoded, so two targets never collide by
   accident.

If two targets are pinned (via either of the first two mechanisms) to the
*same* port, `rai dev` reports `E-DEV-PORT-CONFLICT` and starts nothing,
rather than letting the second one fail to bind after the first already
started.

```sh
rai dev web --port web=5173
```

## A target that can't be dev-served is reported, not fatal

If a target fails to build, has no available adapter, or its adapter
doesn't support dev serving, `rai dev` reports that target and
**skips** it — it does not abort the whole session. Only when *nothing*
could be started does it exit non-zero. This matters once you have more
than one target enabled (see [Tutorial 22](22-full-stack-project-and-api-contract.md)).

## Common errors

| Code | Cause |
|---|---|
| `E-DEV-UNKNOWN-TARGET` | `rai dev <name>` named a target not in `omni.yaml`'s `targets:`. |
| `E-DEV-PORT-CONFLICT` | Two targets configured to the same explicit port. |
| `E-DEV-PORT-UNAVAILABLE` | The OS couldn't allocate even an auto-picked free port (rare). |

## Related tutorials

- [Tutorial 17: Creating a static web project](17-creating-a-static-web-project.md)
- [Tutorial 22: Full-stack project and API contract](22-full-stack-project-and-api-contract.md)
- [docs/dev-workflow.md](../dev-workflow.md)
