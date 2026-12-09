use clap::Args;

#[derive(Debug, Args)]
pub struct EngineCliArgs {
    /// Enable verbose mode
    #[arg(short, long)]
    pub verbose: bool,

    /// Window width
    #[arg(long, default_value_t = 1280)]
    pub width: u32,

    /// Window height
    #[arg(long, default_value_t = 720)]
    pub height: u32,

    /// Enable developer mode
    #[arg(long, default_value_t = false)]
    dev_mode: bool,

    /// Run without a window
    #[arg(long, default_value_t = false)]
    pub headless: bool,
}
