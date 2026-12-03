//! Single source of truth for the OmniForge framework version: the
//! workspace version Cargo stamps into every crate at compile time
//! (`[workspace.package].version` in the repository's root `Cargo.toml`).
//! Never duplicate this as a second literal anywhere else -- see
//! `docs/versioning.md`.

pub const FRAMEWORK_NAME: &str = "OmniForge";
pub const CLI_NAME: &str = "rai";
pub const FRAMEWORK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A single comparable integer for "is this project's recorded version
/// older/newer than the one running now": `MAJOR*1_000_000 + MINOR*1_000 +
/// PATCH`. MINOR and PATCH each have room for 0..=999 before the scheme
/// would need revisiting; MAJOR has room into the tens of thousands
/// before the result would need a wider type than `u64`.
pub fn framework_version_code() -> u64 {
    let major: u64 = env!("CARGO_PKG_VERSION_MAJOR")
        .parse()
        .expect("cargo always provides a numeric CARGO_PKG_VERSION_MAJOR");
    let minor: u64 = env!("CARGO_PKG_VERSION_MINOR")
        .parse()
        .expect("cargo always provides a numeric CARGO_PKG_VERSION_MINOR");
    let patch: u64 = env!("CARGO_PKG_VERSION_PATCH")
        .parse()
        .expect("cargo always provides a numeric CARGO_PKG_VERSION_PATCH");
    major * 1_000_000 + minor * 1_000 + patch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_code_matches_current_workspace_version() {
        // Recomputed from the same env vars rather than a hardcoded
        // number, so this can't silently drift from Cargo.toml.
        let major: u64 = env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap();
        let minor: u64 = env!("CARGO_PKG_VERSION_MINOR").parse().unwrap();
        let patch: u64 = env!("CARGO_PKG_VERSION_PATCH").parse().unwrap();
        assert_eq!(
            framework_version_code(),
            major * 1_000_000 + minor * 1_000 + patch
        );
    }

    #[test]
    fn framework_version_has_three_dot_separated_parts() {
        let parts: Vec<&str> = FRAMEWORK_VERSION.split('.').collect();
        assert_eq!(parts.len(), 3, "{FRAMEWORK_VERSION}");
    }
}
