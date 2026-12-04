# Example catalog

Every example under [`examples/`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples) in this repository, what
it demonstrates, and its real verification status. Examples marked with
their own README link there for more detail; examples without one are
documented fully here instead — their `omni.yaml` is short enough that
no separate README was written, not because the example is incomplete.

Status words follow this project's standard vocabulary (see
[README.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#current-implementation-status)): **Verified**
(a real external toolchain actually ran and produced a real artifact),
**Implemented** (real code, passing tests, not necessarily toolchain-run
this session), **Blocked** (real code, but the real toolchain it needs
isn't installed in this project's reference environment).

## `hello-web`

- **Purpose**: the simplest possible `web-static` project — one target,
  one `ui` component, no backend.
- **Dependencies**: none beyond the Rust toolchain needed to build `rai`
  itself; `web-static` renders in-process.
- **Technologies**: `web-static` adapter, `omni.yaml`, `component.yaml`.
- **Build/run**:
  ```sh
  cd examples/hello-web
  rai check
  rai build web
  rai dev web
  ```
- **Expected result**: `dist/web/index.html` with an `<h1>` from
  `web/app.yaml` and the component's rendered message; `rai dev` serves
  it and prints a `READY web http://127.0.0.1:<port>` line.
- **Verification status**: Verified — exercised by
  `crates/omni-cli/tests/cli.rs`'s round-trip tests and
  `crates/omni-web-adapter`'s own integration tests.
- **Known limitations**: static output only — no client-side framework,
  no routing.
- **Related tutorial**: [08](tutorials/08-building-and-running-your-first-project.md), [17](tutorials/17-creating-a-static-web-project.md).
- **Source**: [`examples/hello-web`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-web)

## `hello-backend`

- **Purpose**: the simplest `python-backend` project — one `service`
  component, no web target.
- **Dependencies**: a Python 3 interpreter on `PATH` (`python3`/`python`/
  the Windows `py` launcher).
- **Technologies**: `python-backend` adapter, the out-of-process
  `ProcessAdapter` wire protocol.
- **Build/run**:
  ```sh
  cd examples/hello-backend
  rai check
  rai build backend
  cat dist/backend/output.txt
  ```
- **Expected result**: `dist/backend/app/service.py` plus `run.sh`/
  `run.bat` (a runnable package) and `output.txt` holding the real
  captured stdout from genuinely executing the script.
- **Verification status**: Verified —
  `crates/omni-cli/tests/python_backend_adapter.rs` and
  `crates/omni-cli/tests/cli.rs::build_backend_target_executes_real_python_script_end_to_end`.
- **Known limitations**: one script, one component; not a web framework.
- **Related tutorial**: [23](tutorials/23-understanding-backend-integration.md), [24](tutorials/24-the-python-adapter.md).
- **Source**: [`examples/hello-backend`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-backend)

## `hello-node`

- **Purpose**: structurally identical to `hello-backend`, using
  `node-backend` instead of `python-backend` — proves the `backend`
  target is adapter-interchangeable.
- **Dependencies**: a Node.js interpreter on `PATH` (`node`, or `nodejs`
  on Debian/Ubuntu).
- **Technologies**: `node-backend` adapter (zero npm dependencies).
- **Build/run**:
  ```sh
  cd examples/hello-node
  rai check
  rai build backend
  cat dist/backend/output.txt
  ```
- **Verification status**: Implemented (Windows verified; macOS/Linux
  unverified) — `crates/omni-cli/tests/node_backend_adapter.rs` (8
  tests, real Node interpreter).
- **Known limitations**: same single-script scope as `hello-backend`.
- **Related tutorial**: [25](tutorials/25-nodejs-and-javascript-integration.md).
- **Source**: [`examples/hello-node`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-node)

## `hello-typescript`

- **Purpose**: `typescript-backend` — real `tsc` type-checking and
  compile, then real Node execution.
- **Dependencies**: Node.js + npm on `PATH` (TypeScript itself is
  resolved on demand).
- **Technologies**: `typescript-backend` adapter.
- **Build/run**:
  ```sh
  cd examples/hello-typescript
  rai check
  rai build backend
  ```
- **Verification status**: Implemented (Windows verified; macOS/Linux
  unverified) — `crates/omni-cli/tests/typescript_backend_adapter.rs`,
  including a dedicated test proving a real `TS2322` type error fails
  the build.
- **Known limitations**: same single-script scope as `hello-backend`.
- **Related tutorial**: [26](tutorials/26-typescript-integration.md).
- **Source**: [`examples/hello-typescript`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-typescript)

## `hello-go`

- **Purpose**: `go-backend` — compiles to a real standalone executable
  via `go build`, run directly (no interpreter).
- **Dependencies**: a Go toolchain on `PATH`.
- **Technologies**: `go-backend` adapter.
- **Build/run**:
  ```sh
  cd examples/hello-go
  rai check
  rai build backend
  ```
- **Verification status**: Implemented (Windows verified; macOS/Linux
  unverified) — `crates/omni-cli/tests/go_backend_adapter.rs`, including
  a dedicated test proving a real Go type error fails the build.
- **Known limitations**: declares no `dev` block (the generic dev-serve
  convention assumes an interpreter-based launcher, which doesn't fit a
  compiled binary — a real, tracked gap, see `docs/roadmap.md`).
- **Related tutorial**: [27](tutorials/27-go-and-other-language-adapters.md).
- **Source**: [`examples/hello-go`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-go)

## `hello-rust`

- **Purpose**: `rust-backend` — same compiled-executable architecture as
  `hello-go`, but needs zero new toolchain since Rust is this project's
  own hard dependency.
- **Dependencies**: none beyond the Rust toolchain already required to
  build `rai`.
- **Technologies**: `rust-backend` adapter; the component's `.rs` source
  is deliberately dependency-free (no `Cargo.toml`, hand-rolled JSON
  field reads).
- **Build/run**:
  ```sh
  cd examples/hello-rust
  rai check
  rai build backend
  ```
- **Verification status**: Implemented — `crates/omni-cli/tests/rust_backend_adapter.rs`,
  including a dedicated test proving a real Rust type error fails the
  build.
- **Known limitations**: same `dev`-block gap as `hello-go`.
- **Related tutorial**: [27](tutorials/27-go-and-other-language-adapters.md).
- **Source**: [`examples/hello-rust`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-rust)

## `hello-java`

- **Purpose**: `java-backend` — real `javac` to `.class` bytecode, run
  directly with `java -cp`.
- **Dependencies**: a JDK (`javac` + `java`) on `PATH`.
- **Technologies**: `java-backend` adapter. Has its own
  [README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/examples/hello-java/README.md) with more detail,
  including the real constraint (inherited from `javac` itself) that
  the source must declare a public top-level class matching its file
  name.
- **Build/run**:
  ```sh
  cd examples/hello-java
  rai check
  rai build backend
  ```
- **Verification status**: Implemented (Windows verified; macOS/Linux
  unverified) — `crates/omni-cli/tests/java_backend_adapter.rs`.
- **Related tutorial**: [27](tutorials/27-go-and-other-language-adapters.md).
- **Source**: [`examples/hello-java`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-java)

## `hello-fullstack`

- **Purpose**: the project's main proof point — `web` + `backend`
  together, talking over a declared, schema-validated API contract.
  Has its own [README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/examples/hello-fullstack/README.md).
- **Dependencies**: a Python 3 interpreter.
- **Technologies**: `web-static` + `python-backend`, `api-contract.json`,
  `rai dev`'s unified process lifecycle.
- **Build/run**:
  ```sh
  cd examples/hello-fullstack
  rai dev
  ```
- **Expected result**: `backend` starts first (a real, supervised
  Python HTTP server), then `web` (a static page whose JavaScript
  fetches from it for real). Ctrl-C stops both cleanly.
- **Verification status**: Verified at three levels — real HTTP
  (`crates/omni-cli/tests/fullstack_http.rs`), real process lifecycle
  (`crates/omni-cli/tests/dev_lifecycle.rs`), and a real headless-browser
  suite (`integration-tests/browser/`).
- **Known limitations**: one backend language paired with one static
  page — not a general multi-service mesh.
- **Related tutorial**: [22](tutorials/22-full-stack-project-and-api-contract.md).
- **Source**: [`examples/hello-fullstack`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-fullstack)

## `navbar-demo`

- **Purpose**: component composition — a `ui.page` component embeds a
  separately-authored, reusable `ui.navbar` component's rendered output
  via `composes`. Has its own [README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/examples/navbar-demo/README.md).
- **Dependencies**: none beyond Rust.
- **Technologies**: `web-static`, `composes` (see
  [ADR 0010](decisions/0010-component-composition-via-slots.md)).
- **Build/run**:
  ```sh
  cd examples/navbar-demo
  rai build web
  ```
- **Verification status**: Verified — `crates/omni-web-adapter`'s
  integration tests include a composed-component end-to-end render.
- **Known limitations**: `web-static` only; a composed slot's inputs are
  static, not interpolated from the parent's own inputs.
- **Related tutorial**: [11](tutorials/11-component-discovery-dependencies-composition.md), [19](tutorials/19-reusable-components.md).
- **Source**: [`examples/navbar-demo`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/navbar-demo)

## `component-contracts-demo`

- **Purpose**: a component's declared `output` (relabeling one of its
  own inputs) consumed by a sibling composed slot via `${slot.output}`,
  plus a declared `event` emitted as a real `data-omni-event` attribute.
  No separate README; this entry plus
  [ADR 0018](decisions/0018-component-outputs-and-events.md) are the
  documentation.
