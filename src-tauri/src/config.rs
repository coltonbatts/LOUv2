use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};
use crate::models::LocalModelConfig;

pub struct ConfigStore {
    path: PathBuf,
}

impl ConfigStore {
    pub fn new(app: &AppHandle) -> AppResult<Self> {
        let mut config_dir = app
            .path()
            .app_data_dir()
            .map_err(|error| AppError::TauriPath(error.to_string()))?;

        fs::create_dir_all(&config_dir)?;
        config_dir.push("local_model_config.json");

        let store = Self { path: config_dir };
        if !store.path.exists() {
            store.save(&LocalModelConfig::default())?;
        }

        Ok(store)
    }

    pub fn from_path<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn load(&self) -> AppResult<LocalModelConfig> {
        if !self.path.exists() {
            let config = LocalModelConfig::default();
            self.save(&config)?;
            return Ok(config);
        }

        let raw = fs::read_to_string(&self.path)?;
        let mut config: LocalModelConfig = serde_json::from_str(&raw)
            .map_err(|error| AppError::Config(format!("{} ({})", self.path.display(), error)))?;
        config.normalize();
        Ok(config)
    }

    pub fn save(&self, config: &LocalModelConfig) -> AppResult<()> {
        let mut next = config.clone();
        next.normalize();

        let raw = serde_json::to_string_pretty(&next)?;
        fs::write(&self.path, raw)?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}
