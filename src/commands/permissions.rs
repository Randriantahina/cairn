//! Optional Claude Code permissions: lets the agent run a stack's tests and linters unprompted.

use std::path::Path;

use anyhow::{bail, Result};
use serde_json::{json, Value};

use super::detect::Stack;
use super::{hook, Outcome};

/// The package manager, told by its lock file; `npm` when there is none.
fn package_manager(root: &Path) -> &'static str {
    [
        ("pnpm-lock.yaml", "pnpm"),
        ("yarn.lock", "yarn"),
        ("bun.lock", "bun"),
        ("bun.lockb", "bun"),
    ]
    .into_iter()
    .find(|(lock, _)| root.join(lock).is_file())
    .map_or("npm", |(_, manager)| manager)
}

/// The test, lint and format commands of the stacks, sorted and without duplicates.
pub fn rules(root: &Path, stacks: &[Stack]) -> Vec<String> {
    let manager = package_manager(root);
    let mut commands: Vec<String> = Vec::new();
    for stack in stacks {
        let fixed: &[&str] = match stack {
            Stack::Laravel => &[
                "php artisan test",
                "vendor/bin/pest",
                "vendor/bin/pint",
                "vendor/bin/phpstan",
            ],
            Stack::Flutter => &["flutter analyze", "flutter test", "dart format"],
            Stack::Rust => &["cargo test", "cargo clippy", "cargo fmt"],
            Stack::React | Stack::Vue => {
                commands.push(format!("{manager} test"));
                commands.push(format!("{manager} run lint"));
                &[]
            }
            Stack::Tailwind | Stack::Shadcn => &[],
        };
        commands.extend(fixed.iter().map(|command| (*command).to_owned()));
    }
    commands.sort();
    commands.dedup();
    commands
        .into_iter()
        .map(|command| format!("Bash({command}:*)"))
        .collect()
}

/// Adds the stacks' test and lint commands to `permissions.allow`, keeping everything else.
pub fn install(root: &Path, stacks: &[Stack]) -> Result<Outcome> {
    let rules = rules(root, stacks);
    if rules.is_empty() {
        return Ok(Outcome::Unchanged);
    }
    hook::edit_settings(root, |settings, path| {
        let Some(object) = settings.as_object_mut() else {
            bail!("{} must contain a JSON object", path.display());
        };
        let permissions = object.entry("permissions").or_insert_with(|| json!({}));
        let Some(permissions) = permissions.as_object_mut() else {
            bail!("`permissions` in {} must be an object", path.display());
        };
        let allow = permissions.entry("allow").or_insert_with(|| json!([]));
        let Some(allow) = allow.as_array_mut() else {
            bail!("`permissions.allow` in {} must be an array", path.display());
        };
        let before = allow.len();
        for rule in rules {
            let rule = Value::String(rule);
            if !allow.contains(&rule) {
                allow.push(rule);
            }
        }
        Ok(allow.len() > before)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::hook::SETTINGS_FILE;
    use serde_json::Value;
    use std::fs;
    use tempfile::TempDir;

    fn allow(dir: &TempDir) -> Vec<String> {
        let text = fs::read_to_string(dir.path().join(SETTINGS_FILE)).unwrap();
        let json: Value = serde_json::from_str(&text).unwrap();
        json["permissions"]["allow"]
            .as_array()
            .unwrap()
            .iter()
            .map(|rule| rule.as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn allows_only_the_commands_of_the_chosen_stacks() {
        let dir = TempDir::new().unwrap();
        install(dir.path(), &[Stack::Laravel]).unwrap();
        let rules = allow(&dir);
        assert!(rules.contains(&"Bash(php artisan test:*)".to_owned()));
        assert!(!rules.iter().any(|rule| rule.contains("flutter")));
    }

    #[test]
    fn follows_the_package_manager_of_the_project() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("pnpm-lock.yaml"), "").unwrap();
        install(dir.path(), &[Stack::React, Stack::Vue]).unwrap();
        let rules = allow(&dir);
        assert!(rules.contains(&"Bash(pnpm test:*)".to_owned()));
        assert_eq!(
            rules.iter().filter(|r| *r == "Bash(pnpm test:*)").count(),
            1
        );
    }

    #[test]
    fn keeps_existing_settings_and_adds_each_rule_once() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".claude")).unwrap();
        fs::write(
            dir.path().join(SETTINGS_FILE),
            r#"{"model":"x","permissions":{"allow":["Bash(ls:*)"],"deny":["Read(.env)"]}}"#,
        )
        .unwrap();

        assert_eq!(
            install(dir.path(), &[Stack::Rust]).unwrap(),
            Outcome::Updated
        );
        assert_eq!(
            install(dir.path(), &[Stack::Rust]).unwrap(),
            Outcome::Unchanged
        );

        let text = fs::read_to_string(dir.path().join(SETTINGS_FILE)).unwrap();
        assert!(text.contains("Read(.env)") && text.contains("\"model\""));
        assert!(allow(&dir).contains(&"Bash(ls:*)".to_owned()));
    }

    #[test]
    fn writes_nothing_for_stacks_without_commands() {
        let dir = TempDir::new().unwrap();
        install(dir.path(), &[Stack::Tailwind]).unwrap();
        assert!(!dir.path().join(SETTINGS_FILE).exists());
    }
}
