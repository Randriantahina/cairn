//! `cairn init`: installs cairn's rules, memory and skills into a repository.

use std::fs;
use std::io;
use std::path::Path;

use anyhow::{Context, Result};
use clap::ValueEnum;

use super::detect::{self, Stack};
use super::packs;
use super::permissions;
use super::{
    agents, hook, report, skills, template, warn, write_if_absent, write_managed, Outcome,
    AGENTS_FILE, CAIRN_DIR, CLAUDE_FILE, HISTORY_DIR, MEMORY_FILE, PROJECT_FILE, SKILLS_DIR,
};

const GITIGNORE_FILE: &str = ".gitignore";
const HISTORY_IGNORE_ENTRY: &str = ".cairn/history/";

/// Macro architecture written to `.cairn/PROJECT.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Architecture {
    /// Follow the existing layout, or ask when the repository is empty or ambiguous.
    #[default]
    Default,
    /// Domain-Driven Design with isolated bounded contexts.
    Ddd,
    /// Ports & Adapters.
    Hexagonal,
    /// Model-View-ViewModel.
    Mvvm,
    /// The framework's own MVC conventions.
    Mvc,
    /// Controller, Service, Repository, Model.
    Layered,
    /// Feature-first Clean Architecture: data, domain, presentation.
    Clean,
}

impl Architecture {
    fn template(self) -> &'static str {
        match self {
            Self::Default => "architectures/default.md",
            Self::Ddd => "architectures/ddd.md",
            Self::Hexagonal => "architectures/hexagonal.md",
            Self::Mvvm => "architectures/mvvm.md",
            Self::Mvc => "architectures/mvc.md",
            Self::Layered => "architectures/layered.md",
            Self::Clean => "architectures/clean.md",
        }
    }
}

/// Options for `cairn init`.
#[derive(Debug, Clone, Default)]
pub struct InitOptions {
    /// The chosen stacks; `None` keeps the installed ones and adds the detected ones.
    pub stacks: Option<Vec<Stack>>,
    /// Allow the stacks' test and lint commands in `.claude/settings.json`.
    pub permissions: bool,
    pub arch: Architecture,
    pub private_history: bool,
    /// Skip the Claude Code `Stop` hook in `.claude/settings.json`.
    pub no_hooks: bool,
}

/// Installs cairn into the repository rooted at `root`.
pub fn run(root: &Path, options: InitOptions) -> Result<()> {
    create_dirs(root)?;

    let mut detected = detect::stacks(root);
    if let Some(chosen) = &options.stacks {
        detected.stacks.clone_from(chosen);
        packs::remove_unchosen(root, chosen)?;
    }
    report(
        write_if_absent(&root.join(PROJECT_FILE), &project(options.arch, &detected)?)?,
        PROJECT_FILE,
    );
    report(
        write_if_absent(&root.join(MEMORY_FILE), &template("MEMORY.md")?)?,
        MEMORY_FILE,
    );

    // The guides first: AGENTS.md imports the ones that are installed.
    packs::sync_stacks(root, &detected.stacks)?;
    report(agents::sync_agents(root)?, AGENTS_FILE);
    report(agents::link_claude(root)?, CLAUDE_FILE);

    for (name, data) in skills() {
        let relative = format!("{SKILLS_DIR}/{name}");
        report(write_managed(&root.join(&relative), &data)?, &relative);
    }

    if let Err(err) = packs::sync_claude_skills(root) {
        warn(&format!("skipped the Claude Code skills: {err:#}"));
    }

    if options.permissions {
        let mut stacks = packs::installed(root);
        stacks.sort();
        match permissions::install(root, &stacks) {
            Ok(outcome) => report(outcome, hook::SETTINGS_FILE),
            Err(err) => warn(&format!("skipped the permissions: {err:#}")),
        }
    }

    if options.private_history {
        report(ignore_history(root)?, GITIGNORE_FILE);
    }

    if !options.no_hooks {
        // A broken settings file must not undo the rest of the install.
        match hook::install(root) {
            Ok(outcome) => report(outcome, hook::SETTINGS_FILE),
            Err(err) => warn(&format!("skipped the Claude Code hook: {err:#}")),
        }
    }
    Ok(())
}

