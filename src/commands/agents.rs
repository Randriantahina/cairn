//! Owns the two agent entry points: `AGENTS.md` and `CLAUDE.md`.
//!
//! Cairn's rules live in a marked block inside `AGENTS.md`, so a user's own
//! instructions around it survive `init` and `update`. `CLAUDE.md` is linked to
//! `AGENTS.md` when absent, or made to import it when it already exists.

use std::fs;
use std::io;
use std::path::Path;

use anyhow::{bail, Context, Result};

use super::{packs, template, Outcome, AGENTS_FILE, CLAUDE_FILE};

pub const START_MARKER: &str = "<!-- cairn:start -->";
pub const END_MARKER: &str = "<!-- cairn:end -->";
const CLAUDE_IMPORT: &str = "@AGENTS.md";
/// Present in every `AGENTS.md` written by cairn before markers existed (0.1.0, 0.1.1).
const LEGACY_SIGNATURE: &str = "Managed by `cairn`";

/// Writes cairn's rules into `AGENTS.md`, keeping any content outside the markers.
pub fn sync_agents(root: &Path) -> Result<Outcome> {
    let path = root.join(AGENTS_FILE);
    let existing = read_optional(&path)?;
    let rules = String::from_utf8(template(AGENTS_FILE)?).context("AGENTS.md is not UTF-8")?;
    let rules = with_guide_imports(root, rules);
    let rendered = render(existing.as_deref(), &rules)
        .with_context(|| format!("cannot update {}", path.display()))?;

    let outcome = match existing {
        None => Outcome::Created,
        Some(ref text) if *text == rendered => return Ok(Outcome::Unchanged),
        Some(_) => Outcome::Updated,
    };
    fs::write(&path, rendered).with_context(|| format!("cannot write {}", path.display()))?;
    Ok(outcome)
}

/// Appends one `@` import per installed guide, so Claude Code loads them with `AGENTS.md`.
fn with_guide_imports(root: &Path, mut rules: String) -> String {
    let guides = packs::installed(root);
    if guides.is_empty() {
        return rules;
    }
    rules.push_str("\n---\n\n## 5. Stack Guides\n\n");
    for stack in guides {
        rules.push_str(&format!(
            "@{}/{}.md\n",
            packs::STACKS_DIR,
            packs::name(stack)
        ));
    }
    rules
}

/// Links `CLAUDE.md -> AGENTS.md`, or makes an existing `CLAUDE.md` import it.
/// An existing symlink is left alone.
pub fn link_claude(root: &Path) -> Result<Outcome> {
    let path = root.join(CLAUDE_FILE);
    match path.symlink_metadata() {
        Ok(meta) if meta.file_type().is_symlink() => Ok(Outcome::Kept),
        Ok(_) => add_import(&path),
        Err(_) => create_link(&path),
    }
}

fn add_import(path: &Path) -> Result<Outcome> {
    let mut text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    if text.lines().any(|line| line.trim() == CLAUDE_IMPORT) {
        return Ok(Outcome::Kept);
    }
    if !text.is_empty() {
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push('\n');
    }
    text.push_str(CLAUDE_IMPORT);
    text.push('\n');
    fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))?;
    Ok(Outcome::Updated)
}

fn create_link(path: &Path) -> Result<Outcome> {
    if symlink(Path::new(AGENTS_FILE), path).is_err() {
        // Filesystems without symlinks get a one-line import instead.
        fs::write(path, format!("{CLAUDE_IMPORT}\n"))
            .with_context(|| format!("cannot write {}", path.display()))?;
    }
    Ok(Outcome::Created)
}

/// Returns `existing` with cairn's block set to `rules`.
///
/// - no file: the block alone;
/// - markers present: only the text between them is replaced;
/// - a legacy cairn file without markers: replaced by the block;
/// - any other file: the block is put first, the user's content kept after it.
fn render(existing: Option<&str>, rules: &str) -> Result<String> {
    let block = format!("{START_MARKER}\n{}\n{END_MARKER}\n", rules.trim_end());
    let Some(text) = existing else {
        return Ok(block);
    };

    match (text.find(START_MARKER), text.find(END_MARKER)) {
        (Some(start), Some(end)) if start < end => {
            let after = &text[end + END_MARKER.len()..];
            let after = after.strip_prefix('\n').unwrap_or(after);
            Ok(format!("{}{block}{after}", &text[..start]))
        }
        (None, None) if text.contains(LEGACY_SIGNATURE) => Ok(block),
        (None, None) => Ok(format!("{block}\n{text}")),
        _ => bail!(
            "unmatched `{START_MARKER}` / `{END_MARKER}` markers; fix them by hand, then run again"
        ),
    }
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err).with_context(|| format!("cannot read {}", path.display())),
    }
}

