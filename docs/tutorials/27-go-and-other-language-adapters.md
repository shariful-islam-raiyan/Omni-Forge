# Tutorial 27: Go and other language adapters (`go-backend`, `rust-backend`, `java-backend`)

**Status:** Implemented — `go-backend` and `java-backend`: Windows
verified, macOS/Linux unverified. `rust-backend`: Implemented, needs no
new toolchain since Rust is OmniForge's own hard dependency.

## Purpose and expected outcome

Understand the "compile to a real native/bytecode executable, then run it
directly" family of backend adapters — architecturally distinct from the
interpreted adapters in [Tutorial 24](24-the-python-adapter.md)–[26](26-typescript-integration.md).

## Prerequisites

- `go-backend`: a Go toolchain on `PATH`.
- `rust-backend`: nothing extra — `rustc` is already required to build
  `rai` itself.
- `java-backend`: a JDK (`javac` + `java`) on `PATH`, verified against
  Microsoft's OpenJDK 21 build; any JDK 11+ should work.
- All three still need Node.js, because each adapter's own *wire-protocol
  script* (the thing `rai` spawns to drive the real compiler) is itself a
  small Node.js program, like every out-of-process adapter.

## What's architecturally different here

`python-backend`/`node-backend`/`typescript-backend` all **interpret**
your component's source to run it. `go-backend`, `rust-backend`, and
`java-backend` instead **compile** it into a real, standalone artifact and
run *that* directly — no interpreter involved in executing your own code:

| Adapter | Compiler invoked | Output run directly as |
|---|---|---|
| `go-backend` | `go build` | A native executable |
| `rust-backend` | `rustc` (no Cargo/`Cargo.toml` — one source file) | A native executable |
| `java-backend` | `javac` | `.class` bytecode, via `java -cp` |

`validate()` for each compiles to a discarded temporary path/metadata-only
output (a genuine compile check that writes nothing lasting, honoring the
`Adapter` trait's "`validate()` must not write any files" rule);
`compile()` writes the real artifact into the build's `app/` output and
then executes it.

## Go: `examples/hello-go`

```go
// service.go
package main
import ("encoding/json"; "fmt"; "os")
type greeterConfig struct {
	Greeting string `json:"greeting"`
	Count    int    `json:"count"`
}
func main() {
	config := greeterConfig{Greeting: "Hello from the OmniForge go-backend adapter.", Count: 1}
	// ... load from os.Args[1] if present ...
	for i := 1; i <= config.Count; i++ {
		fmt.Printf("[%d/%d] %s\n", i, config.Count, config.Greeting)
	}
}
```

```sh
cd examples/hello-go
rai check
rai build backend     # really invokes `go build`, then runs the real binary
```

Introduce a real type error and `rai build backend` fails with a genuine
`go build` diagnostic. No `dev:` capability is declared — the generic
dev-serve convention assumes an interpreter-based launcher, which doesn't
fit a compiled binary that must run as its own process; this is a real,
tracked gap, not a silent workaround. `GO111MODULE=off` is set so a single
`.go` file compiles without a `go.mod`, matching every other backend
adapter's one-source-file-per-component scope.

## Rust: `examples/hello-rust`

Same shape as Go, but invokes `rustc` directly on one `.rs` file (no
`Cargo.toml` — the component's own source hand-rolls its tiny JSON field
reads rather than depending on `serde_json`, since a single `rustc`-compiled
file has no package manager step to pull in a dependency). This is the
one language adapter needing **zero** new toolchain install, since
`rustc` is already required to build `rai` itself.

```sh
cd examples/hello-rust
rai build backend
```

## Java: `examples/hello-java`

```sh
cd examples/hello-java
rai check
rai build backend          # really invokes javac, then java -cp
java -cp dist/backend/app Service dist/backend/run-config.json  # re-run it directly
```

A real constraint inherited from `javac` itself (not an OmniForge
limitation): the component's `.java` source must declare **one public
top-level class matching its file name** (e.g. `Service.java` →
`public class Service`). No Maven/Gradle project, no JSON library — the
component hand-rolls its own JSON field extraction, same as `hello-go`/
`hello-rust`.

## What doesn't exist (don't expect these)

- **No C, C++, Dart, Swift, or COBOL adapter exists.** Each needs a
  toolchain not available on this project's own development machine — see
  README.md's "Explicitly unsupported / planned" section. `ProcessAdapter`
  is language-neutral and designed to be reused for any of these (proven
  by the five out-of-process/tool-shelling adapters above requiring zero
  changes to its public surface), but none of the *remaining* languages
  has actually been built and tested.
- **No multi-file/Maven/Gradle-aware Java project support, and no
  Cargo-aware Rust project support.** Each compiled adapter here is
  scoped to exactly one source file per component.

## Common errors

Same family as the interpreted adapters, with genuine compiler diagnostics
(`go build`'s own type errors, `rustc`'s own, `javac`'s own) surfacing
directly in the build failure — these are not OmniForge bugs.

## Related tutorials

- [Tutorial 23: Understanding backend integration](23-understanding-backend-integration.md)
- [ADR 0015 (Go)](../decisions/0015-go-backend-adapter.md), [ADR 0017 (Rust)](../decisions/0017-rust-backend-adapter.md)
- `examples/hello-go`, `examples/hello-rust`, `examples/hello-java`
