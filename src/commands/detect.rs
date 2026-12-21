//! Reads a repository to find out which stacks it uses and which architecture it follows.

use std::fs;
use std::path::{Path, PathBuf};

use clap::ValueEnum;
use serde_json::Value;

use super::init::Architecture;

/// A stack cairn ships a guide for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Stack {
    Laravel,
    Flutter,
    React,
    Vue,
    Tailwind,
    Shadcn,
    Rust,
}

/// What was found in a repository.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Detected {
    /// Sorted, without duplicates.
    pub stacks: Vec<Stack>,
    /// Notable tools, e.g. `livewire`; sorted, without duplicates.
    pub tools: Vec<String>,
}

/// Directories that hold dependencies or build output, never a project of their own.
const IGNORED_DIRS: [&str; 5] = ["node_modules", "vendor", "target", "build", "dist"];
/// Monorepo folders whose children are projects.
const WORKSPACE_DIRS: [&str; 2] = ["apps", "packages"];

/// Finds the stacks of the repository rooted at `root`, monorepo layouts included.
pub fn stacks(root: &Path) -> Detected {
    let mut found = Detected::default();
    for dir in project_dirs(root) {
        detect_composer(&dir, &mut found);
        detect_package_json(&dir, &mut found);
        // `aliases` tells a shadcn `components.json` from unrelated files of that name.
        if fs::read_to_string(dir.join("components.json"))
            .is_ok_and(|text| text.contains("\"aliases\""))
        {
            found.stacks.push(Stack::Shadcn);
        }
        if dir.join("pubspec.yaml").is_file() {
            found.stacks.push(Stack::Flutter);
        }
        if dir.join("Cargo.toml").is_file() {
            found.stacks.push(Stack::Rust);
        }
    }
    found.stacks.sort();
    found.stacks.dedup();
    found.tools.sort();
    found.tools.dedup();
    found
}

/// The root, its direct subdirectories and the workspace members.
fn project_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![root.to_path_buf()];
    dirs.extend(subdirs(root));
    for workspace in WORKSPACE_DIRS {
        dirs.extend(subdirs(&root.join(workspace)));
    }
    dirs
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            !name.starts_with('.') && !IGNORED_DIRS.contains(&name.as_ref())
        })
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

/// Names listed under `keys` of a JSON manifest; empty when missing or invalid.
fn dependencies(manifest: &Path, keys: [&str; 2]) -> Vec<String> {
    let Some(json) = fs::read_to_string(manifest)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    else {
        return Vec::new();
    };
    keys.iter()
        .filter_map(|key| json[*key].as_object())
        .flat_map(|packages| packages.keys().cloned())
        .collect()
}

fn note_tools(deps: &[String], known: &[(&str, &str)], found: &mut Detected) {
    for (package, tool) in known {
        if deps.iter().any(|dep| dep == package) {
            found.tools.push((*tool).to_owned());
        }
    }
}

fn detect_composer(dir: &Path, found: &mut Detected) {
    let deps = dependencies(&dir.join("composer.json"), ["require", "require-dev"]);
    if !deps.iter().any(|dep| dep == "laravel/framework") {
        return;
    }
    found.stacks.push(Stack::Laravel);
    note_tools(
        &deps,
        &[
            ("filament/filament", "filament"),
            ("livewire/livewire", "livewire"),
            ("inertiajs/inertia-laravel", "inertia"),
            ("laravel/boost", "boost"),
            ("pestphp/pest", "pest"),
        ],
        found,
    );
}

fn detect_package_json(dir: &Path, found: &mut Detected) {
    let deps = dependencies(
        &dir.join("package.json"),
        ["dependencies", "devDependencies"],
    );
    let has = |name: &str| deps.iter().any(|dep| dep == name);
    // React Native shares React but not the web rules.
    if (has("react") || has("next")) && !has("react-native") {
        found.stacks.push(Stack::React);
    }
    if has("vue") || has("nuxt") {
        found.stacks.push(Stack::Vue);
    }
    if has("tailwindcss") {
        found.stacks.push(Stack::Tailwind);
    }
    note_tools(
        &deps,
        &[
            ("next", "next"),
            ("nuxt", "nuxt"),
            ("typescript", "typescript"),
        ],
        found,
    );
}

/// The architecture the existing code clearly follows, or `None` when it cannot be told.
pub fn architecture(root: &Path) -> Option<Architecture> {
    project_dirs(root)
        .iter()
        .find_map(|dir| project_architecture(dir))
}