- **Dependencies**: none beyond Rust.
- **Technologies**: `web-static`, component outputs/events.
- **Build/run**:
  ```sh
  cd examples/component-contracts-demo
  rai check
  rai build web
  ```
- **Verification status**: Verified — 5 tests in
  `crates/omni-web-adapter/tests/compile.rs` covering sibling output
  reference (with slot names chosen to prove topological, not
  alphabetical, ordering), cycle rejection, dangling-reference rejection,
  event attribute emission, and undeclared-event rejection.
- **Known limitations**: an output is a single `{{input_name}}`
  relabeling only — not a general expression language; an event's
  `payload` documents shape but is validated at build time only, never
  at any runtime (there is no JS execution engine).
- **Related tutorial**: [11](tutorials/11-component-discovery-dependencies-composition.md), [19](tutorials/19-reusable-components.md).
- **Source**: [`examples/component-contracts-demo`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/component-contracts-demo)

## `hello-android`

- **Purpose**: a real, buildable Android app (one `Activity`, one
  `TextView`) via the `android-gradle` adapter. Has its own
  [README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/examples/hello-android/README.md).
- **Dependencies**: a real local Android SDK, JDK, and a discoverable
  Gradle distribution (`rai doctor` reports exactly what's found).
- **Technologies**: `android-gradle` adapter (see
  [ADR 0011](decisions/0011-android-gradle-adapter.md)).
- **Build/run**:
  ```sh
  cd examples/hello-android
  rai doctor
  rai build android
  ```
- **Expected result**: `dist/android/app-debug.apk` — a real,
  debug-signed APK.
- **Verification status**: Implemented (Windows verified; macOS/Linux
  unverified); the real end-to-end Gradle build/APK test
  (`crates/omni-android-adapter/tests/compile.rs::builds_a_real_apk_end_to_end`)
  is gated behind `OMNIFORGE_RUN_ANDROID_E2E=1` (not run by default,
  since it needs a real local Android SDK/JDK/Gradle).
- **Known limitations**: one `Activity`/one `TextView` only — no
  emulator/device install, no release signing, no `.aab`.
- **Related tutorial**: [28](tutorials/28-the-android-development-workflow.md), [29](tutorials/29-building-and-validating-android-projects.md).
- **Source**: [`examples/hello-android`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-android)

## `open-world-android`

- **Purpose**: an original, GTA-inspired (no copyrighted characters,
  maps, or assets) 3D open-world vertical slice for Godot: a procedural
  city district, a third-person player, one drivable vehicle with real
  wheel physics, NPCs, one mission, and a procedural mobile touch HUD.
  Has its own [README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/examples/open-world-android/README.md).
- **Dependencies**: a real local Godot installation to actually open or
  export this project — **not installed** in this project's reference
  environment.
- **Technologies**: the `godot` game-engine adapter, `game.yaml`.
- **Build/run**:
  ```sh
  cd examples/open-world-android
  rai game validate
  rai game engines
  ```
- **Expected result**: `rai game validate` structurally validates the
  real project files without needing a Godot binary; a real
  `rai game build android` requires Godot to actually be installed.
- **Verification status**: Implemented; **run-verification Blocked** —
  this content has never been opened or run in a real Godot editor in
  this project's reference environment.
- **Known limitations**: zero external/downloaded assets by design (see
  `game/assets/LICENSES.md` in the example); not a finished, shippable
  game.
- **Related tutorial**: [32](tutorials/32-game-development-architecture.md), [33](tutorials/33-the-godot-adapter.md).
- **Source**: [`examples/open-world-android`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/open-world-android)

## `bevy-2d-platformer`

- **Purpose**: a real, simple 2D platformer — the project's primary
  proof that the `bevy` engine adapter works end to end. Has its own
  [README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/examples/bevy-2d-platformer/README.md).
- **Dependencies**: none beyond the Rust toolchain — Bevy is a normal
  Cargo crate dependency, not a separate engine install.
- **Technologies**: the `bevy` game-engine adapter, real `cargo build`.
- **Build/run**:
  ```sh
  cd examples/bevy-2d-platformer
  rai game validate
  rai game build windows
  ./dist/game/windows/bevy-2d-platformer-debug.exe
  ```
- **Verification status**: **Verified end to end** — a real Windows
  `.exe` was genuinely compiled and launched; a repeatable, gated E2E
  test (`OMNIFORGE_RUN_BEVY_E2E=1`) has been re-confirmed across
  sessions.
- **Known limitations**: `export_android` is Blocked (needs
  `cargo-apk`/`cargo-ndk` + the Android NDK, not installed).
- **Related tutorial**: [34](tutorials/34-the-bevy-adapter.md).
- **Source**: [`examples/bevy-2d-platformer`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/bevy-2d-platformer)

## `bevy-3d-thirdperson`

- **Purpose**: a second, real Bevy starter — a third-person 3D scene.
  Has its own [README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/examples/bevy-3d-thirdperson/README.md).
- **Dependencies**: same as `bevy-2d-platformer` — none beyond Rust.
- **Technologies**: the `bevy` game-engine adapter.
- **Build/run**:
  ```sh
  cd examples/bevy-3d-thirdperson
  rai game build windows
  ```
- **Verification status**: **Implemented, built, and launched** —
  verified once, manually, when added. Unlike `bevy-2d-platformer`, it
  is **not yet** covered by an automated, repeatable E2E test.
- **Known limitations**: same `export_android` gap as
  `bevy-2d-platformer`; no automated E2E coverage yet (a real, tracked
  gap, not an oversight).
- **Related tutorial**: [34](tutorials/34-the-bevy-adapter.md).
- **Source**: [`examples/bevy-3d-thirdperson`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/bevy-3d-thirdperson)

## `hello-windows`

- **Purpose**: the default `windows-desktop` example — a real, compiled,
  executed native Windows console binary. No separate README; this
  entry plus [ADR 0016](decisions/0016-windows-desktop-adapter.md) are
  the documentation.
- **Dependencies**: a Rust toolchain (always true if you can build `rai`
  itself).
- **Technologies**: `windows-desktop` adapter.
- **Build/run**:
  ```sh
  cd examples/hello-windows
  rai build windows
  ```
- **Verification status**: Implemented (Windows verified) —
  `crates/omni-windows-adapter/tests/compile.rs`.
- **Known limitations**: console output only, no GUI window.
- **Related tutorial**: [30](tutorials/30-desktop-targets-and-current-support.md).
- **Source**: [`examples/hello-windows`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-windows)

## `hello-windows-gui`

- **Purpose**: the same, unmodified `windows-desktop` adapter rendering
  a template that calls raw Win32 FFI directly — a real, on-screen,
  modal `MessageBoxW` dialog that auto-dismisses itself for testability.
  Has its own [README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/examples/hello-windows-gui/README.md).
- **Dependencies**: a Rust toolchain; Windows (the `user32.dll` FFI call
  is Windows-specific).
- **Technologies**: `windows-desktop` adapter, raw `extern "system"` FFI
  (see [ADR 0019](decisions/0019-windows-gui-via-template-not-a-new-adapter.md)).
- **Build/run**:
  ```sh
  cd examples/hello-windows-gui
  rai build windows
  ```
- **Verification status**: Implemented (Windows verified) — run 5 times
  in direct succession with zero flakes in this project's own test
  history.
- **Known limitations**: one modal dialog only, not a persistent window
  with its own message loop.
- **Related tutorial**: [30](tutorials/30-desktop-targets-and-current-support.md).
- **Source**: [`examples/hello-windows-gui`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-windows-gui)

## Examples this catalog deliberately does not duplicate with a new one

No new example was added for Unity or Unreal — both adapters are real,
tested code, but every build-affecting operation is **Blocked** in this
project's reference environment (no activated Unity license/Android
module; no Unreal installation at all), so a new example project would
only ever exercise the same structural-validation path
`open-world-android`/the existing adapters' own unit tests already
cover — adding one would not add real, verifiable coverage. See
[tutorials 35](tutorials/35-the-unity-adapter.md) and
[36](tutorials/36-the-unreal-adapter.md) for exactly what *is* real
about each adapter today.
