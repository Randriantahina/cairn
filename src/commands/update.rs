//! `cairn update`: refreshes the managed files from the embedded templates.

use std::path::Path;

use anyhow::Result;

pub fn run(_root: &Path) -> Result<()> {
    anyhow::bail!("`cairn update` is not implemented yet")
}
