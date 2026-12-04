# Support

Where to get help with OmniForge/`rai`, in order of where you're likely
to find an answer fastest:

1. **[docs/troubleshooting.md](docs/troubleshooting.md)** — the full
   table of `E-...` diagnostic codes `rai` prints on failure, with what
   each one means and how to fix it. Check this first; most build and
   toolchain problems are already documented here.
2. **[docs/cli-reference.md](docs/cli-reference.md)** and the
   [README's CLI command reference](README.md#cli-command-reference) —
   if a command isn't doing what you expect, confirm the exact syntax
   and exit-code behavior here.
3. **`rai doctor`** — run it from inside a project to check which
   toolchains (Python, Node, Go, a JDK, Android SDK/Gradle, …) `rai`
   can actually find on your machine right now, before assuming
   something is broken.
4. **[GitHub Issues](https://github.com/shariful-islam-raiyan/Omni-Forge/issues)** —
   the primary channel for bug reports and feature requests. See
   [docs/ISSUE_REPORTING.md](docs/ISSUE_REPORTING.md) for how to write
   one that's easy to act on. This repository does not currently have
   GitHub Discussions enabled (no discussion templates exist in
   `.github/`), so Issues is also the right place for a usage question
   that isn't a code bug — the [issue template's "blank issue" option is
   enabled](.github/ISSUE_TEMPLATE/config.yml) for exactly that case.
5. **[SECURITY.md](SECURITY.md)** — for a security vulnerability,
   report it privately (GitHub's own private vulnerability reporting),
   never as a public issue.

If you're trying to contribute a fix rather than just report a problem,
start at [CONTRIBUTING.md](CONTRIBUTING.md) and
[docs/FIRST_CONTRIBUTION.md](docs/FIRST_CONTRIBUTION.md) instead.
