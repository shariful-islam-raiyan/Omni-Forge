//! Deprecated `omni` compatibility shim. OmniForge's CLI is now `rai`;
//! this binary exists only so scripts/muscle-memory invoking the old
//! `omni` name keep working during the migration. It shares every line
//! of actual command logic with `rai` (`omni_cli::run()`) -- this file
//! adds nothing but the deprecation notice. See docs/migration-omni-to-rai.md.

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!(
        "warning: 'omni' is deprecated and will be removed in a future release; use 'rai' instead.\n         see docs/migration-omni-to-rai.md for the full command mapping.\n"
    );
    omni_cli::run()
}
