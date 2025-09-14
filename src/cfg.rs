use std::{fs::File, sync::OnceLock};
use serde::{Serialize, Deserialize};

static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub world: WorldConfig,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct WorldConfig {
    pub path: String,
}

pub fn load(path: &str) -> Result<(), ConfigError> {
    let file = File::open(path)?;
    let config: Config = serde_json::from_reader(file)?;

    Ok(())
}

#[derive(Debug)]
pub enum ConfigError {
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "{}", e),
            ConfigError::Json(e) => write!(f, "{}", e)
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(err: std::io::Error) -> Self {
        ConfigError::Io(err)
    }
}

impl From<serde_json::Error> for ConfigError {
    fn from(err: serde_json::Error) -> Self {
        ConfigError::Json(err)
    }
}