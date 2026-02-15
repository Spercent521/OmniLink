// State recovery utilities
use crate::{config::ConfigManager, Result};
use tracing::info;

pub struct Recovery;

impl Recovery {
    /// Reset all state to defaults
    pub fn reset_all() -> Result<()> {
        let config_manager = ConfigManager::new()?;
        let backup_path = config_manager.reset_to_defaults()?;
        info!("Reset completed. Backup: {}", backup_path);
        Ok(())
    }

    /// Clear just the peer configuration
    pub fn clear_peers() -> Result<()> {
        let config_manager = ConfigManager::new()?;
        let empty_peers = crate::config::PeerConfig { peers: vec![] };
        config_manager.save_peers(&empty_peers)?;
        info!("Peer configuration cleared");
        Ok(())
    }

    /// Clear just the mappings (restore defaults)
    pub fn reset_mappings() -> Result<()> {
        let config_manager = ConfigManager::new()?;
        let default_mappings = crate::config::ConfigManager::default_mappings();
        config_manager.save_mappings(&default_mappings)?;
        info!("Mappings reset to defaults");
        Ok(())
    }
}
