//! Guards against exactly the regression this test was added for: `rai
//! game *` shipped as real, tested code across several sessions with
//! zero mention in `docs/cli-reference.md`. This is not a documentation
//! *quality* check -- it only catches "a real subcommand exists that
//! the reference doc never mentions at all," by walking the actual
//! `clap` command tree (so it can't drift from `lib.rs` the way a
//! hand-maintained list of command names could) and checking that each
//! subcommand's own name appears somewhere in the doc, at every nesting
//! depth (covers `rai game export android|windows`, not just `rai game
//! export`).

use clap::CommandFactory;
use omni_cli::Cli;

fn cli_reference_text() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/cli-reference.md");
    std::fs::read_to_string(path).expect("docs/cli-reference.md should exist")
}

/// Whole-word, case-insensitive substring search -- avoids both missing
/// a match due to case and matching inside an unrelated longer word.
fn contains_word(haystack: &str, word: &str) -> bool {
    let haystack = haystack.to_lowercase();
    let word = word.to_lowercase();
    haystack.match_indices(&word).any(|(i, _)| {
        let before_ok = haystack[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let after_ok = haystack[i + word.len()..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        before_ok && after_ok
    })
}

fn assert_subcommands_documented(cmd: &clap::Command, doc: &str, path: &str) {
    for sub in cmd.get_subcommands() {
        let name = sub.get_name();
        assert!(
            contains_word(doc, name),
            "docs/cli-reference.md never mentions '{name}' under 'rai {path}' -- \
             every real subcommand must be documented there (this is the exact \
             class of gap 'rai game *' had before it was documented)"
        );
        let next_path = if path.is_empty() {
            name.to_string()
        } else {
            format!("{path} {name}")
        };
        assert_subcommands_documented(sub, doc, &next_path);
    }
}

#[test]
fn every_rai_subcommand_at_every_depth_is_mentioned_in_the_cli_reference() {
    let doc = cli_reference_text();
    let cmd = Cli::command();
    assert_subcommands_documented(&cmd, &doc, "");
}
