#![cfg_attr(false, no_std)]
#![forbid(unsafe_code)]
#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![warn(unused_imports)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::{Context, Result};

use engine::config::Config;
use std::path::PathBuf;

fn main() -> Result<()> {
    let config = {
        let path = PathBuf::from("config.json");
        let content = std::fs::read_to_string(&path).context(concat!(
            "Failed to load file content from `",
            engine::default_config_file!(),
            "`",
        ))?;
        Config::new(&content)
            .with_context(|| format!("Failed to load configuration from {}", path.display()))?
    };
    engine::run(config)?;

    Ok(())
}
