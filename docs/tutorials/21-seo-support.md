# Tutorial 21: Understanding SEO support

**Status:** Implemented, honestly scoped to `web-static`'s single-page
output. OmniForge cannot and does not claim to influence search ranking —
ranking depends on content, competition, and search engines' own
decisions. This is a real technical-SEO foundation, not a ranking
guarantee.

## Purpose and expected outcome

Know exactly which SEO features are real, which require configuration to
activate, and which are explicitly not implemented.

## Prerequisites

- [Tutorial 17](17-creating-a-static-web-project.md) completed.

## Scope: one page, `web-static` only

Only `web-static` produces HTML, and it renders exactly one page per
target — no routing, no multiple pages. Every feature below inherits that
scope: `sitemap.xml` lists exactly one URL; there's no duplicate-title
check because there's only one page to compare against itself.

## The `seo:` block (`web/app.yaml`)

```yaml
schema: omniforge.dev/webapp/v1
title: "Example"
root:
  component: ui.home
  inputs: {}
seo:
  description: "A real, human-written description."
  site_url: "https://example.com"      # required for sitemap.xml + default canonical
  canonical_url: "https://example.com/some-other-canonical"  # overrides site_url for canonical only
  og_image: "https://example.com/og.png"
  robots: "index, follow"              # default if omitted
  lang: "en"                           # default if omitted
```

Every field is optional. Nothing is emitted with a guessed value — if you
omit `site_url`, `sitemap.xml` and the canonical link are simply skipped
(with an informational `I-WEB-SITEMAP-SKIPPED` diagnostic explaining why),
never written with a placeholder URL.

| Feature | Always on? | Needs |
|---|---|---|
| `<meta name="viewport">` | Yes | Nothing |
| `robots.txt` | Yes | Nothing (gains a `Sitemap:` line with `site_url`) |
| `<meta name="description">` | No | `seo.description` |
| `<link rel="canonical">` | No | `seo.canonical_url` or `seo.site_url` |
| Open Graph description/image | No | `seo.description`/`seo.og_image` (`og:title` is always present) |
| `sitemap.xml` | No | `seo.site_url` |
| Minimal `WebSite` JSON-LD | No | `seo.site_url` |

## Checking your output

```sh
rai build web
rai seo check web      # exits non-zero if any check fails -- a CI gate
rai seo report web     # same checks, always exits 0 -- informational
rai seo check web --json
```

Checks performed: non-empty `<title>`, a meta description present, a
viewport meta present, a canonical link present, exactly one `<h1>`, every
`<img>` apparently has `alt=`, and the page isn't marked `noindex`.

**Important honesty note**: this is a lightweight string-based heuristic
scan, not a real HTML/DOM parser. It's accurate for `web-static`'s own
output, but unusual hand-written markup (e.g. a literal `>` inside a
quoted attribute) could confuse it.

## What's explicitly NOT implemented

Do not expect any of the following — they are not partially built, they
simply don't exist:

- Server-side rendering or static-site generation for any adapter other
  than `web-static`'s existing one-shot render.
- Multi-page sitemaps, duplicate title/description detection, or internal
  link checking — all need more than one page.
- Lighthouse or Core Web Vitals integration.
- Image optimization, responsive `srcset`, lazy loading, font-loading
  strategy.
- Any schema.org type beyond a minimal `WebSite` (no `FAQPage`, `Product`,
  `LocalBusiness`, `Event`) — these need data this adapter has no source
  for, and fabricating it would violate the project's documentation
  standards.
- `hreflang` internationalization alternates.

## Related tutorials

- [Tutorial 17: Creating a static web project](17-creating-a-static-web-project.md)
- [docs/seo.md](../seo.md), [ADR 0014](../decisions/0014-seo-foundations.md)
