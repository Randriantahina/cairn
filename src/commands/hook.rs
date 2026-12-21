//! Claude Code `Stop` hook: after every agent response, checks that code changes
//! are reflected in `.cairn/MEMORY.md`, and sends the agent back if not.
//!
//! Stateless: it compares the modification time of `MEMORY.md` with the files
//! git reports as changed and with the last commit. `install` wires the hook
//! into `.claude/settings.json`, keeping every other setting.

use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};

use super::{Outcome, AGENTS_FILE, CAIRN_DIR, CLAUDE_FILE, HISTORY_DIR, MEMORY_FILE};

pub const SETTINGS_FILE: &str = ".claude/settings.json";
/// Never blocks by accident: skipped where cairn is missing, and an older cairn without
/// `hook` exits 2 (Claude Code's "block" code), which `|| true` turns into a no-op.
pub const HOOK_COMMAND: &str =
    "if command -v cairn >/dev/null 2>&1; then cairn hook stop 2>/dev/null || true; fi";
const HOOK_SIGNATURE: &str = "cairn hook stop";
const MAX_LISTED: usize = 5;
/// Older commits are not checked for a history entry: they were dealt with, or made by hand.
const RECENT_COMMIT: Duration = Duration::from_secs(60 * 60);

/// Paths that are not project code: cairn's own files and agent settings.
fn is_excluded(path: &str) -> bool {
    path.starts_with(".cairn/")
        || path.starts_with(".claude/")
        || path == AGENTS_FILE
        || path == CLAUDE_FILE
}

/// Entry point of `cairn hook stop`: reads the hook event on stdin, prints a block decision if needed.
pub fn run_stop() -> Result<()> {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .context("cannot read the hook event")?;
    let fallback = std::env::current_dir().context("cannot read the current directory")?;
    if let Some(reason) = stop(&input, &fallback)? {
        println!("{}", json!({ "decision": "block", "reason": reason }));
    }
    Ok(())
}

/// Returns the reason to send the agent back, or `None` to let it stop.
pub fn stop(input: &str, fallback_cwd: &Path) -> Result<Option<String>> {
    let event: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    // The agent is already continuing because of this hook: never loop.
    if event["stop_hook_active"].as_bool() == Some(true) {
        return Ok(None);
    }
    let root = event["cwd"]
        .as_str()
        .map_or_else(|| fallback_cwd.to_path_buf(), Into::into);

    if !root.join(CAIRN_DIR).is_dir() {
        return Ok(None);
    }
    let Some(memory) = modified(&root.join(MEMORY_FILE)) else {
        return Ok(None);
    };
    let Some(status) = git(
        &root,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    ) else {
        return Ok(None);
    };
    let commit = last_commit(&root);

    let stale = stale_changes(&root, &status, memory, commit.as_ref());
    let missing = commit.filter(|commit| lacks_history(&root, commit));
    let reasons: Vec<String> = [
        (!stale.is_empty()).then(|| memory_reason(&stale)),
        missing.map(|commit| history_reason(&commit.sha)),
    ]
    .into_iter()
    .flatten()
    .collect();
    Ok((!reasons.is_empty()).then(|| format!("cairn: {}", reasons.join(" "))))
}

/// The last commit of the repository.
struct Commit {
    sha: String,
    time: SystemTime,
    files: Vec<String>,
}

impl Commit {
    fn touches_code(&self) -> bool {
        self.files.iter().any(|file| !is_excluded(file))
    }

    fn touches(&self, prefix: &str) -> bool {
        self.files.iter().any(|file| file.starts_with(prefix))
    }
}

fn last_commit(root: &Path) -> Option<Commit> {
    let log = git(root, &["log", "-1", "--format=%h %ct", "--name-only"])?;
    let mut lines = log.lines();
    let (sha, time) = lines.next()?.split_once(' ')?;
    Some(Commit {
        sha: sha.to_owned(),
        time: UNIX_EPOCH + Duration::from_secs(time.parse().ok()?),
        files: lines
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
    })
}

/// What changed after `MEMORY.md` was last written: changed files, then the last commit.
fn stale_changes(
    root: &Path,
    status: &str,
    memory: SystemTime,
    commit: Option<&Commit>,
) -> Vec<String> {
    let mut stale: Vec<String> = changed_paths(status)
        .into_iter()
        .filter(|path| !is_excluded(path))
        .filter(|path| modified(&root.join(path)).is_some_and(|time| time > memory))
        .collect();
    if let Some(commit) = commit.filter(|commit| commit_without_memory(commit, memory)) {
        stale.push(format!("last commit {}", commit.sha));
    }
    stale
}

