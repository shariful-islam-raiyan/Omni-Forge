// hello-rust's one service component.
//
// Genuinely compiled by a real `rustc` into a real, standalone native
// executable before this ever runs (see the rust-backend adapter and
// docs/decisions/0017-rust-backend-adapter.md) -- not interpreted. It is
// invoked (after compilation) as:
//
//     service <run-config.json>
//
// where <run-config.json> holds this component's merged inputs.
//
// Deliberately dependency-free: a single `.rs` file compiled directly with
// `rustc` (no `cargo`/`Cargo.toml`, matching go-backend's one-source-file-
// per-component granularity) has no package manager step to pull in
// `serde_json`, so this hand-rolls the tiny amount of JSON reading its own
// known config shape actually needs rather than reaching for a dependency
// a single source file can't declare.
use std::env;
use std::fs;

struct Config {
    greeting: String,
    count: u32,
}

/// Extracts the string value of `"key": "..."` from a flat JSON object.
/// Only handles the no-escape-sequence case, which is all this adapter's
/// own `run-config.json` ever produces.
fn extract_string_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let after_key = json.split(&needle).nth(1)?;
    let after_colon = after_key.split_once(':')?.1.trim_start();
    let rest = after_colon.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Extracts the numeric value of `"key": N` from a flat JSON object.
fn extract_number_field(json: &str, key: &str) -> Option<u32> {
    let needle = format!("\"{key}\"");
    let after_key = json.split(&needle).nth(1)?;
    let after_colon = after_key.split_once(':')?.1.trim_start();
    let end = after_colon
        .find(|c: char| c == ',' || c == '}' || c.is_whitespace())
        .unwrap_or(after_colon.len());
    after_colon[..end].parse().ok()
}

fn load_config() -> Config {
    let mut config = Config {
        greeting: "Hello from the OmniForge rust-backend adapter.".to_string(),
        count: 1,
    };
    let Some(config_path) = env::args().nth(1) else {
        return config;
    };
    let Ok(contents) = fs::read_to_string(&config_path) else {
        return config;
    };
    if let Some(g) = extract_string_field(&contents, "greeting") {
        config.greeting = g;
    }
    if let Some(c) = extract_number_field(&contents, "count") {
        config.count = c;
    }
    config
}

fn main() {
    let config = load_config();
    for i in 1..=config.count {
        println!("[{i}/{}] {}", config.count, config.greeting);
    }
}
