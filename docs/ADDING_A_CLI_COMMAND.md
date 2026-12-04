# Adding a new `rai` CLI command

The real, concrete steps to add a new `rai` subcommand, grounded in the
actual `clap` command tree in `crates/omni-cli/src/lib.rs` and the real
command-module pattern in `crates/omni-cli/src/commands/`.

## 1. Define the subcommand in the clap tree

`crates/omni-cli/src/lib.rs` defines a `#[derive(Subcommand)] pub enum Command`
with one variant per top-level subcommand — e.g.:

```rust
#[derive(Subcommand)]
pub enum Command {
    /// Scaffold a new OmniForge project in a new directory.
    Create {
        name: String,
        #[arg(long)]
        author: Option<String>,
    },
    // ...
    /// Remove the project's build output directory.
    Clean,
    // ...
}
```

A command with sub-subcommands (like `Adapter`, `Seo`, `Game`) nests
another `#[command(subcommand)] action: SomeAction` enum instead of flat
args. Add your new variant here, with real `clap` arg attributes
(`#[arg(long)]`, positional fields, etc.) and a real doc comment — the
doc comment becomes the real `--help` text, so write it for a user, not
as an internal note.

## 2. Write the command's logic in its own module

Every existing command's logic lives in its own file under
`crates/omni-cli/src/commands/` — look at a small one for the real
shape, e.g. `crates/omni-cli/src/commands/clean.rs`:

```rust
use omni_core::loader;
use omni_core::paths::OutputDir;
use std::path::Path;

pub fn run(cwd: &Path) -> i32 {
    let root = match loader::find_project_root(cwd) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    // ... real logic ...
    0
}
```

The convention: a `pub fn run(...)` (name and args vary by command)
returning an `i32` exit code — `0` for success, non-zero for failure —
printing to stdout/stderr directly rather than returning a `Result` up
through the dispatcher. Follow this exact pattern for a new command
rather than inventing a different return convention.

## 3. Wire it into the dispatch match

`crates/omni-cli/src/lib.rs` has a dispatch `match` (search for
`Command::Clean => commands::clean::run(&cwd)`) that calls your new
module's `run` function for your new variant. Add one arm there.

## 4. Add diagnostics with a new `E-...` code, if needed

If your command can fail in a way existing diagnostic codes don't
already cover, add a new, specific `E-...` code (see
[troubleshooting.md](troubleshooting.md) for the existing families —
pick a prefix matching your command's own name, e.g. `E-MYCOMMAND-...`)
rather than reusing an unrelated existing code or printing an
unstructured error string.

## 5. Write a CLI integration test

`crates/omni-cli/tests/cli.rs` and `crates/omni-cli/tests/test_command.rs`
are the real patterns to copy: spawn the real compiled `rai` binary (via
`assert_cmd`) against a real temporary project directory, and assert on
its real exit code and output — not a unit test of your `run` function
called directly, though you can add one of those too for finer-grained
logic.

## 6. Update the documentation — this is mechanically enforced

`crates/omni-cli/tests/doc_coverage.rs` walks the *real* `clap` command
tree (via `Cli::command()` and `get_subcommands()`, recursively) and
asserts that every subcommand's name, at every nesting depth, appears
somewhere in `docs/cli-reference.md`. **A new subcommand that isn't
mentioned there will fail this test in CI** — it is not optional
housekeeping, it's a build-breaking requirement. Add:

- A new `## \`rai <your-command>\`` section in `docs/cli-reference.md`,
  following the existing sections' format (syntax, what it validates/
  writes, exit-code semantics, a worked example).
- A new row in the root `README.md`'s
  ["CLI command reference"](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#cli-command-reference) table.
- If relevant, a mention in `docs/roadmap.md`'s "CLI" table.

## 7. Help text sanity-check

Run `cargo run -p omni-cli -- <your-command> --help` and `rai --help`
(after building) and read the generated help text — it's generated
directly from your doc comments and `clap` attributes, so typos there
are user-visible typos in the real CLI, not just internal comments.
