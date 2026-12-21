//! The questions `cairn init` asks on a terminal: stacks, architecture, permissions.

use anyhow::Result;
use clap::ValueEnum;
use dialoguer::{Confirm, MultiSelect, Select};

use super::detect::Stack;
use super::init::Architecture;
use super::packs;

/// The terminal widgets the questions need; faked in tests.
pub trait Prompter {
    /// Returns the indices of the ticked items.
    fn multi_select(
        &mut self,
        question: &str,
        items: &[String],
        ticked: &[bool],
    ) -> Result<Vec<usize>>;
    fn select(&mut self, question: &str, items: &[String], default: usize) -> Result<usize>;
    fn confirm(&mut self, question: &str) -> Result<bool>;
}

/// The real terminal: arrows to move, space to tick, Enter to confirm.
pub struct Terminal;

impl Prompter for Terminal {
    fn multi_select(
        &mut self,
        question: &str,
        items: &[String],
        ticked: &[bool],
    ) -> Result<Vec<usize>> {
        Ok(MultiSelect::new()
            .with_prompt(question)
            .items(items)
            .defaults(ticked)
            .interact()?)
    }

    fn select(&mut self, question: &str, items: &[String], default: usize) -> Result<usize> {
        Ok(Select::new()
            .with_prompt(question)
            .items(items)
            .default(default)
            .interact()?)
    }

    fn confirm(&mut self, question: &str) -> Result<bool> {
        Ok(Confirm::new()
            .with_prompt(question)
            .default(false)
            .interact()?)
    }
}

/// Lets the user tick the project's stacks, the `preselected` ones already ticked.
pub fn stacks(prompter: &mut impl Prompter, preselected: &[Stack]) -> Result<Vec<Stack>> {
    let all = Stack::value_variants();
    let items: Vec<String> = all.iter().map(|&stack| packs::name(stack)).collect();
    let ticked: Vec<bool> = all.iter().map(|s| preselected.contains(s)).collect();
    let chosen = prompter.multi_select(
        "Stacks of this project (space to tick, Enter to confirm)",
        &items,
        &ticked,
    )?;
    Ok(chosen
        .into_iter()
        .filter_map(|index| all.get(index).copied())
        .collect())
}

/// The architectures worth offering for these stacks, the usual one first.
fn choices(stacks: &[Stack]) -> Vec<Architecture> {
    use Architecture::{Clean, Ddd, Default, Hexagonal, Layered, Mvc, Mvvm};
    let mut choices = if stacks.contains(&Stack::Laravel) {
        vec![Mvc, Layered, Ddd, Hexagonal]
    } else if stacks.contains(&Stack::Flutter) {
        vec![Mvvm, Clean]
    } else {
        vec![Mvc, Layered, Clean, Mvvm, Ddd, Hexagonal]
    };
    choices.push(Default);
    choices
}

fn describe(arch: Architecture) -> &'static str {
    match arch {
        Architecture::Mvc => "mvc        framework conventions, no extra layer",
        Architecture::Layered => "layered    controller, service, repository",
        Architecture::Clean => "clean      feature-first data / domain / presentation",
        Architecture::Mvvm => "mvvm       views and view models",
        Architecture::Ddd => "ddd        bounded contexts",
        Architecture::Hexagonal => "hexagonal  ports and adapters",
        Architecture::Default => "unsure     the agent reads the code, or asks",
    }
}

/// Lets the user pick the architecture, the one read from the code preselected.
pub fn architecture(
    prompter: &mut impl Prompter,
    stacks: &[Stack],
    detected: Option<Architecture>,
) -> Result<Architecture> {
    let mut choices = choices(stacks);
    let detected = detected.unwrap_or_default();
    if !choices.contains(&detected) {
        choices.insert(0, detected);
    }
    let items: Vec<String> = choices.iter().map(|&a| describe(a).to_owned()).collect();
    let default = choices.iter().position(|&a| a == detected).unwrap_or(0);
    let index = prompter.select("Architecture of this project", &items, default)?;
    Ok(choices.get(index).copied().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Answers with the given indices, or keeps what is preselected.
    #[derive(Default)]
    struct Fake {
        answer: Option<Vec<usize>>,
        shown: Vec<String>,
    }

    impl Prompter for Fake {
        fn multi_select(
            &mut self,
            _: &str,
            items: &[String],
            ticked: &[bool],
        ) -> Result<Vec<usize>> {
            self.shown = items.to_vec();
            let kept = || (0..ticked.len()).filter(|&i| ticked[i]).collect();
            Ok(self.answer.clone().unwrap_or_else(kept))
        }
        fn select(&mut self, _: &str, items: &[String], default: usize) -> Result<usize> {
            self.shown = items.to_vec();
            Ok(self.answer.as_ref().map_or(default, |answer| answer[0]))
        }
        fn confirm(&mut self, _: &str) -> Result<bool> {
            Ok(false)
        }
    }

    #[test]
    fn offers_every_stack_with_the_preselected_ones_ticked() {
        let mut fake = Fake::default();
        let chosen = stacks(&mut fake, &[Stack::Laravel, Stack::Tailwind]).unwrap();
        assert_eq!(chosen, [Stack::Laravel, Stack::Tailwind]);
        assert_eq!(fake.shown.len(), Stack::value_variants().len());
    }

    #[test]
    fn returns_what_the_user_ticked() {
        let mut fake = Fake {
            answer: Some(vec![1]),
            ..Fake::default()
        };
        assert_eq!(
            stacks(&mut fake, &[Stack::Laravel]).unwrap(),
            [Stack::Flutter]
        );
    }

    #[test]
    fn preselects_the_architecture_read_from_the_code() {
        let mut fake = Fake::default();
        let arch = architecture(&mut fake, &[Stack::Laravel], Some(Architecture::Layered));
        assert_eq!(arch.unwrap(), Architecture::Layered);
        assert!(!fake.shown.iter().any(|item| item.starts_with("mvvm")));
    }

    #[test]
    fn preselects_leaving_it_to_the_agent_when_the_code_does_not_tell() {
        let arch = architecture(&mut Fake::default(), &[], None).unwrap();
        assert_eq!(arch, Architecture::Default);
    }
}
