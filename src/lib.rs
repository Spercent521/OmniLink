// OmniLink - Core Module
pub mod error;
pub mod utils;
pub mod config;
pub mod semantic;
pub mod network;  // ✅ 尝试恢复

// Temporarily disabled modules until core is stable
// pub mod input;
// pub mod clipboard;
// pub mod web_ui;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

pub type Result<T> = std::result::Result<T, error::OmniLinkError>;

// Type aliases
pub type DeviceId = String;

// Operating System enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OperatingSystem {
    MacOS,
    Windows,
    Linux,
}

// Keyboard Event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyboardEvent {
    pub key: String,
    pub modifiers: ModifierFlags,
    pub event_type: KeyEventType,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum KeyEventType {
    KeyDown,
    KeyUp,
}

// Modifier Flags
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct ModifierFlags {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

// Input Event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputEvent {
    Keyboard(KeyboardEvent),
    Mouse { x: i32, y: i32, button: Option<u8> },
}

// Device structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub port: u16,
}

impl Device {
    pub fn new(name: String, ip: String, port: u16) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            ip,
            port,
        }
    }
    
    pub fn socket_addr(&self) -> String {
        format!("{}:{}", self.ip, self.port)
    }
}

// App State
#[derive(Debug)]
pub struct AppState {
    pub device: Device,
    pub peers: HashMap<String, Device>,
    pub target_device_id: Option<String>,
}

impl AppState {
    pub fn new(device: Device) -> Self {
        tracing::info!("OmniLink initialized");
        Self {
            device,
            peers: HashMap::new(),
            target_device_id: None,
        }
    }

    pub fn add_peer(&mut self, peer: Device) {
        self.peers.insert(peer.id.clone(), peer);
    }

    pub fn set_target(&mut self, device_id: String) {
        self.target_device_id = Some(device_id);
    }

    pub fn clear_target(&mut self) {
        self.target_device_id = None;
    }
    
    pub fn current_target(&self) -> Option<&Device> {
        self.target_device_id.as_ref()
            .and_then(|id| self.peers.get(id))
    }
}

pub fn init_logging() {
    utils::logging::init();
}
