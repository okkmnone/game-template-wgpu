#![cfg_attr(false, no_std)]
#![forbid(unsafe_code)]
#![warn(clippy::pedantic)]
//#![warn(missing_docs)]
#![warn(unused_imports)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs, path::PathBuf};

use anyhow::{Context, Result};
use engine::{
    default_config_file,
    runtime::{app::run, config::Config},
};

fn main() -> Result<()> {
    env_logger::init();

    let config = {
        let path = PathBuf::from(default_config_file!());
        let content = match fs::read_to_string(&path).context(concat!(
            "Failed to load file content from `",
            default_config_file!(),
            "`",
        )) {
            Ok(content) => content,
            Err(e) => {
                let config = Config::default();
                let contents =
                    ron::ser::to_string_pretty(&config, ron::ser::PrettyConfig::default())?;
                fs::write(&path, contents)?;
                return Err(e);
            }
        };
        Config::new(&content)
            .with_context(|| format!("Failed to load configuration from {}", path.display()))?
    };
    run(config)?;

    Ok(())
}
