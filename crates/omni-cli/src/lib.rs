//! The `rai` CLI as a library, so its command wiring and adapter
//! registration can be exercised directly from integration tests (not only
//! black-box through the compiled binary) — see
//! `docs/decisions/0004-cli-lib-split.md` for why.

pub mod adapters;
pub mod commands;
pub mod devrun;
pub mod diag_print;
pub mod http;
pub mod orchestrator;
pub mod registry;

use clap::{Parser, Subcommand};
use std::env;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "rai",
    version,
    about = "OmniForge: one project spec, multiple build targets."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Scaffold a new OmniForge project in a new directory.
    Create {
        name: String,
        /// This project's own author, recorded in omni.yaml's
        /// metadata.author, PROJECT_INFO.md, and omniforge.lock. Does not
        /// affect OmniForge's own framework-creator attribution, which
        /// always credits Shariful Islam Raiyan separately.
        #[arg(long)]
        author: Option<String>,
    },
    /// Validate the project configuration, components, and resolution for enabled targets.
    Check {
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect available adapters.
    Adapter {
        #[command(subcommand)]
        action: AdapterAction,
    },
    /// Check the local environment and adapter toolchain requirements.
    Doctor,
    /// Build one target (e.g. "web", "backend") or "all" enabled targets.
    Build {
        target: String,
        /// Accept a build where some enabled targets have no available adapter.
        #[arg(long)]
        allow_partial: bool,
    },
    /// Build and serve one or more targets locally, managing any backend
    /// dev server as a real, supervised process. Omit targets to run
    /// every enabled target that supports a dev workflow.
    Dev {
        targets: Vec<String>,
        /// Override a target's dev port: NAME=PORT. Repeatable.
        #[arg(long = "port", value_name = "TARGET=PORT")]
        port: Vec<String>,
    },
    /// Run real tests for one or more targets: an explicit `test:` command
    /// from rai.yaml, or (absent that) an auto-detected real test-runner
    /// convention for the target's toolchain (cargo test, go test, npm
    /// test, pytest/unittest). Omit targets to test every enabled target.
    Test {
        targets: Vec<String>,
        #[arg(long)]
        json: bool,
        /// Override every target's configured/default timeout, in seconds.
        #[arg(long)]
        timeout_secs: Option<u64>,
    },
    /// Archive an already-built target's output directory into a single
    /// distributable .zip file (dist/<target>.zip). Run 'rai build
    /// <target>' first.
    Package { target: String },
    /// Remove the project's build output directory.
    Clean,
    /// Real, honest technical-SEO checks against an already-built target's
    /// output. Never a ranking guarantee -- see docs/seo.md.
    Seo {
        #[command(subcommand)]
        action: SeoAction,
    },
    /// Game-engine orchestration (Godot today; Unreal is detection/design
    /// only -- see docs/game-development/overview.md).
    Game {
        #[command(subcommand)]
        action: GameAction,
    },
    /// Inspect or maintain this project's OmniForge version provenance
    /// (omniforge.lock) -- see docs/versioning.md.
    Project {
        #[command(subcommand)]
        action: ProjectAction,
    },
}

#[derive(Subcommand)]
pub enum ProjectAction {
    /// Show this project's full provenance and compatibility status.
    Info {
        #[arg(long)]
        json: bool,
    },
    /// Print just the version fields: the OmniForge version that created
    /// this project, and the version of the CLI running now.
    Version {
        #[arg(long)]
        json: bool,
    },
    /// Check this project's omniforge.lock for compatibility with the
    /// installed rai. Distinct from the top-level 'rai doctor', which
    /// checks the environment's toolchains, not a project's provenance.
    Doctor,
    /// Back-fill a missing omniforge.lock for a project that predates
    /// version-provenance tracking. A no-op (and never destructive) if a
    /// compatible lock file already exists.
    Upgrade,
}

