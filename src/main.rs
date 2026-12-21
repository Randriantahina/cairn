mod commands;

use std::env;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::Colorize;

use commands::ask::{self, Prompter, Terminal};
use commands::detect::{self, Stack};
use commands::init::{Architecture, InitOptions};
use commands::{packs, permissions, PROJECT_FILE};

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
        /// Architecture written to .cairn/PROJECT.md; read from the code or asked when omitted.
        #[arg(long, value_enum)]
        arch: Option<Architecture>,
        /// Stacks to install, without the question; added to the ones already installed.
        #[arg(long, value_enum, value_delimiter = ',')]
        stack: Vec<Stack>,
        /// Let Claude Code run the stacks' tests and linters without asking.
        #[arg(long)]
        permissions: bool,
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
            stack,
            permissions,
            private_history,
            no_hooks,
        } => {
            println!("{}", "cairn init".bold());
            let answers = questions(&root, arch, stack, permissions)?;
            commands::init::run(
                &root,
                InitOptions {
                    private_history,
                    no_hooks,
                    ..answers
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

/// Asks on a terminal what the flags did not say; elsewhere, falls back to what the code shows.
fn questions(
    root: &Path,
    arch: Option<Architecture>,
    stack: Vec<Stack>,
    permissions: bool,
) -> Result<InitOptions> {
    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();
    let installed = packs::installed(root);
    let mut known = installed.clone();
    if stack.is_empty() {
        known.extend(detect::stacks(root).stacks);
    } else {
        known.extend(&stack);
    }
    known.sort();
    known.dedup();

    let stacks = if interactive && stack.is_empty() {
        ask::stacks(&mut Terminal, &known)?
    } else {
        known
    };

    let arch = match arch {
        Some(arch) => arch,
        // An existing PROJECT.md is never rewritten: there is nothing to ask.
        None if root.join(PROJECT_FILE).exists() => Architecture::Default,
        None if interactive => {
            ask::architecture(&mut Terminal, &stacks, detect::architecture(root))?
        }
        None => detect::architecture(root).unwrap_or_default(),
    };

    let commands = permissions::rules(root, &stacks);
    let permissions = permissions
        || (interactive
            && !commands.is_empty()
            && Terminal.confirm(&format!(
                "Let Claude Code run these without asking? {}",
                commands.join(" ")
            ))?);

    Ok(InitOptions {
        arch,
        stacks: Some(stacks),
        permissions,
        ..InitOptions::default()
    })
}
