// Network protocol - message format and serialization
use crate::{DeviceId, InputEvent, ModifierFlags};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Message types as defined in TECHNICAL_DESIGN.md
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub enum MessageType {
    /// Handshake/Discovery (0x00)
    Handshake = 0x00,
    /// Keyboard input (0x01)
    Keyboard = 0x01,
    /// Clipboard data (0x02)
    Clipboard = 0x02,
    /// Acknowledgment (0x03)
    Ack = 0x03,
}

/// Network message wrapper
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetworkMessage {
    pub msg_type: u8,
    pub device_id: String,
    pub timestamp: u64,
    pub sequence: u32,
    pub payload: MessagePayload,
}

/// Message payload variants
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MessagePayload {
    Handshake {
        device_name: String,
    },
    Keyboard {
        keys: Vec<String>,
        modifiers: ModifierFlags,
    },
    Clipboard {
        text: String,
    },
    Ack,
}

impl NetworkMessage {
    /// Create a keyboard input message
    pub fn keyboard(
        device_id: DeviceId,
        keys: Vec<String>,
        modifiers: ModifierFlags,
    ) -> Self {
        NetworkMessage {
            msg_type: MessageType::Keyboard as u8,
            device_id: device_id.to_string(),
            timestamp: Self::current_timestamp(),
            sequence: Self::next_sequence(),
            payload: MessagePayload::Keyboard { keys, modifiers },
        }
    }

    /// Create a clipboard message
    pub fn clipboard(device_id: DeviceId, text: String) -> Self {
        NetworkMessage {
            msg_type: MessageType::Clipboard as u8,
            device_id: device_id.to_string(),
            timestamp: Self::current_timestamp(),
            sequence: Self::next_sequence(),
            payload: MessagePayload::Clipboard { text },
        }
    }

    /// Create a handshake message
    pub fn handshake(device_id: DeviceId, device_name: String) -> Self {
        NetworkMessage {
            msg_type: MessageType::Handshake as u8,
            device_id: device_id.to_string(),
            timestamp: Self::current_timestamp(),
            sequence: Self::next_sequence(),
            payload: MessagePayload::Handshake { device_name },
        }
    }

    /// Create an ACK message
    pub fn ack(device_id: DeviceId, sequence: u32) -> Self {
        NetworkMessage {
            msg_type: MessageType::Ack as u8,
            device_id: device_id.to_string(),
            timestamp: Self::current_timestamp(),
            sequence,
            payload: MessagePayload::Ack,
        }
    }

    /// Convert from InputEvent
    pub fn from_input_event(device_id: DeviceId, event: &InputEvent) -> Self {
        match event {
            InputEvent::Keyboard(keyboard_event) => {
                Self::keyboard(
                    device_id,
                    vec![keyboard_event.key.clone()],
                    keyboard_event.modifiers,
                )
            }
            InputEvent::Mouse { x, y, button } => {
                // TODO: Handle mouse events
                Self::ack(device_id, 0)
            }
        }
    }

    /// Get current timestamp in microseconds
    fn current_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros() as u64
    }

    /// Get next sequence number (simple counter for now)
    fn next_sequence() -> u32 {
        use std::sync::atomic::{AtomicU32, Ordering};
        static SEQ: AtomicU32 = AtomicU32::new(1);
        SEQ.fetch_add(1, Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keyboard_message_creation() {
        let device_id = DeviceId::new();
        let msg = NetworkMessage::keyboard(
            device_id.clone(),
            vec!["cmd".to_string(), "c".to_string()],
            ModifierFlags {
                cmd: true,
                ..Default::default()
            },
        );

        assert_eq!(msg.msg_type, MessageType::Keyboard as u8);
        assert_eq!(msg.device_id, device_id.to_string());
    }

    #[test]
    fn test_clipboard_message_creation() {
        let device_id = DeviceId::new();
        let msg = NetworkMessage::clipboard(device_id.clone(), "test text".to_string());

        assert_eq!(msg.msg_type, MessageType::Clipboard as u8);
        match msg.payload {
            MessagePayload::Clipboard { text } => assert_eq!(text, "test text"),
            _ => panic!("Wrong payload type"),
        }
    }

    #[test]
    fn test_handshake_message_creation() {
        let device_id = DeviceId::new();
        let msg = NetworkMessage::handshake(device_id.clone(), "MyDevice".to_string());

        assert_eq!(msg.msg_type, MessageType::Handshake as u8);
        match msg.payload {
            MessagePayload::Handshake { device_name } => assert_eq!(device_name, "MyDevice"),
            _ => panic!("Wrong payload type"),
        }
    }

    #[test]
    fn test_message_serialization() {
        let device_id = DeviceId::new();
        let msg = NetworkMessage::keyboard(
            device_id,
            vec!["a".to_string()],
            ModifierFlags::default(),
        );

        let serialized = rmp_serde::to_vec(&msg).unwrap();
        let deserialized: NetworkMessage = rmp_serde::from_slice(&serialized).unwrap();

        assert_eq!(msg.msg_type, deserialized.msg_type);
    }
}