#[derive(Subcommand)]
pub enum GameAction {
    /// Scaffold a minimal game project (game.yaml + a real minimal Godot
    /// project) in the current rai project.
    Init,
    /// Schema- and structurally-validate the configured game project
    /// (no engine binary required).
    Validate {
        #[arg(long)]
        json: bool,
    },
    /// List every compiled-in game engine adapter, its declared
    /// capabilities, and whether it's actually installed on this
    /// machine.
    Engines {
        #[arg(long)]
        json: bool,
    },
    /// Check whether this project's configured engine is actually
    /// installed and usable.
    Doctor,
    /// Launch the real engine editor for this project.
    Dev,
    /// Validate, import assets, and export a real build for one
    /// platform ("android" or "windows").
    Build {
        platform: String,
        #[arg(long)]
        release: bool,
    },
    /// Shortcut for 'rai game build android'.
    Export {
        #[command(subcommand)]
        action: GameExportAction,
    },
    /// Run this game project's configured test command, if any.
    Test,
    /// Print a real summary of the loaded game project.
    Info {
        #[arg(long)]
        json: bool,
    },
    /// Real filesystem inspection of the declared assets directory
    /// (file count, total size, budget check).
    Assets {
        #[arg(long)]
        json: bool,
    },
    /// List real starter templates shipped in this repository.
    Templates {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
pub enum GameExportAction {
    Android {
        #[arg(long)]
        release: bool,
    },
    Windows {
        #[arg(long)]
        release: bool,
    },
}

#[derive(Subcommand)]
pub enum SeoAction {
    /// Run SEO checks and exit non-zero if any fail -- usable as a CI gate.
    Check {
        target: String,
        #[arg(long)]
        json: bool,
    },
    /// Run the same checks, always exiting 0 -- informational only.
    Report {
        target: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
pub enum AdapterAction {
    /// List adapters available in this build.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Validate a third-party or in-progress adapter manifest on its own
    /// (schema + conformance) -- does not register, load, or execute it.
    Validate {
        path: std::path::PathBuf,
        #[arg(long)]
        json: bool,
    },
}

/// Parses `argv` and runs the matching command, returning a process exit
/// code. Shared by the real `main()` and anything (tests, future
/// embedders) that wants to drive the CLI without spawning a subprocess.
pub fn run() -> ExitCode {
    let cli = Cli::parse();
    let cwd = match env::current_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: cannot determine current directory: {e}");
            return ExitCode::from(1);
        }
    };

    let code = match cli.command {
        Command::Create { name, author } => commands::create::run(&name, author.as_deref()),
        Command::Check { target, json } => commands::check::run(&cwd, target.as_deref(), json),
        Command::Adapter { action } => match action {
            AdapterAction::List { json } => commands::adapter_list::run(json),
            AdapterAction::Validate { path, json } => commands::adapter_validate::run(&path, json),
        },
        Command::Doctor => commands::doctor::run(),
        Command::Build {
            target,
            allow_partial,
        } => commands::build::run(&cwd, &target, allow_partial),
        Command::Dev { targets, port } => commands::dev::run(&cwd, &targets, &port),
        Command::Test {
            targets,
            json,
            timeout_secs,
        } => commands::test::run(&cwd, &targets, json, timeout_secs),
        Command::Package { target } => commands::package::run(&cwd, &target),
        Command::Clean => commands::clean::run(&cwd),
        Command::Seo { action } => match action {
            SeoAction::Check { target, json } => commands::seo::check(&cwd, &target, json),
            SeoAction::Report { target, json } => commands::seo::report(&cwd, &target, json),
        },
        Command::Game { action } => match action {
            GameAction::Init => commands::game::init(&cwd),
            GameAction::Validate { json } => commands::game::validate(&cwd, json),
            GameAction::Engines { json } => commands::game::engines(json),
            GameAction::Doctor => commands::game::doctor(&cwd),
            GameAction::Dev => commands::game::dev(&cwd),
            GameAction::Build { platform, release } => {
                commands::game::build(&cwd, &platform, release)
            }
            GameAction::Export { action } => match action {
                GameExportAction::Android { release } => {
                    commands::game::build(&cwd, "android", release)
                }
                GameExportAction::Windows { release } => {
                    commands::game::build(&cwd, "windows", release)
                }
            },
            GameAction::Test => commands::game::test(&cwd),
            GameAction::Info { json } => commands::game::info(&cwd, json),
            GameAction::Assets { json } => commands::game::assets(&cwd, json),
            GameAction::Templates { json } => commands::game::templates(json),
        },
        Command::Project { action } => match action {
            ProjectAction::Info { json } => commands::project::info(&cwd, json),
            ProjectAction::Version { json } => commands::project::version(&cwd, json),
            ProjectAction::Doctor => commands::project::doctor(&cwd),
            ProjectAction::Upgrade => commands::project::upgrade(&cwd),
        },
    };

    ExitCode::from(code as u8)
}
