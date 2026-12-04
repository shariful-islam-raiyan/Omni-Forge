# Adding a new platform

A "platform" adapter (`android-gradle`, `windows-desktop`) differs from a
backend-language adapter ([ADDING_A_LANGUAGE.md](ADDING_A_LANGUAGE.md))
in one key way: it targets a **packaged, platform-native artifact**
(an APK, a native executable) rather than just running a script. This
guide covers the platform-specific concerns on top of the general
`Adapter` contract in [ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md).

## Worked example: how `android-gradle` and `windows-desktop` each solved this differently

Both are **in-process Rust adapters that safely shell out to a real
external tool** (the third implementation style in
[ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md)), via
`omni_adapter_api::process::run_tool` — but their toolchain-discovery and
packaging stories differ a lot, which is the point of reading both
before adding a third platform:

- **`android-gradle`** (see
  [ADR 0011](decisions/0011-android-gradle-adapter.md)) needs a
  *three-part* toolchain, each discovered independently in
  `crates/omni-android-adapter/src/toolchain.rs`:
  - `find_sdk_dir()` — `ANDROID_HOME`/`ANDROID_SDK_ROOT` first, else
    common per-OS default install locations; trusted once it contains a
    `platforms` directory.
  - `find_java_home()` — `JAVA_HOME`, then plain `java` on `PATH`, then
    (Windows only) Android Studio's bundled JBR, since Gradle needs a
    JDK regardless of the app's own language.
  - `find_gradle_exe()` — `GRADLE_HOME`/plain `gradle` on `PATH`, else
    the newest-looking distribution already extracted into Gradle's own
    wrapper cache (`~/.gradle/wrapper/dists/*/*/gradle-*`) — a
    pragmatic lexical-sort heuristic, not real semver comparison
    (documented as such in the ADR).
  - `detect()` combines all three into a single `AndroidToolchain` or a
    precise `ToolchainProblems` list of what's missing — never a vague
    "something's wrong."
  - Packaging: a real Gradle project is *generated* (Kotlin source via
    `kotlin.rs`'s escaping renderer), then a real `gradlew`/`gradle`
    invocation produces a real, debug-signed APK, verified as a zip
    containing `AndroidManifest.xml`.

- **`windows-desktop`** (see
  [ADR 0016](decisions/0016-windows-desktop-adapter.md)) needs only
  `rustc`, which is already this entire project's own hard dependency —
  zero new toolchain discovery code at all. Packaging: the component's
  template is rendered via `rust_template.rs` (a direct sibling of
  `omni-android-adapter`'s `kotlin.rs` — same escaping algorithm, a
  different target language) into one `.rs` file, compiled with a real
  `rustc` into a genuine native PE32+ executable, then **genuinely
  executed** (not just checked for existence) with its captured stdout
  kept as a real artifact — the same "prove it actually runs" discipline
  the backend adapters use.

## Steps for a new platform

1. **SDK/toolchain discovery.** If your platform needs more than one
   real external tool (like Android's SDK+JDK+Gradle triple), write a
   dedicated `toolchain.rs`-equivalent module with one discovery function
   per tool and a combined `detect()` that returns either a complete,
   usable toolchain value or a precise list of what's missing — never a
   single opaque "not found."
2. **Project/output generation.** Decide whether you're generating a
   whole external-tool-owned project tree (Android's generated Gradle
   project) or a single source file (Windows's single `.rs` file) before
   invoking the real tool.
3. **Validation.** Implement `Adapter::validate` to catch what it can
   without invoking the real toolchain (missing required inputs, unsafe
   paths) — this must not write any files.
4. **Packaging and verification.** `Adapter::compile` must produce a
   *real* artifact and then verify it's real — Android checks the
   output is a valid zip containing `AndroidManifest.xml`; Windows
   checks the binary actually runs and captures its output. Don't
   settle for "the external tool exited 0" as your only evidence.
5. **Platform-specific limitations — document them honestly, don't
   paper over them.** Both existing platform adapters are narrow by
   design: `android-gradle` produces one `Activity`/one `TextView`, no
   emulator/device install, no release signing, no `.aab`; `windows-desktop`
   is console-only (one exception: a single modal `MessageBoxW` dialog
   via raw FFI, not a persistent GUI window — see
   [ADR 0019](decisions/0019-windows-gui-via-template-not-a-new-adapter.md)).
   State your new platform's equivalent narrow scope explicitly in its
   own ADR and in `docs/roadmap.md`/README's status tables, rather than
   implying full native-app parity.
6. **Testing.** Separate *structural* tests (manifest shape, missing-
   input handling — fast, no real toolchain needed) from one *real*
   end-to-end test that actually invokes the real external tool and
   checks a real artifact, gated behind an env var if the real toolchain
   is expensive/unavailable in ordinary CI (see
   [TESTING_NEW_INTEGRATIONS.md](TESTING_NEW_INTEGRATIONS.md) for the
   exact `OMNIFORGE_RUN_*_E2E` pattern both `android-gradle` and the
   Bevy game adapter already use).
7. **CI.** Add the real toolchain's install step and a dedicated build-
   and-verify step to `.github/workflows/ci.yml`, following the existing
   per-adapter step pattern (e.g. the `android` job already does this
   for the Android SDK/NDK/emulator toolchain).

## What's out of scope for "adding a platform" alone

Adding a platform adapter does not, by itself, give you a UI framework,
multi-screen navigation, or release packaging/signing — those are each
real, separate pieces of work on top of the base "compile and produce
one verified artifact" adapter. See
[docs/WHEN_TO_USE_OMNIFORGE.md](WHEN_TO_USE_OMNIFORGE.md) for how
narrowly scoped the existing platform adapters are, so your new one's
documentation sets expectations at the same honest level.
