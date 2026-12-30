use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::Path;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub listen_addr: String,
    pub listen_port: u16,
    pub upstream: String,
    pub cache_ttl_secs: u64,
    pub rate_limit_max: u64,
    pub rate_limit_per_secs: u64,
    pub request_timeout_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            listen_addr: "127.0.0.1".to_string(),
            listen_port: 8080,
            upstream: "http://127.0.0.1:9001".to_string(),
            cache_ttl_secs: 60,
            rate_limit_max: 100,
            rate_limit_per_secs: 60,
            request_timeout_secs: 30,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, AppError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(path)
            .map_err(|e| AppError::Config(format!("read config: {e}")))?;
        toml::from_str(&content).map_err(|e| AppError::Config(format!("parse config: {e}")))
    }

    pub fn save(&self, path: &Path) -> Result<(), AppError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| AppError::Config(format!("create dirs: {e}")))?;
            }
        }
        let content = toml::to_string(self).map_err(|e| AppError::TomlSer(e))?;
        std::fs::write(path, content).map_err(|e| AppError::Config(format!("write config: {e}")))?;
        Ok(())
    }

    pub fn socket_addr(&self) -> Result<SocketAddr, AppError> {
        format!("{}:{}", self.listen_addr, self.listen_port)
            .parse()
            .map_err(AppError::from)
    }
}
