use crate::error::Result;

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
            title: "Untitled Game".to_string(),
            width: 1280,
            height: 720,
            render_scale: 1.0,
        }
    }
}
