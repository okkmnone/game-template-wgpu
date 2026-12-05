use crate::error::Result;

pub const DEFAULT_WINDOW_TITLE: &'static str = "Untitled Game";
pub const DEFAULT_WINDOW_WIDTH: u32 = 1280;
pub const DEFAULT_WINDOW_HEIGHT: u32 = 720;

#[macro_export]
macro_rules! default_config_file {
    () => {
        "config.ron"
    };
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Config {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub render_scale: f64,
}

impl Config {
    pub fn new(content: &str) -> Result<Self> {
        let config: Self = ron::from_str(content)?;
        Ok(config)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: DEFAULT_WINDOW_TITLE.to_string(),
            width: DEFAULT_WINDOW_WIDTH,
            height: DEFAULT_WINDOW_HEIGHT,
            render_scale: 1.0,
        }
    }
}
