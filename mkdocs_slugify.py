"""Custom heading-anchor slugify for MkDocs' `toc` extension, used by
`mkdocs.yml` (`markdown_extensions: - toc: { slugify: ... }`).

Why this exists: `markdown.extensions.toc`'s default `slugify` collapses
consecutive separator/whitespace characters into one (via a single
`re.sub(fr'[{separator}\\s]+', separator, value)`), but GitHub's own
heading-anchor algorithm does not collapse them -- a heading like
"Explicitly unsupported / planned" (where stripping `/` leaves two
adjacent spaces) really does get the anchor `explicitly-unsupported--planned`
on GitHub, not `explicitly-unsupported-planned`. Since this repository's
documentation is written and cross-linked primarily for GitHub's own
Markdown rendering (see `crates/omni-cli/tests/doc_links.rs`, which
emulates GitHub's exact algorithm and verifies every anchor against it),
the MkDocs site needs to produce the *same* anchors for the *same*
headings, or a link that is correct on GitHub becomes wrong on the
generated website. This function mirrors `doc_links.rs::slugify` byte
for byte; keep the two in sync if either changes.

Not a general-purpose slugify -- deliberately narrow, matching exactly
one other implementation on purpose.
"""

import re

_DROP_RE = re.compile(r"[^\w\s-]", re.UNICODE)


def github_slugify(value, separator):
    """Lowercase, drop everything but word characters/hyphens/whitespace,
    then map each whitespace run character-for-character to `separator`
    (no collapsing). `value` arrives already HTML-stripped by the `toc`
    extension itself, so there is no backtick/markdown syntax left to
    remove here.
    """
    value = _DROP_RE.sub("", value).strip().lower()
    return re.sub(r"\s", separator, value)
