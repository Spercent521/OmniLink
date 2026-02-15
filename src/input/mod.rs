// Input capture and injection module interface
use crate::{KeyboardEvent, ModifierFlags, Result};
use async_trait::async_trait;

pub mod capture;
pub mod inject;

pub use capture::InputCapture;
pub use inject::InputInject;

/// Callback type for keyboard events
pub type KeyEventCallback = Box<dyn Fn(KeyboardEvent) + Send + Sync>;

/// Trait for capturing keyboard input
#[async_trait]
pub trait InputCaptureImpl: Send + Sync {
    /// Start listening for keyboard events
    async fn start_listening(&mut self) -> Result<()>;

    /// Stop listening for keyboard events
    async fn stop_listening(&mut self) -> Result<()>;

    /// Register a callback for keyboard events
    fn on_key_event(&mut self, callback: KeyEventCallback) -> Result<()>;
}

/// Trait for injecting keyboard input
#[async_trait]
pub trait InputInjectImpl: Send + Sync {
    /// Inject keyboard keys with modifiers
    async fn inject_keys(&self, keys: Vec<String>, modifiers: ModifierFlags) -> Result<()>;

    /// Inject text (type characters)
    async fn inject_text(&self, text: &str) -> Result<()>;
}
