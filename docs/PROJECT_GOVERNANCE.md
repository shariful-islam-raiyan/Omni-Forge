# Project governance

An honest description of how OmniForge is actually governed today, and
a plain explanation of what GitHub permissions do and don't mean here.
Nothing in this document changes any actual GitHub setting — it
describes policy and recommendations, which only the repository
owner/an admin can apply through GitHub's own Settings pages.

## Who governs this project, today

OmniForge is a single-maintainer project at this stage. Its creator —
**Shariful Islam Raiyan** — makes final decisions on scope, design, and
what gets merged. This is not a foundation, a steering committee, or a
multi-maintainer project yet. If the contributor base grows, governance
could reasonably evolve toward shared maintainership or a more formal
review process — that is a possibility for the future, not a
description of something already in place. Any such change would be
announced and reflected here, not left for a contributor to discover
by surprise.

## How a decision actually gets made today

- **Code changes** go through a pull request (see
  [docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md)) and need
  maintainer approval to merge, after the real CI gate
  (`.github/workflows/ci.yml`) passes.
- **Design decisions** that depart from an "obvious" approach are
  recorded as a numbered Architecture Decision Record under
  `docs/decisions/` (20 exist as of this writing) — this is the
  project's real paper trail for *why* something is built the way it
  is, not just *what* was built. A design discussion that changes an
  existing ADR's conclusion should update that ADR rather than
  silently contradicting it elsewhere.
- **Feature/roadmap priority** is tracked honestly in
  [docs/roadmap.md](roadmap.md) and the root [ROADMAP.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/ROADMAP.md) —
  see those for current priority, not a separate, undocumented backlog.

## GitHub's actual permission model (stated plainly)

This is worth being explicit and accurate about, because documentation
cannot substitute for it:

- **Public repository access** means anyone can read the code and
  fork it. Forking does not require any permission grant.
- **Contributors without write access** — which is the default for
  essentially every outside contributor — submit changes via a pull
  request from their own fork. This is the normal, expected path; see
  [docs/FIRST_CONTRIBUTION.md](FIRST_CONTRIBUTION.md) for the exact
  steps.
- **Direct push access to `main`** requires being added as a
  collaborator (or, for an organization-owned repository, being a
  member of a team with write access) — a grant only the repository
  owner or an admin can make, via GitHub's own **Settings → Collaborators
  and teams** (or **Settings → Access** for an org repo). No file in
  this repository, including this one, can grant that access by itself.
- **Maintainer/admin permissions** — merging PRs, managing branch
  protection rules, managing releases and repository settings — are a
  separate, higher permission tier than basic write access, also
  granted only through GitHub's own Settings pages.
- To be unambiguous: **this document describes policy; it does not and
  cannot implement it.** Changing who can push, merge, or administer
  this repository always happens in GitHub's web UI (or API) by someone
  who already has sufficient permission to make that change — never by
  editing a Markdown file.

## Recommended branch protection settings (not yet confirmed applied)

The following is a recommendation for the repository owner to
configure manually under **Settings → Branches** for `main`. This
document does not claim these are currently applied — that would
require checking GitHub's actual repository settings, which this
documentation pass did not have access to do:

- Require a pull request before merging (no direct pushes to `main`).
- Require the `test`, `browser-e2e`, `android`, and `dependency-audit`
  status checks (from `.github/workflows/ci.yml`) to pass before
  merging.
- Require at least one approving review before merging.
- Disallow force-pushes to `main`, and disallow deleting `main`.

## Contributor recognition

Recognition here is exactly what Git and GitHub already track, and
nothing invented beyond it: your commits carry your own Git author
identity, and GitHub's contributor graph reflects real merged PRs.
There is no separate, hand-maintained "contributors" list to keep in
sync — the commit history and GitHub's own UI are the source of truth.

## Framework attribution vs. project attribution

OmniForge's own creator attribution — **Shariful Islam Raiyan** — is
separate from, and unaffected by, any individual project's own author
field. When you run `rai create my-project --author "Your Name"`, your
name is recorded as *that project's* author
(`omni.yaml`'s `metadata.author`, and `omniforge.lock`'s
`project_author`); OmniForge's own `project.framework.creator` block
always continues to credit its original creator regardless of that
flag (see [docs/versioning.md](versioning.md#framework-version-vs-project-version)
and the [README's installation section](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md)). Governance of
the OmniForge project itself — who can merge, who can grant access, who
makes design decisions — is a separate question entirely from that
attribution convention.

## Related reading

- [docs/PULL_REQUEST_GUIDE.md](PULL_REQUEST_GUIDE.md) — the real review and merge process.
- [docs/MAINTAINERS_GUIDE.md](MAINTAINERS_GUIDE.md) — written for whoever has merge rights.
- [SECURITY.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/SECURITY.md) — private vulnerability reporting, separate from this governance process.
