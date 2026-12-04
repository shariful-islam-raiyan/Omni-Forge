# Reporting an issue

OmniForge uses GitHub's own issue templates — this document explains
what they actually ask for and why, so your report is easy to act on
the first time.

## Before filing anything

- Check [docs/troubleshooting.md](troubleshooting.md) — your `E-...`
  diagnostic code may already be documented there with a known fix.
- Check [docs/roadmap.md](roadmap.md) — if you've hit a missing
  capability, it may already be tracked as **Planned** or **Blocked**;
  a comment on the existing roadmap context is more useful than a
  duplicate issue.
- For a security vulnerability, do **not** open a public issue — see
  [SECURITY.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/SECURITY.md) for private reporting instead.

## Filing a bug report

Go to [New Issue → Bug report](https://github.com/shariful-islam-raiyan/Omni-Forge/issues/new?template=bug_report.md).
The real template (`.github/ISSUE_TEMPLATE/bug_report.md`) asks for,
in this exact order:

1. **`rai --version` output** — so the exact version you're running is known.
2. **OS and toolchain** — your OS, `rustc --version`, and (if relevant
   to `python-backend`/`rai dev`) `python3 --version`.
3. **What you ran** — the exact `rai` command(s), verbatim.
4. **What happened** — the full diagnostic output, including any
   `E-...` code. Paste the whole message, not a paraphrase — the exact
   code and wording is usually the fastest way to diagnose the real
   cause.
5. **What you expected to happen.**
6. **`omni.yaml` / relevant config** — a minimal reproduction if you
   can put one together. A project that reproduces the bug in under 10
   lines of `omni.yaml` gets fixed faster than a description of a much
   larger real project.
7. **Additional context** — anything else relevant.

Filling in every section genuinely speeds up triage; an issue missing
the exact command and diagnostic output usually just gets a
clarifying-question reply before anyone can act on it.

## Filing a feature request

Go to [New Issue → Feature request](https://github.com/shariful-islam-raiyan/Omni-Forge/issues/new?template=feature_request.md).
The real template (`.github/ISSUE_TEMPLATE/feature_request.md`) asks:

1. **What are you trying to do?**
2. **What's missing today?** — check `docs/roadmap.md` first; if it's
   already listed as Planned, a comment describing your use case is
   more useful than a duplicate request.
3. **Proposed approach** (optional) — and, if this is a new
   adapter/target specifically, the template explicitly asks for the
   target language/platform, the toolchain it would require, how you'd
   expect `rai build`/`rai dev`/`rai check` to behave for it, and
   whether you're able to help implement or test it.
4. **Why this matters to you** — a real use case helps prioritize real,
   competing feature requests honestly rather than by who asked loudest.

## A question that isn't a bug or a feature request

This repository doesn't currently have GitHub Discussions enabled.
Open a blank issue (the template picker's "Open a blank issue" option
is enabled — see `.github/ISSUE_TEMPLATE/config.yml`) — that's the
right channel for a usage question too.

## Related reading

- [SUPPORT.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/SUPPORT.md) — the full list of where to get help.
- [docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md) — if you're about
  to contribute a fix for the issue you just filed.
