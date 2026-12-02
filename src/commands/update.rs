//! `cairn update`: refreshes the managed files from the embedded templates.
//!
//! Only `AGENTS.md` and `.cairn/skills/` are rewritten. `.cairn/PROJECT.md`,
//! `.cairn/MEMORY.md` and `.cairn/history/` hold project data and are never touched.

use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};

use super::{report, skills, template, write_managed, AGENTS_FILE, CAIRN_DIR, SKILLS_DIR};

/// Updates the managed files of the repository rooted at `root`.
pub fn run(root: &Path) -> Result<()> {
    if !root.join(CAIRN_DIR).is_dir() {
        bail!("no {CAIRN_DIR}/ directory here: run `cairn init` first");
    }

    report(
        write_managed(&root.join(AGENTS_FILE), &template(AGENTS_FILE)?)?,
        AGENTS_FILE,
    );

    let skills_dir = root.join(SKILLS_DIR);
    fs::create_dir_all(&skills_dir)
        .with_context(|| format!("cannot create {}", skills_dir.display()))?;
    for (name, data) in skills() {
        let relative = format!("{SKILLS_DIR}/{name}");
        report(write_managed(&root.join(&relative), &data)?, &relative);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::init::{self, InitOptions};
    use crate::commands::{HISTORY_DIR, MEMORY_FILE, PROJECT_FILE};
    use tempfile::TempDir;

    fn initialized() -> TempDir {
        let dir = TempDir::new().unwrap();
        init::run(dir.path(), InitOptions::default()).unwrap();
        dir
    }

    fn read(dir: &TempDir, path: &str) -> String {
        fs::read_to_string(dir.path().join(path)).unwrap()
    }

    #[test]
    fn fails_outside_an_initialized_repository() {
        let dir = TempDir::new().unwrap();
        let err = run(dir.path()).unwrap_err();
        assert!(err.to_string().contains("cairn init"));
    }

    #[test]
    fn restores_agents_md() {
        let dir = initialized();
        fs::write(dir.path().join(AGENTS_FILE), "stale").unwrap();
        run(dir.path()).unwrap();
        assert!(read(&dir, AGENTS_FILE).contains("Mandatory TDD Workflow"));
    }

    #[test]
    fn restores_and_recreates_skills() {
        let dir = initialized();
        let commit = format!("{SKILLS_DIR}/commit.md");
        let grill = format!("{SKILLS_DIR}/grill-me.md");
        fs::write(dir.path().join(&commit), "stale").unwrap();
        fs::remove_file(dir.path().join(&grill)).unwrap();

        run(dir.path()).unwrap();

        assert!(read(&dir, &commit).contains("Conventional Commits"));
        assert!(dir.path().join(&grill).is_file());
    }

    #[test]
    fn never_touches_project_memory_or_history() {
        let dir = initialized();
        fs::write(dir.path().join(PROJECT_FILE), "my project").unwrap();
        fs::write(dir.path().join(MEMORY_FILE), "my memory").unwrap();
        let archive = format!("{HISTORY_DIR}/2026-01-01.md");
        fs::write(dir.path().join(&archive), "my history").unwrap();

        run(dir.path()).unwrap();

        assert_eq!(read(&dir, PROJECT_FILE), "my project");
        assert_eq!(read(&dir, MEMORY_FILE), "my memory");
        assert_eq!(read(&dir, &archive), "my history");
    }

    #[test]
    fn does_not_recreate_missing_project_or_memory() {
        let dir = initialized();
        fs::remove_file(dir.path().join(PROJECT_FILE)).unwrap();
        fs::remove_file(dir.path().join(MEMORY_FILE)).unwrap();

        run(dir.path()).unwrap();

        assert!(!dir.path().join(PROJECT_FILE).exists());
        assert!(!dir.path().join(MEMORY_FILE).exists());
    }
}
