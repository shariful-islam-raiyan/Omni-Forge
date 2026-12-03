# __PROJECT_NAME__

A new application built with [OmniForge](https://github.com/shariful-islam-raiyan/Omni-Forge)
— a language-neutral, adapter-based application development framework
created by Shariful Islam Raiyan.

## What's here

This starter project ships one working target (`web`, a static site
rendered by the `web-static` adapter) built from one reusable UI
component. It builds and runs as-is.

```text
__PROJECT_NAME__/
├── omni.yaml                          # project manifest: targets, build config, metadata
├── omniforge.lock                     # version provenance: which OmniForge created this (see below)
├── PROJECT_INFO.md                    # human-readable rendering of the same provenance
├── web/
│   └── app.yaml                       # web target config: page title, root component, assets
├── lib/
│   └── components/
│       └── ui.home/
│           ├── component.yaml         # component contract: inputs this component accepts
│           └── home.html.tmpl         # the component's web-static implementation
└── public/
    └── style.css                      # static asset, copied verbatim into the build output
```

## Prerequisites

- Rust toolchain (to install and run `rai` itself — see the main
  [OmniForge README](https://github.com/shariful-islam-raiyan/Omni-Forge#installation)
  for installation instructions). No other toolchain is needed for the
  `web` target this starter ships with.

## Development workflow

```sh
rai check        # validate the project and every component without building
rai build web     # build the web target into dist/web/
rai dev web       # build and serve web with live reload of the dev server's static files
```

## Testing

This starter has no backend target yet, so there's nothing for `rai test`
to run against by default (`rai test` will honestly report
"no tests were run" rather than faking a pass — see
[docs/testing.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/docs/testing.md)
in the OmniForge repository). Once you add a backend target, configure a
real test command in `omni.yaml`:

```yaml
test:
  targets:
    backend:
      command: ["pytest", "tests/"]   # or ["npm", "test"], ["cargo", "test"], ["go", "test", "./..."]
```

then run:

```sh
rai test
```

## Packaging and deployment

```sh
rai build web
rai package web   # archives dist/web/ into dist/web.zip
```

`dist/web.zip` is a plain static site archive — deploy its contents to
any static host (the archive itself has no OmniForge-specific format).

## Project metadata

Edit the `metadata:` block in `omni.yaml` to describe *this* project —
author, email, license, description. That block is entirely yours; it is
separate from the `framework:` block above it, which credits OmniForge
itself and is best left as-is.

## Version provenance

This project records the exact OmniForge version that created it in
`omniforge.lock` (machine-readable) and `PROJECT_INFO.md`
(human-readable). Check it any time with:

```sh
rai project info
```

See
[docs/versioning.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/docs/versioning.md)
for what the version fields mean and how to back-fill this for an older
project with `rai project upgrade`.

## License

This project's license is whatever you set in `omni.yaml`'s
`metadata.license` field (`MIT` by default — see the generated `LICENSE`
file, and update the year/copyright holder there to match). This is
independent of OmniForge's own license.

## Learn more

- [OmniForge repository](https://github.com/shariful-islam-raiyan/Omni-Forge)
- [docs/getting-started.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/docs/getting-started.md)
- [docs/cli-reference.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/docs/cli-reference.md)
