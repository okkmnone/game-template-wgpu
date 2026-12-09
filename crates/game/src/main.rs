#![cfg_attr(false, no_std)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]
//#![warn(missing_docs)]
#![warn(unused_imports)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs, path::PathBuf};

use anyhow::{Context, Result};
use clap::Parser;

use engine::{
    default_config_file,
    runtime::{app::run, config::Config, harness::cli_args::EngineCliArgs},
};

#[derive(Parser, Debug)]
#[command(name = "untitled_game", version, about = "Game Harness")]
struct GameCliArgs {
    /// Flatten engine arguments directly into the game's CLI
    #[command(flatten)]
    engine: EngineCliArgs,

    /// Game-specific: Load directly into a specific map/level
    #[arg(long)]
    map: Option<String>,
}

fn main() -> Result<()> {
    let args = GameCliArgs::parse();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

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
    run(args.engine, config)?;

    Ok(())
}