/// Paths from `git status --porcelain=v1 -z`; renames and copies keep their new path.
fn changed_paths(status: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut entries = status.split('\0').filter(|entry| entry.len() > 3);
    while let Some(entry) = entries.next() {
        let (code, path) = entry.split_at(3);
        if code.contains('R') || code.contains('C') {
            entries.next(); // the original path follows a rename or copy
        }
        paths.push(path.to_owned());
    }
    paths
}

/// The commit is newer than `MEMORY.md`, changed code and left memory out.
/// Commit times have one-second precision, so `MEMORY.md` is compared at that precision.
fn commit_without_memory(commit: &Commit, memory: SystemTime) -> bool {
    commit.time > whole_seconds(memory)
        && commit.touches_code()
        && !commit.files.iter().any(|f| f == MEMORY_FILE)
}

/// A recent commit changed code, has no history file, and no history entry was written since.
fn lacks_history(root: &Path, commit: &Commit) -> bool {
    let recent = SystemTime::now()
        .duration_since(commit.time)
        .map_or(true, |age| age < RECENT_COMMIT);
    let written_since =
        last_history_write(root).is_some_and(|time| whole_seconds(time) >= commit.time);
    recent && commit.touches_code() && !commit.touches(HISTORY_DIR) && !written_since
}

/// The newest modification of a history entry, `.gitkeep` aside.
fn last_history_write(root: &Path) -> Option<SystemTime> {
    fs::read_dir(root.join(HISTORY_DIR))
        .ok()?
        .flatten()
        .filter(|entry| entry.file_name() != ".gitkeep")
        .filter_map(|entry| modified(&entry.path()))
        .max()
}

fn whole_seconds(time: SystemTime) -> SystemTime {
    let secs = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    UNIX_EPOCH + Duration::from_secs(secs)
}

fn memory_reason(stale: &[String]) -> String {
    let mut listed: Vec<&str> = stale.iter().take(MAX_LISTED).map(String::as_str).collect();
    if stale.len() > MAX_LISTED {
        listed.push("...");
    }
    format!(
        "Code changed after .cairn/MEMORY.md was last updated ({}). \
         Before ending your response, follow AGENTS.md section 4 (Memory): update \
         .cairn/MEMORY.md with the current state, and if a task is now complete, append \
         its entry to .cairn/history/YYYY-MM-DD.md. If nothing is worth recording, say so \
         in one line and stop.",
        listed.join(", ")
    )
}

