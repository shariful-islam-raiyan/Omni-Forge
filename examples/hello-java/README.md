# hello-java

Demonstrates the `java-backend` adapter: a real Java source file,
genuinely compiled by a real `javac` into real `.class` bytecode, then
run directly with a real `java -cp`. Not interpreted, not simulated.

## What this demonstrates

- A single `backend` target backed by `java-backend`.
- Real compilation: edit `lib/components/svc.greeter/Service.java` to
  introduce a genuine type error and `rai build backend` will fail with
  a real `javac` diagnostic, not a made-up one.
- Component inputs (`greeting`, `count`) declared in `component.yaml`,
  merged with the values in `backend/service.json`, and read by the Java
  program itself from the generated `run-config.json` (hand-rolled,
  dependency-free JSON field extraction — no Maven/Gradle project, no
  JSON library, matching this project's other single-file backend
  examples like `hello-go`/`hello-rust`).

## Required toolchain

- A JDK with `javac` and `java` on `PATH` (verified against Microsoft's
  OpenJDK 21 build; any JDK 11+ should work equally — `javac`'s `-d`
  flag and basic class compilation haven't changed).
- Node.js (`java-backend`'s own adapter script, like every other
  out-of-process adapter in this project, is itself a small Node script
  — see `docs/adapter-protocol.md`).

Run `rai doctor` to check what this machine actually has.

## Project structure

```
hello-java/
├── omni.yaml                          # project manifest: one backend target, java-backend adapter
├── backend/
│   └── service.json                   # this build's configured inputs
└── lib/components/svc.greeter/
    ├── component.yaml                 # declared inputs: greeting, count
    └── Service.java                   # the real Java source, compiled and run for real
```

## Build

```sh
cd examples/hello-java
rai check                 # validate without building
rai build backend          # really invokes javac, then java
```

## Run

The build already runs the compiled class once and captures its output
(`dist/backend/output.txt`). To run it again directly:

```sh
java -cp dist/backend/app Service dist/backend/run-config.json
```

## Expected output

```
[1/3] Hello from hello-java, built by OmniForge's java-backend adapter!
[2/3] Hello from hello-java, built by OmniForge's java-backend adapter!
[3/3] Hello from hello-java, built by OmniForge's java-backend adapter!
```

## Test

```sh
rai test
```

`java-backend` does not yet declare an adapter-native `test` operation
(only `python-backend` does today — see `docs/testing.md`), and this
example has no `test:` configuration of its own, so `rai test` honestly
reports `notestsfound` for this project rather than faking a pass.

## Known limitations

- One public top-level class per component source file, named to match
  its file name (`Service.java` → `public class Service`) — a real
  constraint of `javac` itself, not an artificial one.
- No build tool (Maven/Gradle) support — a component is exactly one
  `.java` file, compiled directly. A multi-file/multi-class project
  would need a different adapter design (tracked as a real, open gap in
  `docs/roadmap.md`, not claimed to exist here).
- No `dev` capability — `java-backend` compiles to a bytecode class run
  directly by `java`, which doesn't fit the generic dev-serve convention
  (same reasoning as `go-backend`/`rust-backend`).
