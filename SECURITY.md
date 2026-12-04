# Security Policy

## Reporting a Vulnerability

Please report security issues privately rather than opening a public
issue — use GitHub's private vulnerability reporting
(repository **Security** tab → **Report a vulnerability** at
https://github.com/shariful-islam-raiyan/Omni-Forge/security/advisories/new).
Include reproduction steps and the affected version (`rai --version`).

## Security Model Summary

See [`docs/security-model.md`](docs/security-model.md) for the full threat
model — the summary below is kept intentionally short and links there for
every detail, rather than duplicating it. In short, today:

- Adapters run in-process (`web-static`), as a short-lived child process
  spawned with safe argv, a controlled working directory, and a minimal
  environment allowlist (`python-backend`, `node-backend`,
  `typescript-backend`, `go-backend`, `rust-backend`, `java-backend`), or
  by genuinely shelling out to a real external build tool with the same
  argv/env/cwd/timeout discipline (`android-gradle` invoking Gradle,
  `windows-desktop` invoking `rustc`) — see
  `crates/omni-adapter-api/src/process.rs`. A build/check invocation is
  always short-lived and bounded by an enforced timeout; `rai dev` may
  additionally supervise a real long-lived dev-server process for the
  duration it runs, with a graceful-then-hard-kill shutdown (see
  `crates/omni-adapter-api/src/devserver.rs`). Every adapter listed above
  is one this repository ships and reviews; there is no untrusted
  third-party adapter loading.
- All filesystem writes are confined to a canonicalized output directory,
  via a symlink/junction-aware join (`safe_join_resolving_symlinks`) —
  path traversal and symlink/junction escapes are rejected, not just
  lexically disallowed.
- `rai clean` never deletes anything outside the resolved, validated output
  directory.
- Component templates (`web-static`) use escaped-substitution rendering
  only — there is no embedded script engine and no `eval`-like mechanism,
  including for component composition (`composes`).
- No secrets are read, stored, or embedded in build reports, caches, or logs by
  the current implementation.
- `rai test` and `android-gradle`'s real Gradle invocation run the
  project's own configured command/build with the same no-shell,
  controlled-environment, enforced-timeout discipline as every other
  subprocess here — see `docs/security-model.md` for exactly what that
  does and doesn't protect against (it is not a sandbox from the
  project's own configuration, the same way `cargo test`/`gradle build`
  aren't either).

Known gaps (tracked in `docs/roadmap.md`): adapter process isolation
beyond argv/environment/working-directory/timeout control (no seccomp, no
container), a trust/enablement policy for third-party adapters, and
artifact signing are not yet implemented. **Dependency vulnerability
scanning is implemented**, not a gap: `.github/workflows/ci.yml`'s
`dependency-audit` job runs `cargo audit` against the committed
`Cargo.lock` on every push and PR — `omni.yaml`'s own
`security.audit_dependencies` manifest field is schema-validated but not
yet wired to anything the CLI itself conditionally runs, which *is* a
real, tracked gap.
