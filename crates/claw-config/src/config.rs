use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub default_provider: String,
    pub default_model: String,
    pub api_keys: ApiKeys,
    pub preferences: Preferences,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeys {
    pub anthropic: Option<String>,
    pub openai: Option<String>,
    pub gemini: Option<String>,
    pub groq: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preferences {
    pub auto_approve_read: bool,
    pub auto_approve_write: bool,
    pub syntax_highlighting: bool,
    pub verbose_logging: bool,
}

impl Config {
    pub fn default() -> Self {
        Self {
            default_provider: "anthropic".to_string(),
            default_model: "claude-3-5-sonnet-20241022".to_string(),
            api_keys: ApiKeys {
                anthropic: None,
                openai: None,
                gemini: None,
                groq: None,
            },
            preferences: Preferences {
                auto_approve_read: true,
                auto_approve_write: false,
                syntax_highlighting: true,
                verbose_logging: false,
            },
        }
    }

    pub fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        Ok(config_dir.join("claw").join("config.toml"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn load_with_env(&mut self) {
        if let Ok(key) = std::env::var("ANTHROPIC_API_KEY") {
            self.api_keys.anthropic = Some(key);
        }
        if let Ok(key) = std::env::var("OPENAI_API_KEY") {
            self.api_keys.openai = Some(key);
        }
        if let Ok(key) = std::env::var("GEMINI_API_KEY") {
            self.api_keys.gemini = Some(key);
        }
        if let Ok(key) = std::env::var("GROQ_API_KEY") {
            self.api_keys.groq = Some(key);
        }
    }
}
