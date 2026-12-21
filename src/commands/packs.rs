//! Installs the stack guides of a repository and exposes cairn's skills to Claude Code.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::ValueEnum;

use super::detect::Stack;
use super::{report, skills, template, write_managed, Outcome, SKILLS_DIR};

pub const STACKS_DIR: &str = ".cairn/stacks";
/// Prefixed so a project's own Claude Code skills are never overwritten.
const CLAUDE_SKILLS_DIR: &str = ".claude/skills";

/// The command-line and file name of a stack.
pub fn name(stack: Stack) -> String {
    stack
        .to_possible_value()
        .map_or_else(String::new, |value| value.get_name().to_owned())
}

/// The stacks whose guide is in the repository.
pub fn installed(root: &Path) -> Vec<Stack> {
    Stack::value_variants()
        .iter()
        .copied()
        .filter(|&stack| guide_path(root, stack).is_file())
        .collect()
}

/// Removes the guides of the stacks the user did not choose.
pub fn remove_unchosen(root: &Path, chosen: &[Stack]) -> Result<()> {
    for stack in installed(root) {
        if !chosen.contains(&stack) {
            let path = guide_path(root, stack);
            fs::remove_file(&path).with_context(|| format!("cannot remove {}", path.display()))?;
            report(
                Outcome::Removed,
                &format!("{STACKS_DIR}/{}.md", name(stack)),
            );
        }
    }
    Ok(())
}

fn guide_path(root: &Path, stack: Stack) -> PathBuf {
    root.join(STACKS_DIR).join(format!("{}.md", name(stack)))
}

/// Writes the guide of every wanted or already installed stack into `.cairn/stacks/`.
pub fn sync_stacks(root: &Path, wanted: &[Stack]) -> Result<()> {
    let dir = root.join(STACKS_DIR);
    for &stack in Stack::value_variants() {
        let relative = format!("{STACKS_DIR}/{}.md", name(stack));
        if wanted.contains(&stack) || root.join(&relative).is_file() {
            fs::create_dir_all(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
            let guide = template(&format!("stacks/{}.md", name(stack)))?;
            report(write_managed(&root.join(&relative), &guide)?, &relative);
        }
    }
    Ok(())
}

/// Writes one `.claude/skills/cairn-<name>/SKILL.md` pointer per cairn skill.
pub fn sync_claude_skills(root: &Path) -> Result<()> {
    for (file, data) in skills() {
        let stem = file.trim_end_matches(".md");
        let text = String::from_utf8_lossy(&data);
        let trigger = text
            .lines()
            .find_map(|line| line.strip_prefix("Trigger:"))
            .with_context(|| format!("skill `{file}` has no `Trigger:` line"))?
            .trim()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        let relative = format!("{CLAUDE_SKILLS_DIR}/cairn-{stem}/SKILL.md");
        let path = root.join(&relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        let pointer = format!(
            "---\nname: cairn-{stem}\ndescription: \"Use when: {trigger}\"\n---\n\n\
             Read `{SKILLS_DIR}/{file}` and follow it.\n"
        );
        report(write_managed(&path, pointer.as_bytes())?, &relative);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{skills, template, AGENTS_FILE};
    use clap::ValueEnum;
    use std::fs;
    use tempfile::TempDir;

    fn guide(dir: &TempDir, name: &str) -> std::path::PathBuf {
        dir.path().join(format!(".cairn/stacks/{name}.md"))
    }

    #[test]
    fn installs_only_the_wanted_stacks() {
        let dir = TempDir::new().unwrap();
        sync_stacks(dir.path(), &[Stack::Laravel]).unwrap();
        assert!(guide(&dir, "laravel").is_file());
        assert!(!guide(&dir, "flutter").exists());
    }

    #[test]
    fn every_stack_has_a_guide() {
        let dir = TempDir::new().unwrap();
        sync_stacks(dir.path(), Stack::value_variants()).unwrap();
        for name in [
            "laravel", "flutter", "react", "vue", "tailwind", "shadcn", "rust",
        ] {
            assert!(guide(&dir, name).is_file(), "{name}");
        }
    }

    #[test]
    fn refreshes_an_installed_guide_that_is_no_longer_detected() {
        let dir = TempDir::new().unwrap();
        sync_stacks(dir.path(), &[Stack::Vue]).unwrap();
        fs::write(guide(&dir, "vue"), "stale").unwrap();
        sync_stacks(dir.path(), &[]).unwrap();
        assert_ne!(fs::read_to_string(guide(&dir, "vue")).unwrap(), "stale");
    }

    #[test]
    fn exposes_every_skill_to_claude_code() {
        let dir = TempDir::new().unwrap();
        sync_claude_skills(dir.path()).unwrap();
        for (name, _) in skills() {
            let stem = name.trim_end_matches(".md");
            let path = dir
                .path()
                .join(format!(".claude/skills/cairn-{stem}/SKILL.md"));
            let text = fs::read_to_string(path).unwrap();
            assert!(text.starts_with(&format!("---\nname: cairn-{stem}\ndescription: \"")));
            assert!(text.contains(&format!(".cairn/skills/{name}")));
        }
    }

    #[test]
    fn rules_guard_against_injections_and_weakened_tests() {
        let core = String::from_utf8(template(AGENTS_FILE).unwrap()).unwrap();
        assert!(core.contains("injection"));
        assert!(core.contains("Never weaken"));
        for name in ["laravel", "react", "vue", "flutter", "rust"] {
            let guide = String::from_utf8(template(&format!("stacks/{name}.md")).unwrap()).unwrap();
            assert!(guide.to_lowercase().contains("injection"), "{name}");
        }
    }

    #[test]
    fn the_core_rules_name_no_framework_and_impose_no_layer() {
        let core = String::from_utf8(template(AGENTS_FILE).unwrap()).unwrap();
        for word in ["Laravel", "Flutter", "Repositories", "DTO", "Eloquent"] {
            assert!(!core.contains(word), "core mentions {word}");
        }
        assert!(core.contains(".cairn/stacks/"));
    }
}
