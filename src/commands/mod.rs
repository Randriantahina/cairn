//! CLI commands and the embedded template store they share.

pub mod agents;
pub mod ask;
pub mod detect;
pub mod hook;
pub mod init;
pub mod packs;
pub mod permissions;
pub mod update;

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use colored::Colorize;
use rust_embed::RustEmbed;

/// Every file under `templates/`, compiled into the binary.
#[derive(RustEmbed)]
#[folder = "templates/"]
pub struct Templates;

pub const CAIRN_DIR: &str = ".cairn";
pub const SKILLS_DIR: &str = ".cairn/skills";
pub const HISTORY_DIR: &str = ".cairn/history";
pub const AGENTS_FILE: &str = "AGENTS.md";
pub const CLAUDE_FILE: &str = "CLAUDE.md";
pub const PROJECT_FILE: &str = ".cairn/PROJECT.md";
pub const MEMORY_FILE: &str = ".cairn/MEMORY.md";

const SKILLS_PREFIX: &str = "skills/";

/// What happened to a file the CLI manages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Created,
    Updated,
    Unchanged,
    Kept,
    Removed,
}

impl Outcome {
    fn label(self) -> colored::ColoredString {
        match self {
            Self::Created => "created".green(),
            Self::Updated => "updated".yellow(),
            Self::Unchanged => "unchanged".dimmed(),
            Self::Kept => "kept".blue(),
            Self::Removed => "removed".red(),
        }
    }
}

/// Prints one aligned status line, e.g. `  created  AGENTS.md`.
pub fn report(outcome: Outcome, path: &str) {
    println!("  {:>9}  {path}", outcome.label());
}

/// Prints a non-fatal warning line.
pub fn warn(message: &str) {
    println!("  {:>9}  {message}", "warning".yellow());
}

/// Returns the bytes of an embedded template.
pub fn template(name: &str) -> Result<Vec<u8>> {
    Templates::get(name)
        .map(|file| file.data.into_owned())
        .with_context(|| format!("embedded template `{name}` is missing"))
}

/// Yields `(file_name, contents)` for every embedded skill.
pub fn skills() -> impl Iterator<Item = (String, Vec<u8>)> {
    Templates::iter().filter_map(|path| {
        let name = path.strip_prefix(SKILLS_PREFIX)?.to_owned();
        let data = Templates::get(&path)?.data.into_owned();
        Some((name, data))
    })
}

/// Writes `contents` to `path`, overwriting it when it differs.
pub fn write_managed(path: &Path, contents: &[u8]) -> Result<Outcome> {
    let outcome = match fs::read(path) {
        Ok(existing) if existing == contents => return Ok(Outcome::Unchanged),
        Ok(_) => Outcome::Updated,
        Err(_) => Outcome::Created,
    };
    fs::write(path, contents).with_context(|| format!("cannot write {}", path.display()))?;
    Ok(outcome)
}

/// Writes `contents` to `path` only when the file does not exist yet.
pub fn write_if_absent(path: &Path, contents: &[u8]) -> Result<Outcome> {
    if path.exists() {
        return Ok(Outcome::Kept);
    }
    fs::write(path, contents).with_context(|| format!("cannot write {}", path.display()))?;
    Ok(Outcome::Created)
}
