# Tutorial 26: TypeScript integration (`typescript-backend`)

**Status:** Implemented (Windows verified; macOS/Linux unverified — see
[ADR 0013](../decisions/0013-typescript-backend-adapter.md)). This adapter
genuinely type-checks your code — it is not merely a transpiler.

## Purpose and expected outcome

Build `examples/hello-typescript`, and see for yourself that a real type
error fails the build with a real `tsc` diagnostic — proving this is real
type-checking, not type-stripping.

## Prerequisites

- Node.js on `PATH`. TypeScript itself does **not** need to be globally
  installed — the adapter resolves `tsc` on demand (see "How `tsc` gets
  found" below).

## The component

```ts
// service.ts
interface GreeterConfig {
  greeting?: string;
  count?: number;
}

function loadConfig(): GreeterConfig {
  if (process.argv.length > 2) {
    const fs = require("fs");
    return JSON.parse(fs.readFileSync(process.argv[2], "utf8")) as GreeterConfig;
  }
  return {};
}

function main(): void {
  const config: GreeterConfig = loadConfig();
  const greeting: string = config.greeting ?? "Hello from the OmniForge typescript-backend adapter.";
  const count: number = Number(config.count ?? 1);
  for (let i = 0; i < count; i++) {
    console.log(`[${i + 1}/${count}] ${greeting}`);
  }
}
main();
```

## Building it

```sh
cd examples/hello-typescript
rai check                 # runs `tsc --noEmit` -- type-check only, writes nothing
rai build backend           # runs real `tsc --strict`, then executes the compiled JS with node
```

Try introducing a real type error (e.g. assign a `string` to the
`count: number` binding) and run `rai build backend` again — it fails with
a genuine `tsc` diagnostic (`TS2322`), not a made-up one. This is exactly
what `crates/omni-cli/tests/typescript_backend_adapter.rs::a_genuine_type_error_fails_both_validate_and_compile`
asserts.

## How `tsc` gets found (Windows specifics)

On Windows, a globally-installed `tsc`/`npx` is a `.cmd` shim, and
Node's `child_process` module deliberately refuses to spawn a `.cmd`/`.bat`
file without `shell: true` — a hardening fix for a real command-injection
CVE. This project never uses `shell: true` anywhere, so the adapter
instead invokes npm's own bundled `npx-cli.js` (a plain JavaScript file
shipped alongside every standard Windows Node.js install) directly with
`node`. Off Windows, a bare `tsc`/`npx` spawns cleanly without this special
case.

`rai doctor` deliberately does **not** check for `tsc` specifically (only
`node`) — a generic "is `tsc` on PATH" check would report a false
`MISSING` on a machine with no *global* TypeScript install, even though a
real build still succeeds via the on-demand resolution above. The honest
signal for whether a build will work is the build/validate result itself.

A small embedded ambient-types shim (`process`/`require` as minimal
ambient declarations, plus `--lib ES2020,DOM` for `console`) stands in for
`@types/node` so `tsc --strict` doesn't reject ordinary Node globals as
"Cannot find name" — this does not weaken type-checking of your own
component's variables, parameters, or return types.

## Common errors

Same family as [Tutorial 25](25-nodejs-and-javascript-integration.md)'s,
plus genuine `tsc` diagnostics (e.g. `TS2322`) surfaced directly in the
build failure.

## Related tutorials

- [Tutorial 25: Node.js and JavaScript integration](25-nodejs-and-javascript-integration.md)
- [ADR 0013](../decisions/0013-typescript-backend-adapter.md)
