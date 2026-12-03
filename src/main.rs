mod commands;

use std::env;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::Colorize;

use commands::init::{Architecture, InitOptions};

/// Governance and persistent memory for AI coding agents.
#[derive(Parser)]
#[command(name = "cairn", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Install AGENTS.md, CLAUDE.md, .cairn/ memory and skills in the current repository.
    Init {
        /// Architecture model written to .cairn/PROJECT.md.
        #[arg(long, value_enum, default_value_t = Architecture::Default)]
        arch: Architecture,
        /// Add .cairn/history/ to .gitignore.
        #[arg(long)]
        private_history: bool,
        /// Do not add the Claude Code Stop hook to .claude/settings.json.
        #[arg(long)]
        no_hooks: bool,
    },
    /// Refresh AGENTS.md and .cairn/skills/ from this binary. Never touches project data.
    Update,
    /// Agent hook entry points, called by Claude Code through .claude/settings.json.
    Hook {
        #[command(subcommand)]
        event: HookEvent,
    },
}

#[derive(Subcommand)]
enum HookEvent {
    /// After each agent response: ask for a memory update if code changed without one.
    Stop,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{} {err:#}", "error:".red().bold());
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let root = env::current_dir().context("cannot read the current directory")?;
    match cli.command {
        Command::Init {
            arch,
            private_history,
            no_hooks,
        } => {
            println!("{}", "cairn init".bold());
            commands::init::run(
                &root,
                InitOptions {
                    arch,
                    private_history,
                    no_hooks,
                },
            )?;
            println!(
                "{}",
                "Done. Start your agent: it will read AGENTS.md.".green()
            );
        }
        Command::Hook {
            event: HookEvent::Stop,
        } => commands::hook::run_stop()?,
        Command::Update => {
            println!("{}", "cairn update".bold());
            commands::update::run(&root)?;
            println!(
                "{}",
                "Done. PROJECT.md, MEMORY.md and history/ were not touched.".green()
            );
        }
    }
    Ok(())
}
