// Network communication module - UDP-based protocol
use crate::{Device, DeviceId, InputEvent, error::OmniLinkError, Result};
use serde::{Deserialize, Serialize};
use std::net::{SocketAddr, UdpSocket};
use tokio::net::UdpSocket as TokioUdpSocket;
use tracing::{debug, info, warn};

pub mod protocol;

pub use protocol::{MessageType, NetworkMessage};

/// Network handler for peer-to-peer communication
pub struct NetworkHandler {
    local_addr: SocketAddr,
    socket: Option<TokioUdpSocket>,
    device_id: DeviceId,
}

impl NetworkHandler {
    /// Create a new network handler
    pub fn new(bind_addr: &str, device_id: DeviceId) -> Result<Self> {
        let local_addr: SocketAddr = bind_addr
            .parse()
            .map_err(|e| OmniLinkError::Network(format!("Invalid bind address: {}", e)))?;

        info!("Network handler created for: {}", local_addr);

        Ok(NetworkHandler {
            local_addr,
            socket: None,
            device_id,
        })
    }

    /// Initialize and bind the UDP socket
    pub async fn init(&mut self) -> Result<()> {
        let socket = TokioUdpSocket::bind(&self.local_addr)
            .await
            .map_err(|e| OmniLinkError::Network(format!("Failed to bind socket: {}", e)))?;

        info!("UDP socket bound to: {}", self.local_addr);
        self.socket = Some(socket);

        Ok(())
    }

    /// Send an input event to a peer
    pub async fn send_event(&self, peer: &Device, event: &InputEvent) -> Result<()> {
        let socket = self
            .socket
            .as_ref()
            .ok_or_else(|| OmniLinkError::Network("Socket not initialized".to_string()))?;

        let message = NetworkMessage::from_input_event(self.device_id.clone(), event);
        let serialized = rmp_serde::to_vec(&message)
            .map_err(|e| OmniLinkError::Network(format!("Serialization failed: {}", e)))?;

        debug!("Sending {} bytes to {}", serialized.len(), peer.socket_addr());

        socket
            .send_to(&serialized, &peer.socket_addr())
            .await
            .map_err(|e| OmniLinkError::Network(format!("Send failed: {}", e)))?;

        Ok(())
    }

    /// Listen for incoming events
    pub async fn listen_for_events<F, Fut>(&self, mut handler: F) -> Result<()>
    where
        F: FnMut(NetworkMessage) -> Fut,
        Fut: std::future::Future<Output = Result<()>>,
    {
        let socket = self
            .socket
            .as_ref()
            .ok_or_else(|| OmniLinkError::Network("Socket not initialized".to_string()))?;

        let mut buffer = vec![0u8; 4096];

        loop {
            match socket.recv_from(&mut buffer).await {
                Ok((len, _peer_addr)) => {
                    debug!("Received {} bytes", len);

                    match rmp_serde::from_slice::<NetworkMessage>(&buffer[..len]) {
                        Ok(message) => {
                            if let Err(e) = handler(message).await {
                                warn!("Handler error: {}", e);
                            }
                        }
                        Err(e) => {
                            warn!("Deserialization failed: {}", e);
                        }
                    }
                }
                Err(e) => {
                    warn!("Receive error: {}", e);
                    // Don't break on receive errors, keep listening
                }
            }
        }
    }

    /// Send a handshake message
    pub async fn send_handshake(&self, peer: &Device, device_name: &str) -> Result<()> {
        let socket = self
            .socket
            .as_ref()
            .ok_or_else(|| OmniLinkError::Network("Socket not initialized".to_string()))?;

        let message = NetworkMessage::handshake(self.device_id.clone(), device_name.to_string());
        let serialized = rmp_serde::to_vec(&message)
            .map_err(|e| OmniLinkError::Network(format!("Serialization failed: {}", e)))?;

        socket
            .send_to(&serialized, &peer.socket_addr())
            .await
            .map_err(|e| OmniLinkError::Network(format!("Handshake send failed: {}", e)))?;

        info!("Handshake sent to {}", peer.name);

        Ok(())
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_handler_creation() {
        let device_id = DeviceId::new();
        let handler = NetworkHandler::new("127.0.0.1:6379", device_id);
        assert!(handler.is_ok());
    }

    #[test]
    fn test_invalid_bind_address() {
        let device_id = DeviceId::new();
        let handler = NetworkHandler::new("invalid:address", device_id);
        assert!(handler.is_err());
    }
}
