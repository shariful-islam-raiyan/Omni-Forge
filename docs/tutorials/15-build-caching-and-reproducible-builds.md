# 15 — Build caching and reproducible builds

## Purpose and expected outcome

Understand exactly what's hashed into OmniForge's build cache key,
where cached output lives on disk, and what the cache deliberately
does *not* do, so you can reason correctly about when a rebuild will
and won't be skipped.

## Prerequisites

- [14 — The build pipeline](14-the-build-pipeline.md)

## What kind of cache this is

`crates/omni-core/src/cache.rs` implements a minimal, correct, local,
**content-addressed** cache. It is explicitly:

- **Not** a distributed or remote cache (compare to Bazel's remote
  execution — see [docs/COMPARISON.md](../COMPARISON.md)).
- **Not** incremental below the target level — one component changing
  still rebuilds that whole target, not just the changed component.

Enabled by default (`build.cache: true` in `omni.yaml`). Disabling it
sets every build's report `cache` field to `disabled` and always runs
the adapter.

## Where cached output lives

`<project_root>/.omniforge/cache/<target>/<key>/` — a full copy of
that target's output tree for that cache key. Storing and restoring
both go through a symlink-skipping recursive copy
(`omni_core::fsutil::copy_dir_all`), so a cache entry can never
smuggle a link pointing outside its own directory.

`rai clean` does **not** touch the cache — it only removes
`build.output` (`dist/`) — so the cache survives a clean on purpose:
it's a cache of *derived* output, not build output itself.

## Exactly what's hashed into the cache key

A single SHA-256 over, in this fixed order, via a length-prefixed
builder (so `"ab"+"c"` can never hash the same as `"a"+"bc"`):

1. target name, adapter id, adapter version;
2. the target's entry file's raw bytes, if it has one;
3. the target's declared `contract` file's path and bytes, if
   `omni.yaml` sets one (`targets.<name>.contract`);
4. for every resolved component, in name-sorted order: its name,
   version, full `component.yaml` bytes, and its implementation
   source file's bytes;
5. every file under the project's `public/` directory, recursively,
   sorted by relative path — path and content both.

**Support-status note — this is deliberately coarse**: *any* change
under `public/` invalidates the cache for *every* target, even one
that doesn't reference the changed file. This trade-off keeps the
key-computation code simple and unambiguously correct (no risk of
missing an asset a future adapter might read without declaring it)
rather than building a precise per-file dependency graph. A narrower,
per-declared-asset cache key is Planned, not implemented.

No secret values, environment variables, or absolute machine-specific
paths are ever hashed into the key — only project-relative file
content and manifest-declared identifiers.

## Try it: watch a real cache hit and miss

```sh
cd examples/hello-web
rai build web
rai build web   # should report "cache hit" the second time
```

Now edit any file under `public/` and rebuild — the cache key changes
and the adapter re-runs, even if your edit was unrelated to this
target. This is the coarseness described above, observed directly.

For the `backend` target, editing a component's entry-file input
(e.g. `backend/service.json`'s declared value) and rebuilding produces
a cache **miss**, the adapter re-runs for real, and the new value
shows up in the captured output — the cache never serves stale
out-of-process adapter output any more than it would an in-process
one's.

## What's tested

`crates/omni-core/src/cache.rs`'s unit tests cover: identical inputs
produce an identical key; any difference produces a different key;
the length-prefixing scheme specifically defeats concatenation
ambiguity; store → restore round-trips file content exactly; and a
miss returns `None`/`false` rather than panicking or fabricating an
empty hit. `crates/omni-cli/tests/cli.rs::create_check_build_clean_round_trip`
proves the end-to-end `web`-target behavior.

## Common errors

A cache problem rarely surfaces as its own error code — it shows up
as "my change isn't taking effect." If a rebuild doesn't pick up a
change you expect it to:

1. Confirm the changed file is actually one of the five inputs listed
   above (a file read by the adapter at runtime, but not declared as
   a component source, entry file, contract, or under `public/`, is
   invisible to the cache key by design).
2. Try `rai clean` followed by a fresh `rai build` to rule out a
   genuine cache bug versus an undeclared dependency.
3. Set `build.cache: false` in `omni.yaml` temporarily to confirm the
   adapter itself produces the output you expect with caching out of
   the picture.

## Related tutorials and references

- [14 — The build pipeline](14-the-build-pipeline.md)
- [docs/caching.md](../caching.md) — the full reference
- [docs/COMPARISON.md](../COMPARISON.md#build-and-package-tools-cargo-npm-gradle-cmake-bazel) — how this compares to Bazel/Cargo/npm/Gradle caching
