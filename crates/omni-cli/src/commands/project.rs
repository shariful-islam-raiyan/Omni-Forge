//! `rai project info|version|doctor|upgrade`: inspect and maintain a
//! project's OmniForge version provenance (`omniforge.lock`). Distinct
//! from the top-level `rai doctor`, which checks the *environment*
//! (toolchains), not a specific project's recorded provenance.

use omni_core::loader;
use omni_core::spec::ProjectLock;
use std::path::Path;

fn find_lock(cwd: &Path) -> Result<(std::path::PathBuf, Option<ProjectLock>), i32> {
    let root = match loader::find_project_root(cwd) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return Err(1);
        }
    };
    match loader::load_project_lock(&root) {
        Ok(lock) => Ok((root, lock)),
        Err(e) => {
            eprintln!("error: {e}");
            Err(1)
        }
    }
}

pub fn info(cwd: &Path, json: bool) -> i32 {
    let (_root, lock) = match find_lock(cwd) {
        Ok(ok) => ok,
        Err(code) => return code,
    };

    let Some(lock) = lock else {
        if json {
            println!(
                "{}",
                serde_json::json!({
                    "found": false,
                    "installed_cli_version": omni_core::version::FRAMEWORK_VERSION,
                })
            );
        } else {
            println!("No omniforge.lock found for this project.");
            println!("It was likely created before version-provenance tracking was added, or the");
            println!("file was removed. Run 'rai project upgrade' to add one.");
            println!();
            println!(
                "Installed OmniForge (rai) version: {}",
                omni_core::version::FRAMEWORK_VERSION
            );
        }
        return 0;
    };

    let compatible = lock.is_schema_supported();
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "found": true,
                "lock": lock,
                "installed_cli_version": omni_core::version::FRAMEWORK_VERSION,
                "installed_cli_version_code": omni_core::version::framework_version_code(),
                "compatible": compatible,
            }))
            .unwrap_or_default()
        );
    } else {
        println!("Project: {}", lock.project_name);
        if !lock.project_author.is_empty() {
            println!("Author: {}", lock.project_author);
        }
        println!("Project ID: {}", lock.project_id);
        println!("Created at: {}", lock.created_at);
        println!();
        println!(
            "Created with: {} ({}) v{} (code {})",
            lock.framework, lock.cli, lock.framework_version, lock.framework_version_code
        );
        println!(
            "Installed:    {} v{} (code {})",
            omni_core::version::FRAMEWORK_NAME,
            omni_core::version::FRAMEWORK_VERSION,
            omni_core::version::framework_version_code()
        );
        println!("Project schema version: {}", lock.project_schema_version);
        println!();
        if compatible {
            println!("Compatible with this installed rai.");
        } else {
            println!(
                "INCOMPATIBLE: this project's schema (v{}) is newer than this rai understands (v{}).",
                lock.project_schema_version,
                omni_core::spec::CURRENT_PROJECT_SCHEMA_VERSION
            );
            println!("  suggestion: upgrade rai before working on this project.");
        }
    }
    0
}

pub fn version(cwd: &Path, json: bool) -> i32 {
    let (_root, lock) = match find_lock(cwd) {
        Ok(ok) => ok,
        Err(code) => return code,
    };

    let installed = omni_core::version::FRAMEWORK_VERSION;
    let installed_code = omni_core::version::framework_version_code();

    if json {
        println!(
            "{}",
            serde_json::json!({
                "installed_cli_version": installed,
                "installed_cli_version_code": installed_code,
                "created_with_version": lock.as_ref().map(|l| l.framework_version.clone()),
                "created_with_version_code": lock.as_ref().map(|l| l.framework_version_code),
            })
        );
    } else {
        println!("Installed rai version: {installed} (code {installed_code})");
        match &lock {
            Some(l) => println!(
                "Project created with:  {} (code {})",
                l.framework_version, l.framework_version_code
            ),
            None => println!("Project created with:  unknown (no omniforge.lock found)"),
        }
    }
    0
}

pub fn doctor(cwd: &Path) -> i32 {
    let (_root, lock) = match find_lock(cwd) {
        Ok(ok) => ok,
        Err(code) => return code,
    };

    println!("OmniForge project provenance check\n");
    println!(
        "Installed rai: {} (code {})",
        omni_core::version::FRAMEWORK_VERSION,
        omni_core::version::framework_version_code()
    );

    match lock {
        None => {
            println!(
                "omniforge.lock: NOT FOUND (legacy project, or manually removed -- run 'rai project upgrade' to add one)"
            );
            0
        }
        Some(lock) => {
            println!(
                "omniforge.lock: found (created with v{}, schema v{})",
                lock.framework_version, lock.project_schema_version
            );
            if lock.is_schema_supported() {
                println!("Compatibility: OK");
                0
            } else {
                println!(
                    "Compatibility: FAILED -- this project's schema (v{}) is newer than this rai supports (v{})",
                    lock.project_schema_version,
                    omni_core::spec::CURRENT_PROJECT_SCHEMA_VERSION
                );
                1
            }
        }
    }
}

pub fn upgrade(cwd: &Path) -> i32 {
    let root = match loader::find_project_root(cwd) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };

    let existing = match loader::load_project_lock(&root) {
        Ok(lock) => lock,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };

    if let Some(lock) = existing {
        if lock.is_schema_supported() {
            println!(
                "omniforge.lock is already present and up to date (schema v{}, created with v{}).",
                lock.project_schema_version, lock.framework_version
            );
            println!("Nothing to upgrade.");
            return 0;
        }
        eprintln!(
            "error: this project's omniforge.lock reports schema v{}, newer than this rai supports (v{}).",
            lock.project_schema_version,
            omni_core::spec::CURRENT_PROJECT_SCHEMA_VERSION
        );
        eprintln!("  suggestion: upgrade rai itself before running 'rai project upgrade' here.");
        return 1;
    }

    // No existing lock: this is a project that predates version-provenance
    // tracking. Back-fill one, but never claim to know the project's real
    // original creation time -- stamp it with "now" and say so plainly.
    let (loaded, _diags) = match loader::load_project(&root) {
        Ok(ok) => ok,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let project_author = loaded
        .file
        .project
        .metadata
        .as_ref()
        .and_then(|m| m.author.clone())
        .unwrap_or_default();
    let lock = ProjectLock::new(&loaded.file.project.name, &project_author);

    if let Err(e) = loader::write_project_lock(&root, &lock) {
        eprintln!("error: failed to write omniforge.lock: {e}");
        return 1;
    }

    println!("Created omniforge.lock for '{}'.", lock.project_name);
    println!("Note: this project predated version-provenance tracking, so 'created_at' records");
    println!("today's date, not this project's real original creation date.");
    0
}
