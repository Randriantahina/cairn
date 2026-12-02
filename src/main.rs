use clap::Parser;

/// Governance and persistent memory for AI coding agents.
#[derive(Parser)]
#[command(name = "cairn", version, about)]
struct Cli {}

fn main() {
    let _cli = Cli::parse();
}
