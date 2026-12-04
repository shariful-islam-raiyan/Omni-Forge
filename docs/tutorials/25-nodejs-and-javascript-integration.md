# Tutorial 25: Node.js and JavaScript integration (`node-backend`)

**Status:** Implemented (Windows verified; macOS/Linux unverified — see
[ADR 0012](../decisions/0012-node-backend-adapter.md)).

## Purpose and expected outcome

Build `examples/hello-node` and understand how `node-backend` is a
structural mirror of `python-backend`, reusing the exact same
`ProcessAdapter` mechanism with a different interpreter.

## Prerequisites

- A Node.js interpreter on `PATH` as `node` (or, on Debian/Ubuntu,
  `nodejs`). Run `rai doctor` to confirm.

## The component

```yaml
# lib/components/svc.greeter/component.yaml
interface:
  inputs:
    greeting:
      type: string
      required: false
      default: "Hello from the OmniForge node-backend adapter."
    count:
      type: number
      required: false
      default: 1
implementations:
  backend:
    adapter: node-backend
    source: ./service.js
```

```js
// service.js
"use strict";
const fs = require("fs");
function main() {
  let config = {};
  if (process.argv.length > 2) {
    config = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
  }
  const greeting = config.greeting || "Hello from the OmniForge node-backend adapter.";
  const count = Number(config.count || 1);
  for (let i = 0; i < count; i++) {
    console.log(`[${i + 1}/${count}] ${greeting}`);
  }
}
main();
```

Zero npm dependencies — `node-backend`'s own adapter script and the
components it runs use only Node's built-in `fs`/`path`/`child_process`
modules, mirroring `python-backend`'s stdlib-only constraint (nothing to
install beyond the interpreter itself).

## Building and running it

```sh
cd examples/hello-node
rai check
rai build backend          # really invokes node, writes dist/backend/
cat dist/backend/output.txt
```

Structurally identical to `examples/hello-backend` — same `omni.yaml`
shape, same `svc.greeter` component name, same `backend/service.json`
entry file — just `implementations.backend.adapter: node-backend` and a
`.js` source instead of `.py`.

## What's different from `python-backend` under the hood

Nothing about the wire protocol or `omni-adapter-api`'s public surface
changed to add this adapter — it is proof the mechanism generalizes. Two
real bugs were found and fixed while building this adapter against the
real Node interpreter (documented here so you know they're resolved, not
because you need to work around them):

- A Windows-specific path bug: Node's own module loader didn't tolerate
  `\\?\`-prefixed canonicalized paths the way Python did — fixed generically
  in `omni-adapter-api::process`, benefiting every adapter on Windows, not
  just this one.
- Debian/Ubuntu ships a `nodejs` binary name instead of `node` in some
  configurations — `rai doctor`'s toolchain-alias table now tries both
  (not verified on an actual Debian/Ubuntu machine, since this project's
  own development machine is Windows).

## Common errors

Same family as [Tutorial 24](24-the-python-adapter.md)'s, with
`E-NODEADAPTER-*`/`W-NODEADAPTER-*` codes in place of `E-PYADAPTER-*`.

## Related tutorials

- [Tutorial 23: Understanding backend integration](23-understanding-backend-integration.md)
- [Tutorial 26: TypeScript integration](26-typescript-integration.md)
- [ADR 0012](../decisions/0012-node-backend-adapter.md)