/// The first `PROJECT.md`: the architecture, then what was detected.
fn project(arch: Architecture, detected: &detect::Detected) -> Result<Vec<u8>> {
    let mut text = template(arch.template())?;
    if !detected.stacks.is_empty() {
        let stacks: Vec<String> = detected.stacks.iter().map(|&s| packs::name(s)).collect();
        let mut section = format!("\n## Stack\n\n- Stacks: {}\n", stacks.join(", "));
        if !detected.tools.is_empty() {
            section.push_str(&format!("- Tools: {}\n", detected.tools.join(", ")));
        }
        text.extend_from_slice(section.as_bytes());
    }
    Ok(text)
}

fn create_dirs(root: &Path) -> Result<()> {
    for dir in [CAIRN_DIR, SKILLS_DIR, HISTORY_DIR] {
        let path = root.join(dir);
        fs::create_dir_all(&path).with_context(|| format!("cannot create {}", path.display()))?;
    }
    write_if_absent(&root.join(HISTORY_DIR).join(".gitkeep"), b"")?;
    Ok(())
}

/// Appends `.cairn/history/` to `.gitignore` unless it is already listed.
fn ignore_history(root: &Path) -> Result<Outcome> {
    let path = root.join(GITIGNORE_FILE);
    let current = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => None,
        Err(err) => return Err(err).with_context(|| format!("cannot read {}", path.display())),
    };

    let already = current.as_deref().is_some_and(|text| {
        text.lines()
            .map(str::trim)
            .any(|line| line == HISTORY_IGNORE_ENTRY || line == ".cairn/history")
    });
    if already {
        return Ok(Outcome::Unchanged);
    }

    let mut text = current.clone().unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(HISTORY_IGNORE_ENTRY);
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))?;

    Ok(if current.is_some() {
        Outcome::Updated
    } else {
        Outcome::Created
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn init(options: InitOptions) -> TempDir {
        let dir = TempDir::new().unwrap();
        run(dir.path(), options).unwrap();
        dir
    }

    fn read(dir: &TempDir, path: &str) -> String {
        fs::read_to_string(dir.path().join(path)).unwrap()
    }

    #[test]
    fn creates_cairn_directories_with_gitkeep() {
        let dir = init(InitOptions::default());
        assert!(dir.path().join(CAIRN_DIR).is_dir());
        assert!(dir.path().join(SKILLS_DIR).is_dir());
        assert!(dir.path().join(HISTORY_DIR).join(".gitkeep").is_file());
    }

    #[test]
    fn extracts_agents_md_at_root() {
        let dir = init(InitOptions::default());
        assert!(read(&dir, AGENTS_FILE).contains("Mandatory TDD Workflow"));
    }

    #[cfg(unix)]
    #[test]
    fn links_claude_md_to_agents_md() {
        let dir = init(InitOptions::default());
        let link = dir.path().join(CLAUDE_FILE);
        assert_eq!(fs::read_link(&link).unwrap(), Path::new(AGENTS_FILE));
        assert_eq!(read(&dir, CLAUDE_FILE), read(&dir, AGENTS_FILE));
    }

    // The four starting states of AGENTS.md / CLAUDE.md.

    #[test]
    fn existing_claude_md_only_is_kept_and_imports_agents_md() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join(CLAUDE_FILE), "# Claude notes\n").unwrap();

        run(dir.path(), InitOptions::default()).unwrap();

        let claude = read(&dir, CLAUDE_FILE);
        assert!(claude.starts_with("# Claude notes\n"));
        assert!(claude.contains("@AGENTS.md"));
        assert!(read(&dir, AGENTS_FILE).contains("Mandatory TDD Workflow"));
    }

    #[cfg(unix)]
    #[test]
    fn existing_agents_md_only_is_kept_and_linked() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join(AGENTS_FILE),
            "# Team rules\nNo ORM in jobs.\n",
        )
        .unwrap();

        run(dir.path(), InitOptions::default()).unwrap();

        let agents = read(&dir, AGENTS_FILE);
        assert!(agents.contains("No ORM in jobs."));
        assert!(agents.contains("Mandatory TDD Workflow"));
        assert_eq!(
            fs::read_link(dir.path().join(CLAUDE_FILE)).unwrap(),
            Path::new(AGENTS_FILE)
        );
    }

    #[test]
    fn existing_agents_and_claude_md_are_both_kept() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join(AGENTS_FILE), "Team rules.\n").unwrap();
        fs::write(dir.path().join(CLAUDE_FILE), "Claude notes.\n").unwrap();

        run(dir.path(), InitOptions::default()).unwrap();
        run(dir.path(), InitOptions::default()).unwrap();

        let agents = read(&dir, AGENTS_FILE);
        assert!(agents.contains("Team rules."));
        assert_eq!(agents.matches("<!-- cairn:start -->").count(), 1);
        let claude = read(&dir, CLAUDE_FILE);
        assert!(claude.contains("Claude notes."));
        assert_eq!(claude.matches("@AGENTS.md").count(), 1);
    }

    #[test]
    fn writes_default_architecture_by_default() {
        let dir = init(InitOptions::default());
        assert!(read(&dir, PROJECT_FILE).contains("Mode: auto-detect"));
    }

    #[test]
    fn writes_selected_architecture() {
        for (arch, mode) in [
            (Architecture::Ddd, "Mode: ddd"),
            (Architecture::Hexagonal, "Mode: hexagonal"),
            (Architecture::Mvvm, "Mode: mvvm"),
        ] {
            let dir = init(InitOptions {
                arch,
                ..InitOptions::default()
            });
            assert!(read(&dir, PROJECT_FILE).contains(mode), "{arch:?}");
        }
    }

    #[test]
    fn installs_the_guides_of_the_chosen_stacks() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("pubspec.yaml"), "name: app\n").unwrap();
        let options = InitOptions {
            stacks: Some(vec![Stack::Flutter, Stack::Rust]),
            ..InitOptions::default()
        };

        run(dir.path(), options).unwrap();

        assert!(dir.path().join(".cairn/stacks/flutter.md").is_file());
        assert!(dir.path().join(".cairn/stacks/rust.md").is_file());
        assert!(!dir.path().join(".cairn/stacks/laravel.md").exists());
        assert!(read(&dir, PROJECT_FILE).contains("Stacks: flutter, rust"));
        assert!(dir
            .path()
            .join(".claude/skills/cairn-commit/SKILL.md")
            .is_file());
    }

    #[test]
    fn detects_the_stacks_when_none_were_chosen() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("pubspec.yaml"), "name: app\n").unwrap();
        run(dir.path(), InitOptions::default()).unwrap();
        assert!(dir.path().join(".cairn/stacks/flutter.md").is_file());
    }

    #[test]
    fn a_new_choice_removes_the_unticked_guides() {
        let dir = TempDir::new().unwrap();
        for chosen in [Stack::Vue, Stack::React] {
            let options = InitOptions {
                stacks: Some(vec![chosen]),
                ..InitOptions::default()
            };
            run(dir.path(), options).unwrap();
        }
        assert!(dir.path().join(".cairn/stacks/react.md").is_file());
        assert!(!dir.path().join(".cairn/stacks/vue.md").exists());
    }

    #[test]
    fn adds_permissions_only_when_asked() {
        let dir = TempDir::new().unwrap();
        let mut options = InitOptions {
            stacks: Some(vec![Stack::Rust]),
            ..InitOptions::default()
        };
        run(dir.path(), options.clone()).unwrap();
        assert!(!read(&dir, hook::SETTINGS_FILE).contains("cargo test"));
        options.permissions = true;
        run(dir.path(), options).unwrap();
        assert!(read(&dir, hook::SETTINGS_FILE).contains("cargo test"));
    }

    #[test]
    fn agents_md_imports_exactly_the_installed_guides() {
        let dir = TempDir::new().unwrap();
        for chosen in [vec![Stack::Vue], vec![Stack::Laravel]] {
            let options = InitOptions {
                stacks: Some(chosen),
                ..InitOptions::default()
            };
            run(dir.path(), options).unwrap();
        }
        let agents = read(&dir, AGENTS_FILE);
        assert!(agents
            .lines()
            .any(|line| line == "@.cairn/stacks/laravel.md"));
        assert!(!agents.contains("@.cairn/stacks/vue.md"));
    }

    #[test]
    fn writes_memory_template() {
        let dir = init(InitOptions::default());
        assert!(read(&dir, MEMORY_FILE).contains("Active Memory"));
    }

    #[test]
    fn never_overwrites_project_and_memory() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(CAIRN_DIR)).unwrap();
        fs::write(dir.path().join(PROJECT_FILE), "my project").unwrap();
        fs::write(dir.path().join(MEMORY_FILE), "my memory").unwrap();

        run(
            dir.path(),
            InitOptions {
                arch: Architecture::Ddd,
                ..InitOptions::default()
            },
        )
        .unwrap();

        assert_eq!(read(&dir, PROJECT_FILE), "my project");
        assert_eq!(read(&dir, MEMORY_FILE), "my memory");
    }

    #[test]
    fn extracts_every_skill() {
        let dir = init(InitOptions::default());
        for skill in [
            "commit.md",
            "grill-me.md",
            "solid-patterns.md",
            "archive-session.md",
            "security-audit.md",
            "pr-review.md",
            "sql-perf.md",
        ] {
            assert!(dir.path().join(SKILLS_DIR).join(skill).is_file(), "{skill}");
        }
    }

    #[test]
    fn agents_md_routes_every_skill() {
        let agents = String::from_utf8(template(AGENTS_FILE).unwrap()).unwrap();
        for (name, _) in skills() {
            assert!(agents.contains(&format!("`{name}`")), "{name} not routed");
        }
    }

    #[test]
    fn memory_rules_never_depend_on_the_end_of_a_session() {
        let agents = String::from_utf8(template(AGENTS_FILE).unwrap()).unwrap();
        assert!(agents.contains("**When you complete a task**"));
        assert!(agents.contains(".cairn/history/YYYY-MM-DD.md"));
        assert!(!agents.contains("end of a work session"));
        assert!(agents.contains("a fresh code commit has no history entry"));
        let archive = String::from_utf8(template("skills/archive-session.md").unwrap()).unwrap();
        assert!(!archive.contains("end of a work session"));
    }

    #[test]
    fn commit_skill_guards_against_build_output() {
        let skill = String::from_utf8(template("skills/commit.md").unwrap()).unwrap();
        assert!(skill.contains("Check `.gitignore`"));
        assert!(skill.contains("`target/`"));
    }

    #[test]
    fn installs_the_claude_stop_hook_by_default() {
        let dir = init(InitOptions::default());
        let settings = read(&dir, hook::SETTINGS_FILE);
        assert!(settings.contains("cairn hook stop"));
    }

    #[test]
    fn skips_the_claude_stop_hook_with_no_hooks() {
        let dir = init(InitOptions {
            no_hooks: true,
            ..InitOptions::default()
        });
        assert!(!dir.path().join(hook::SETTINGS_FILE).exists());
    }

    #[test]
    fn a_broken_settings_file_does_not_stop_init() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".claude")).unwrap();
        fs::write(dir.path().join(hook::SETTINGS_FILE), "{ broken").unwrap();

        run(dir.path(), InitOptions::default()).unwrap();

        assert_eq!(read(&dir, hook::SETTINGS_FILE), "{ broken");
        assert!(dir.path().join(MEMORY_FILE).is_file());
    }

    #[test]
    fn leaves_gitignore_alone_without_private_history() {
        let dir = init(InitOptions::default());
        assert!(!dir.path().join(GITIGNORE_FILE).exists());
    }

    #[test]
    fn creates_gitignore_with_private_history() {
        let dir = init(InitOptions {
            private_history: true,
            ..InitOptions::default()
        });
        assert_eq!(read(&dir, GITIGNORE_FILE), ".cairn/history/\n");
    }

    #[test]
    fn appends_to_existing_gitignore_once() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join(GITIGNORE_FILE), "target").unwrap();
        let options = InitOptions {
            private_history: true,
            ..InitOptions::default()
        };

        run(dir.path(), options.clone()).unwrap();
        run(dir.path(), options).unwrap();

        assert_eq!(read(&dir, GITIGNORE_FILE), "target\n.cairn/history/\n");
    }

    #[test]
    fn is_idempotent() {
        let dir = init(InitOptions::default());
        run(dir.path(), InitOptions::default()).unwrap();
        assert!(read(&dir, AGENTS_FILE).contains("Session Startup"));
    }
}
