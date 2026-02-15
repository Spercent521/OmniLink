// Web UI HTTP handlers (stub - to be implemented)
use crate::AppState;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

pub async fn index() -> &'static str {
    "OmniLink Web UI"
}

pub async fn get_device(state: Arc<RwLock<AppState>>) -> String {
    let state = state.read().await;
    format!("Device: {}", state.device.name)
}

pub async fn list_peers(state: Arc<RwLock<AppState>>) -> String {
    let state = state.read().await;
    format!("Peers: {}", state.peers.len())
}

pub async fn get_target(state: Arc<RwLock<AppState>>) -> String {
    let state = state.read().await;
    match &state.target_device_id {
        Some(target_id) => {
            if let Some(device) = state.peers.get(target_id) {
                format!("Target: {} ({})", device.name, device.ip)
            } else {
                "Target not found".to_string()
            }
        },
        None => "No target".to_string(),
    }
}

pub async fn set_target(state: Arc<RwLock<AppState>>, target: String) -> String {
    let mut state = state.write().await;
    state.set_target(target.clone());
    info!("Target set to: {}", target);
    format!("Set to: {}", target)
}

pub async fn get_mappings() -> &'static str {
    "Mappings"
}

pub async fn add_mapping() -> &'static str {
    "Mapping added"
}

pub async fn reset_to_defaults(state: Arc<RwLock<AppState>>) -> String {
    let mut state = state.write().await;
    state.clear_target();
    info!("Reset to defaults");
    "Reset completed".to_string()
}

pub async fn get_logs() -> &'static str {
    "Logs"
}

pub async fn serve_static(file: String) -> Result<String, &'static str> {
    match file.as_str() {
        "app.js" => Ok(include_str!("assets/app.js").to_string()),
        "style.css" => Ok(include_str!("assets/style.css").to_string()),
        _ => Err("Not found"),
    }
}
