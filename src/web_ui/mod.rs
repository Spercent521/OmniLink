// Web UI server and handlers (temporary stub)
pub mod handlers;
pub mod assets;

use crate::AppState;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

/// Start the web server
pub async fn start_server(addr: &str, state: Arc<RwLock<AppState>>) -> crate::Result<()> {
    info!("Web UI server would listen on {}", addr);
    // TODO: Implement with hyper
    Ok(())
}