fn history_reason(sha: &str) -> String {
    format!(
        "The last commit {sha} has no history entry. If it completes a task, append its \
         entry to .cairn/history/YYYY-MM-DD.md (AGENTS.md section 4), with the commit sha. \
         If it does not complete a task, say so in one line and stop."
    )
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

/// Runs git in `root`; `None` when git is missing or fails (e.g. not a repository).
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Adds the cairn `Stop` hook to `.claude/settings.json`, keeping everything else.
pub fn install(root: &Path) -> Result<Outcome> {
    edit_settings(root, |settings, path| {
        if settings.to_string().contains(HOOK_SIGNATURE) {
            return Ok(false);
        }
        let Some(object) = settings.as_object_mut() else {
            bail!("{} must contain a JSON object", path.display());
        };
        let hooks = object.entry("hooks").or_insert_with(|| json!({}));
        let Some(hooks) = hooks.as_object_mut() else {
            bail!("`hooks` in {} must be an object", path.display());
        };
        let stop = hooks.entry("Stop").or_insert_with(|| json!([]));
        let Some(stop) = stop.as_array_mut() else {
            bail!("`hooks.Stop` in {} must be an array", path.display());
        };
        stop.push(json!({ "hooks": [{ "type": "command", "command": HOOK_COMMAND }] }));

        Ok(true)
    })
}

/// Applies `edit` to `.claude/settings.json`, and writes it only when `edit` changed it.
pub fn edit_settings(
    root: &Path,
    edit: impl FnOnce(&mut Value, &Path) -> Result<bool>,
) -> Result<Outcome> {
    let path = root.join(SETTINGS_FILE);
    let existing = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => None,
        Err(err) => return Err(err).with_context(|| format!("cannot read {}", path.display())),
    };

    let mut settings: Value = match existing.as_deref().map(str::trim) {
        None | Some("") => json!({}),
        Some(text) => serde_json::from_str(text).with_context(|| {
            format!(
                "{} is not valid JSON; fix it, then run again",
                path.display()
            )
        })?,
    };
    if !edit(&mut settings, &path)? {
        return Ok(Outcome::Unchanged);
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(&settings)? + "\n";
    fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))?;
    Ok(if existing.is_some() {
        Outcome::Updated
    } else {
        Outcome::Created
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tempfile::TempDir;

    // --- helpers -------------------------------------------------------------

    fn git(dir: &Path, args: &[&str]) {
        git_dated(dir, args, None);
    }

    /// Runs git, with a commit date when given (`%ct` reads the committer date).
    fn git_dated(dir: &Path, args: &[&str], date: Option<&str>) {
        let mut command = Command::new("git");
        if let Some(date) = date {
            command
                .env("GIT_COMMITTER_DATE", date)
                .env("GIT_AUTHOR_DATE", date);
        }
        let status = command
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(status.status.success(), "git {args:?}: {status:?}");
    }

    fn write_at(dir: &Path, path: &str, text: &str, age: Duration) {
        let full = dir.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(&full, text).unwrap();
        let file = fs::File::options().write(true).open(&full).unwrap();
        file.set_modified(SystemTime::now() - age).unwrap();
    }

    const OLD: Duration = Duration::from_secs(600);
    const RECENT: Duration = Duration::from_secs(60);
    const NOW: Duration = Duration::from_secs(0);

    /// A committed cairn project whose memory was written `OLD` ago.
    fn project() -> TempDir {
        let dir = TempDir::new().unwrap();
        git(dir.path(), &["init", "-q"]);
        write_at(dir.path(), "src/lib.rs", "fn a() {}\n", OLD);
        write_at(dir.path(), MEMORY_FILE, "# memory\n", OLD);
        git(dir.path(), &["add", "-A"]);
        git_dated(
            dir.path(),
            &["commit", "-qm", "init"],
            Some("2000-01-01T00:00:00"),
        );
        dir
    }

    fn event(dir: &Path, active: bool) -> String {
        json!({ "cwd": dir, "stop_hook_active": active }).to_string()
    }

    fn check(dir: &Path) -> Option<String> {
        stop(&event(dir, false), Path::new("/")).unwrap()
    }

    // --- stop ----------------------------------------------------------------

    #[test]
    fn lets_a_clean_project_stop() {
        let dir = project();
        assert_eq!(check(dir.path()), None);
    }

    #[test]
    fn blocks_when_code_changed_after_memory() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", RECENT);
        let reason = check(dir.path()).expect("should block");
        assert!(reason.contains("src/lib.rs"));
        assert!(reason.contains(".cairn/MEMORY.md"));
    }

    #[test]
    fn blocks_on_a_new_untracked_file() {
        let dir = project();
        write_at(dir.path(), "src/new.rs", "fn c() {}\n", RECENT);
        assert!(check(dir.path()).unwrap().contains("src/new.rs"));
    }

    #[test]
    fn lets_it_stop_once_memory_is_updated() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", RECENT);
        write_at(dir.path(), MEMORY_FILE, "# memory v2\n", NOW);
        assert_eq!(check(dir.path()), None);
    }

    #[test]
    fn ignores_old_uncommitted_changes() {
        let dir = project();
        write_at(dir.path(), MEMORY_FILE, "# memory v2\n", RECENT);
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", OLD);
        assert_eq!(check(dir.path()), None);
    }

    #[test]
    fn ignores_cairn_and_agent_files() {
        let dir = project();
        write_at(dir.path(), ".cairn/history/2026-01-01.md", "x\n", RECENT);
        write_at(dir.path(), AGENTS_FILE, "x\n", RECENT);
        write_at(dir.path(), ".claude/settings.json", "{}\n", RECENT);
        assert_eq!(check(dir.path()), None);
    }

    #[test]
    fn blocks_on_a_fresh_commit_without_memory() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", RECENT);
        git(dir.path(), &["commit", "-qam", "change code only"]);
        assert!(check(dir.path()).unwrap().contains("last commit"));
    }

    const HISTORY_ENTRY: &str = ".cairn/history/2026-01-01.md";

    #[test]
    fn lets_a_commit_with_memory_and_history_stop() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", RECENT);
        write_at(dir.path(), MEMORY_FILE, "# memory v2\n", RECENT);
        write_at(dir.path(), HISTORY_ENTRY, "## task\n", RECENT);
        git(dir.path(), &["add", "-A"]);
        git(dir.path(), &["commit", "-qm", "code, memory and history"]);
        assert_eq!(check(dir.path()), None);
    }

    #[test]
    fn blocks_on_a_fresh_commit_without_history() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", RECENT);
        write_at(dir.path(), MEMORY_FILE, "# memory v2\n", RECENT);
        git(dir.path(), &["commit", "-qam", "code and memory only"]);
        let reason = check(dir.path()).expect("should block");
        assert!(reason.contains("no history entry"));
        assert!(!reason.contains("changed after"));
    }

    #[test]
    fn lets_it_stop_once_history_is_written_after_the_commit() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", RECENT);
        write_at(dir.path(), MEMORY_FILE, "# memory v2\n", RECENT);
        git(dir.path(), &["commit", "-qam", "code and memory only"]);
        write_at(dir.path(), HISTORY_ENTRY, "## task\n", NOW);
        assert_eq!(check(dir.path()), None);
    }

    #[test]
    fn ignores_history_for_an_old_commit() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn longer() {}\n", OLD);
        write_at(dir.path(), MEMORY_FILE, "# memory v2\n", OLD);
        let two_hours_ago = (SystemTime::now() - Duration::from_secs(7200))
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let date = format!("@{two_hours_ago} +0000");
        git_dated(dir.path(), &["commit", "-qam", "old"], Some(&date));
        write_at(dir.path(), MEMORY_FILE, "# memory v2\n", RECENT);
        assert_eq!(check(dir.path()), None);
    }

    #[test]
    fn ignores_history_for_a_commit_without_code() {
        let dir = project();
        write_at(dir.path(), AGENTS_FILE, "rules\n", RECENT);
        git(dir.path(), &["add", "-A"]);
        git(dir.path(), &["commit", "-qm", "rules only"]);
        assert_eq!(check(dir.path()), None);
    }

    #[test]
    fn never_blocks_twice_in_a_row() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", RECENT);
        assert_eq!(
            stop(&event(dir.path(), true), Path::new("/")).unwrap(),
            None
        );
    }

    #[test]
    fn stays_silent_outside_a_cairn_git_project() {
        let plain = TempDir::new().unwrap();
        write_at(plain.path(), "a.rs", "x\n", NOW);
        assert_eq!(check(plain.path()), None);

        let no_git = TempDir::new().unwrap();
        write_at(no_git.path(), MEMORY_FILE, "# m\n", OLD);
        write_at(no_git.path(), "a.rs", "x\n", NOW);
        assert_eq!(check(no_git.path()), None);
    }

    #[test]
    fn falls_back_to_the_given_directory_without_cwd() {
        let dir = project();
        write_at(dir.path(), "src/lib.rs", "fn b() {}\n", RECENT);
        assert!(stop("{}", dir.path()).unwrap().is_some());
    }

    // --- install -------------------------------------------------------------

    fn settings(dir: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(dir.join(SETTINGS_FILE)).unwrap()).unwrap()
    }

    fn cairn_hooks(value: &Value) -> usize {
        value.to_string().matches(HOOK_SIGNATURE).count()
    }

    #[test]
    fn install_creates_the_settings_file() {
        let dir = TempDir::new().unwrap();
        assert_eq!(install(dir.path()).unwrap(), Outcome::Created);
        let value = settings(dir.path());
        assert_eq!(
            value["hooks"]["Stop"][0]["hooks"][0]["command"],
            HOOK_COMMAND
        );
    }

    #[test]
    fn install_keeps_existing_settings_and_hooks() {
        let dir = TempDir::new().unwrap();
        let existing = json!({
            "env": { "APP_ENV": "local" },
            "hooks": {
                "SessionStart": [{ "hooks": [{ "type": "command", "command": "mine.sh" }] }],
                "Stop": [{ "hooks": [{ "type": "command", "command": "other.sh" }] }]
            },
            "permissions": { "allow": ["Read"] }
        });
        write_at(dir.path(), SETTINGS_FILE, &existing.to_string(), NOW);

        assert_eq!(install(dir.path()).unwrap(), Outcome::Updated);

        let value = settings(dir.path());
        assert_eq!(value["env"]["APP_ENV"], "local");
        assert_eq!(value["permissions"]["allow"][0], "Read");
        assert_eq!(
            value["hooks"]["SessionStart"][0]["hooks"][0]["command"],
            "mine.sh"
        );
        assert_eq!(value["hooks"]["Stop"][0]["hooks"][0]["command"], "other.sh");
        assert_eq!(cairn_hooks(&value), 1);
        let keys: Vec<_> = value.as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, ["env", "hooks", "permissions"]);
    }

    #[test]
    fn install_is_idempotent() {
        let dir = TempDir::new().unwrap();
        install(dir.path()).unwrap();
        assert_eq!(install(dir.path()).unwrap(), Outcome::Unchanged);
        assert_eq!(cairn_hooks(&settings(dir.path())), 1);
    }

    #[test]
    fn install_refuses_invalid_json_and_leaves_it_untouched() {
        let dir = TempDir::new().unwrap();
        write_at(dir.path(), SETTINGS_FILE, "{ not json", NOW);
        assert!(install(dir.path()).is_err());
        assert_eq!(
            fs::read_to_string(dir.path().join(SETTINGS_FILE)).unwrap(),
            "{ not json"
        );
    }
}