fn project_architecture(dir: &Path) -> Option<Architecture> {
    let has = |path: &str| dir.join(path).is_dir();
    let bases = ["app", "src", "lib"];

    let ddd = bases.iter().any(|base| {
        has(&format!("{base}/Domain"))
            && (has(&format!("{base}/Application")) || has(&format!("{base}/Infrastructure")))
    });
    if ddd {
        return Some(Architecture::Ddd);
    }
    let hexagonal = bases.iter().any(|base| {
        (has(&format!("{base}/ports")) && has(&format!("{base}/adapters")))
            || (has(&format!("{base}/Ports")) && has(&format!("{base}/Adapters")))
    });
    if hexagonal {
        return Some(Architecture::Hexagonal);
    }
    let features = subdirs(&dir.join("lib/features"));
    if features
        .iter()
        .any(|feature| feature.join("domain").is_dir())
    {
        return Some(Architecture::Clean);
    }
    if has("lib/view_models") || has("lib/viewmodels") || has("ViewModels") {
        return Some(Architecture::Mvvm);
    }
    if has("app/Repositories") {
        return Some(Architecture::Layered);
    }
    // A fresh Laravel skeleton only has User: more models mean conventions are in use.
    let models = fs::read_dir(dir.join("app/Models")).map_or(0, Iterator::count);
    (models > 1 && has("app/Models")).then_some(Architecture::Mvc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn repo(files: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        for (path, content) in files {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        dir
    }

    const LARAVEL: &str = r#"{"require":{"laravel/framework":"^12.0","filament/filament":"^4.0"}}"#;

    #[test]
    fn detects_nothing_in_an_empty_repository() {
        assert_eq!(stacks(repo(&[]).path()), Detected::default());
    }

    #[test]
    fn laravel_assets_in_package_json_add_no_frontend_stack() {
        let dir = repo(&[
            ("composer.json", LARAVEL),
            (
                "package.json",
                r#"{"devDependencies":{"vite":"^7","tailwindcss":"^4"}}"#,
            ),
        ]);
        let found = stacks(dir.path());
        assert_eq!(found.stacks, [Stack::Laravel, Stack::Tailwind]);
        assert_eq!(found.tools, ["filament"]);
    }

    #[test]
    fn laravel_with_a_vue_front_gets_both() {
        let dir = repo(&[
            ("composer.json", LARAVEL),
            ("package.json", r#"{"dependencies":{"vue":"^3"}}"#),
        ]);
        assert_eq!(stacks(dir.path()).stacks, [Stack::Laravel, Stack::Vue]);
    }

    #[test]
    fn a_composer_package_without_laravel_is_not_laravel() {
        let dir = repo(&[("composer.json", r#"{"require":{"php":"^8.3"}}"#)]);
        assert!(stacks(dir.path()).stacks.is_empty());
    }

    #[test]
    fn detects_next_as_react_and_ignores_react_native() {
        let next = repo(&[(
            "package.json",
            r#"{"dependencies":{"next":"16","react":"19"}}"#,
        )]);
        assert_eq!(stacks(next.path()).stacks, [Stack::React]);
        let native = repo(&[(
            "package.json",
            r#"{"dependencies":{"react":"19","react-native":"0.8"}}"#,
        )]);
        assert!(stacks(native.path()).stacks.is_empty());
    }

    #[test]
    fn detects_shadcn_from_its_config() {
        let shadcn = repo(&[("components.json", r#"{"aliases":{}}"#)]);
        assert_eq!(stacks(shadcn.path()).stacks, [Stack::Shadcn]);
        let other = repo(&[("components.json", "[]")]);
        assert!(stacks(other.path()).stacks.is_empty());
    }

    #[test]
    fn detects_flutter_and_rust() {
        let dir = repo(&[
            ("pubspec.yaml", "name: app\n"),
            ("Cargo.toml", "[package]\n"),
        ]);
        assert_eq!(stacks(dir.path()).stacks, [Stack::Flutter, Stack::Rust]);
    }

    #[test]
    fn detects_stacks_in_a_monorepo_but_not_in_dependencies() {
        let dir = repo(&[
            ("backend/composer.json", LARAVEL),
            ("apps/mobile/pubspec.yaml", "name: app\n"),
            ("node_modules/x/pubspec.yaml", "name: x\n"),
            ("vendor/x/Cargo.toml", "[package]\n"),
        ]);
        assert_eq!(stacks(dir.path()).stacks, [Stack::Laravel, Stack::Flutter]);
    }

    #[test]
    fn a_fresh_skeleton_has_no_known_architecture() {
        let dir = repo(&[
            ("composer.json", LARAVEL),
            ("app/Models/User.php", ""),
            ("app/Http/Controllers/Controller.php", ""),
        ]);
        assert_eq!(architecture(dir.path()), None);
        assert_eq!(architecture(repo(&[]).path()), None);
    }

    #[test]
    fn reads_the_architecture_from_the_tree() {
        for (files, expected) in [
            (
                vec!["app/Models/User.php", "app/Models/Quote.php"],
                Architecture::Mvc,
            ),
            (
                vec!["app/Repositories/QuoteRepository.php"],
                Architecture::Layered,
            ),
            (
                vec!["app/Domain/Quote.php", "app/Infrastructure/Db.php"],
                Architecture::Ddd,
            ),
            (
                vec!["src/ports/a.ts", "src/adapters/b.ts"],
                Architecture::Hexagonal,
            ),
            (
                vec!["lib/features/auth/domain/user.dart"],
                Architecture::Clean,
            ),
            (vec!["lib/view_models/home.dart"], Architecture::Mvvm),
            (
                vec!["backend/app/Repositories/A.php"],
                Architecture::Layered,
            ),
        ] {
            let pairs: Vec<(&str, &str)> = files.iter().map(|file| (*file, "")).collect();
            let dir = repo(&pairs);
            assert_eq!(architecture(dir.path()), Some(expected), "{files:?}");
        }
    }
}