#[cfg(unix)]
fn symlink(target: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn symlink(target: &Path, link: &Path) -> io::Result<()> {
    std::os::windows::fs::symlink_file(target, link)
}

#[cfg(not(any(unix, windows)))]
fn symlink(_target: &Path, _link: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "symlinks unsupported",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    const RULES: &str = "# Rules\nBe strict.\n";

    fn block() -> String {
        format!("{START_MARKER}\n{RULES}{END_MARKER}\n")
    }

    fn read(dir: &TempDir, path: &str) -> String {
        fs::read_to_string(dir.path().join(path)).unwrap()
    }

    // --- render: pure merge logic -------------------------------------------

    #[test]
    fn render_creates_the_block_when_the_file_is_absent() {
        assert_eq!(render(None, RULES).unwrap(), block());
    }

    #[test]
    fn render_puts_the_block_before_existing_user_content() {
        let merged = render(Some("# My project\nUse pnpm.\n"), RULES).unwrap();
        assert_eq!(merged, format!("{}\n# My project\nUse pnpm.\n", block()));
    }

    #[test]
    fn render_replaces_only_the_marked_block() {
        let existing =
            format!("# Mine\n\n{START_MARKER}\nold rules\n{END_MARKER}\n\nMore of mine.\n");
        let merged = render(Some(&existing), RULES).unwrap();
        assert_eq!(merged, format!("# Mine\n\n{}\nMore of mine.\n", block()));
    }

    #[test]
    fn render_is_idempotent() {
        let once = render(Some("# Mine\n"), RULES).unwrap();
        assert_eq!(render(Some(&once), RULES).unwrap(), once);
    }

    #[test]
    fn render_replaces_a_legacy_unmarked_cairn_file() {
        let legacy = "# AGENTS.md\n\nManaged by `cairn`. Do not edit.\nold rules\n";
        assert_eq!(render(Some(legacy), RULES).unwrap(), block());
    }

    #[test]
    fn render_refuses_an_unmatched_marker() {
        let broken = format!("{START_MARKER}\nrules without end\n");
        assert!(render(Some(&broken), RULES).is_err());
        let reversed = format!("{END_MARKER}\n{START_MARKER}\n");
        assert!(render(Some(&reversed), RULES).is_err());
    }

    // --- sync_agents: filesystem behavior -----------------------------------

    #[test]
    fn sync_agents_creates_agents_md() {
        let dir = TempDir::new().unwrap();
        assert_eq!(sync_agents(dir.path()).unwrap(), Outcome::Created);
        let text = read(&dir, AGENTS_FILE);
        assert!(text.starts_with(START_MARKER));
        assert!(text.contains("Mandatory TDD Workflow"));
    }

    #[test]
    fn sync_agents_keeps_existing_user_instructions() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join(AGENTS_FILE),
            "# Team rules\nNever touch billing/.\n",
        )
        .unwrap();

        assert_eq!(sync_agents(dir.path()).unwrap(), Outcome::Updated);

        let text = read(&dir, AGENTS_FILE);
        assert!(text.contains("Never touch billing/."));
        assert!(text.contains("Mandatory TDD Workflow"));
        assert_eq!(sync_agents(dir.path()).unwrap(), Outcome::Unchanged);
    }

    #[test]
    fn sync_agents_leaves_a_broken_file_untouched() {
        let dir = TempDir::new().unwrap();
        let broken = format!("mine\n{START_MARKER}\n");
        fs::write(dir.path().join(AGENTS_FILE), &broken).unwrap();
        assert!(sync_agents(dir.path()).is_err());
        assert_eq!(read(&dir, AGENTS_FILE), broken);
    }

    // --- link_claude ---------------------------------------------------------

    #[cfg(unix)]
    #[test]
    fn link_claude_creates_a_symlink_when_absent() {
        let dir = TempDir::new().unwrap();
        assert_eq!(link_claude(dir.path()).unwrap(), Outcome::Created);
        let link = dir.path().join(CLAUDE_FILE);
        assert_eq!(fs::read_link(link).unwrap(), Path::new(AGENTS_FILE));
    }

    #[test]
    fn link_claude_adds_the_import_to_an_existing_file() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join(CLAUDE_FILE),
            "# Claude notes\nRun make test.",
        )
        .unwrap();

        assert_eq!(link_claude(dir.path()).unwrap(), Outcome::Updated);

        assert_eq!(
            read(&dir, CLAUDE_FILE),
            "# Claude notes\nRun make test.\n\n@AGENTS.md\n"
        );
    }

    #[test]
    fn link_claude_keeps_a_file_that_already_imports_agents_md() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join(CLAUDE_FILE), "@AGENTS.md\n\nMore notes.\n").unwrap();
        assert_eq!(link_claude(dir.path()).unwrap(), Outcome::Kept);
        assert_eq!(read(&dir, CLAUDE_FILE), "@AGENTS.md\n\nMore notes.\n");
    }

    #[cfg(unix)]
    #[test]
    fn link_claude_keeps_an_existing_symlink() {
        let dir = TempDir::new().unwrap();
        std::os::unix::fs::symlink("elsewhere.md", dir.path().join(CLAUDE_FILE)).unwrap();
        assert_eq!(link_claude(dir.path()).unwrap(), Outcome::Kept);
        assert_eq!(
            fs::read_link(dir.path().join(CLAUDE_FILE)).unwrap(),
            Path::new("elsewhere.md")
        );
    }

    #[test]
    fn embedded_rules_are_wrapped_once() {
        let rules = String::from_utf8(template(AGENTS_FILE).unwrap()).unwrap();
        assert!(
            !rules.contains(START_MARKER),
            "template must not embed markers"
        );
    }

    #[test]
    fn current_rules_are_not_mistaken_for_a_legacy_file() {
        // Otherwise a user who deletes the markers would lose their own content.
        let rules = String::from_utf8(template(AGENTS_FILE).unwrap()).unwrap();
        assert!(!rules.contains(LEGACY_SIGNATURE));
    }
}
