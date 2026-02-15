// Configuration loading and management
use crate::{Device, DeviceId, error::OmniLinkError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tracing::info;

/// Main configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub device: DeviceConfig,
    pub network: NetworkConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceConfig {
    pub name: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub listen: String,
    pub web_ui_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

/// Peer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerConfig {
    pub peers: Vec<PeerEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerEntry {
    pub name: String,
    pub ip: String,
    pub port: u16,
}

/// Mapping rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MappingRule {
    pub source_os: String,
    pub source_keys: Vec<String>,
    pub semantic: String,
    pub target_os: String,
    pub target_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MappingsConfig {
    pub mapping: Vec<MappingRule>,
}

/// Configuration manager
pub struct ConfigManager {
    config_dir: PathBuf,
}

impl ConfigManager {
    /// Create a new configuration manager
    pub fn new() -> Result<Self> {
        let config_dir = Self::config_dir();

        // Create directory if it doesn't exist
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)?;
            info!("Created config directory: {}", config_dir.display());
        }

        Ok(ConfigManager { config_dir })
    }

    /// Get the configuration directory path
    pub fn config_dir() -> PathBuf {
        #[cfg(target_os = "windows")]
        {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home).join(".omnilink")
        }
        #[cfg(not(target_os = "windows"))]
        {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home).join(".omnilink")
        }
    }

    /// Load or create main configuration
    pub fn load_or_create_config(&self) -> Result<Config> {
        let config_path = self.config_dir.join("config.toml");

        if config_path.exists() {
            info!("Loading config from: {}", config_path.display());
            let content = fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            info!("Creating default config");
            let config = Self::default_config();
            self.save_config(&config)?;
            Ok(config)
        }
    }

    /// Load peer configuration
    pub fn load_or_create_peers(&self) -> Result<PeerConfig> {
        let peers_path = self.config_dir.join("peers.toml");

        if peers_path.exists() {
            info!("Loading peers from: {}", peers_path.display());
            let content = fs::read_to_string(&peers_path)?;
            let config: PeerConfig = toml::from_str(&content)?;
            Ok(config)
        } else {
            info!("Creating default peers config");
            let config = PeerConfig { peers: vec![] };
            self.save_peers(&config)?;
            Ok(config)
        }
    }

    /// Load mapping rules
    pub fn load_or_create_mappings(&self) -> Result<MappingsConfig> {
        let mappings_path = self.config_dir.join("mappings.toml");

        if mappings_path.exists() {
            info!("Loading mappings from: {}", mappings_path.display());
            let content = fs::read_to_string(&mappings_path)?;
            let config: MappingsConfig = toml::from_str(&content)?;
            Ok(config)
        } else {
            info!("Creating default mappings");
            let config = Self::default_mappings();
            self.save_mappings(&config)?;
            Ok(config)
        }
    }

    /// Save configuration
    pub fn save_config(&self, config: &Config) -> Result<()> {
        let config_path = self.config_dir.join("config.toml");
        let content = toml::to_string_pretty(config)?;
        fs::write(&config_path, content)?;
        info!("Saved config to: {}", config_path.display());
        Ok(())
    }

    /// Save peer configuration
    pub fn save_peers(&self, config: &PeerConfig) -> Result<()> {
        let peers_path = self.config_dir.join("peers.toml");
        let content = toml::to_string_pretty(config)?;
        fs::write(&peers_path, content)?;
        info!("Saved peers to: {}", peers_path.display());
        Ok(())
    }

    /// Save mapping rules
    pub fn save_mappings(&self, config: &MappingsConfig) -> Result<()> {
        let mappings_path = self.config_dir.join("mappings.toml");
        let content = toml::to_string_pretty(config)?;
        fs::write(&mappings_path, content)?;
        info!("Saved mappings to: {}", mappings_path.display());
        Ok(())
    }

    /// Reset to defaults - creates backups and resets configuration
    pub fn reset_to_defaults(&self) -> Result<String> {
        let backup_dir = self.config_dir.join(".backup");
        fs::create_dir_all(&backup_dir)?;

        // Backup existing files
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let files_to_backup = vec!["config.toml", "peers.toml", "mappings.toml"];

        for file in files_to_backup {
            let src = self.config_dir.join(file);
            if src.exists() {
                let dst = backup_dir.join(format!("{}.{}", file, timestamp));
                fs::copy(&src, &dst)?;
            }
        }

        // Reset to defaults
        self.save_config(&Self::default_config())?;
        self.save_peers(&PeerConfig { peers: vec![] })?;
        self.save_mappings(&Self::default_mappings())?;

        info!("Reset to defaults. Backup created in .backup directory");
        Ok(backup_dir.display().to_string())
    }

    /// Convert peer config to devices
    pub fn peers_to_devices(&self, peers: &PeerConfig) -> Vec<Device> {
        peers
            .peers
            .iter()
            .map(|p| Device {
                id: DeviceId::new(),
                name: p.name.clone(),
                ip: p.ip.clone(),
                port: p.port,
            })
            .collect()
    }

    // ====== Defaults ======

    fn default_config() -> Config {
        Config {
            device: DeviceConfig {
                name: format!("Device-{}", uuid::Uuid::new_v4()),
                id: DeviceId::new().to_string(),
            },
            network: NetworkConfig {
                listen: "0.0.0.0:6379".to_string(),
                web_ui_port: 8080,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
            },
        }
    }

    pub fn default_mappings() -> MappingsConfig {
        MappingsConfig {
            mapping: vec![
                // macOS to Windows
                MappingRule {
                    source_os: "macos".to_string(),
                    source_keys: vec!["cmd".to_string(), "c".to_string()],
                    semantic: "COPY".to_string(),
                    target_os: "windows".to_string(),
                    target_keys: vec!["ctrl".to_string(), "c".to_string()],
                },
                MappingRule {
                    source_os: "macos".to_string(),
                    source_keys: vec!["cmd".to_string(), "v".to_string()],
                    semantic: "PASTE".to_string(),
                    target_os: "windows".to_string(),
                    target_keys: vec!["ctrl".to_string(), "v".to_string()],
                },
                MappingRule {
                    source_os: "macos".to_string(),
                    source_keys: vec!["cmd".to_string(), "x".to_string()],
                    semantic: "CUT".to_string(),
                    target_os: "windows".to_string(),
                    target_keys: vec!["ctrl".to_string(), "x".to_string()],
                },
                MappingRule {
                    source_os: "macos".to_string(),
                    source_keys: vec!["cmd".to_string(), "a".to_string()],
                    semantic: "SELECT_ALL".to_string(),
                    target_os: "windows".to_string(),
                    target_keys: vec!["ctrl".to_string(), "a".to_string()],
                },
                MappingRule {
                    source_os: "macos".to_string(),
                    source_keys: vec!["cmd".to_string(), "z".to_string()],
                    semantic: "UNDO".to_string(),
                    target_os: "windows".to_string(),
                    target_keys: vec!["ctrl".to_string(), "z".to_string()],
                },
                MappingRule {
                    source_os: "macos".to_string(),
                    source_keys: vec!["cmd".to_string(), "shift".to_string(), "z".to_string()],
                    semantic: "REDO".to_string(),
                    target_os: "windows".to_string(),
                    target_keys: vec!["ctrl".to_string(), "y".to_string()],
                },
                // Windows to macOS (reverse)
                MappingRule {
                    source_os: "windows".to_string(),
                    source_keys: vec!["ctrl".to_string(), "c".to_string()],
                    semantic: "COPY".to_string(),
                    target_os: "macos".to_string(),
                    target_keys: vec!["cmd".to_string(), "c".to_string()],
                },
                MappingRule {
                    source_os: "windows".to_string(),
                    source_keys: vec!["ctrl".to_string(), "v".to_string()],
                    semantic: "PASTE".to_string(),
                    target_os: "macos".to_string(),
                    target_keys: vec!["cmd".to_string(), "v".to_string()],
                },
            ],
        }
    }
}

impl Default for ConfigManager {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            let config_dir = Self::config_dir();
            ConfigManager { config_dir }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ConfigManager::default_config();
        assert!(!config.device.name.is_empty());
        assert_eq!(config.network.web_ui_port, 8080);
    }

    #[test]
    fn test_default_mappings() {
        let mappings = ConfigManager::default_mappings();
        assert!(!mappings.mapping.is_empty());
        assert_eq!(mappings.mapping[0].semantic, "COPY");
    }
}
