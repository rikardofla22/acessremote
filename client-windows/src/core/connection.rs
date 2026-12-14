/**
 * core/connection.rs - Gerenciamento de estado da conexão
 */

use super::session::PeerInfo;
use crate::network::SignalingClient;
use anyhow::Result;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected(String), // Peer ID conectado
    Error(String),
}

#[derive(Clone)]
pub struct ConnectionManager {
    state: Arc<Mutex<ConnectionState>>,
    signaling: Option<Arc<Mutex<SignalingClient>>>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(ConnectionState::Disconnected)),
            signaling: None,
        }
    }

    pub fn get_state(&self) -> ConnectionState {
        self.state.lock().unwrap().clone()
    }

    pub fn get_signaling(&self) -> Option<SignalingClient> {
        self.signaling
            .as_ref()
            .map(|s| s.lock().unwrap().clone())
    }

    pub fn set_state(&self, new_state: ConnectionState) {
        let mut state = self.state.lock().unwrap();
        *state = new_state;
    }

    pub async fn register_as_client(&mut self, server_url: &str, peer_info: &PeerInfo) -> Result<()> {
        log::info!("Registrando como cliente: {}", peer_info.peer_id);
        self.set_state(ConnectionState::Connecting);

        let mut signaling = SignalingClient::new(server_url);
        signaling.connect().await?;
        signaling.register(peer_info).await?;

        self.signaling = Some(Arc::new(Mutex::new(signaling)));
        self.set_state(ConnectionState::Connected(peer_info.peer_id.clone()));

        Ok(())
    }

    pub async fn connect_as_technician(
        &mut self,
        server_url: &str,
        my_id: &str,
        target_id: &str,
        password: &str,
    ) -> Result<()> {
        log::info!("Conectando ao peer: {}", target_id);
        self.set_state(ConnectionState::Connecting);

        let mut signaling = SignalingClient::new(server_url);
        signaling.connect().await?;
        signaling.connect_to_peer(my_id, target_id, password).await?;

        self.signaling = Some(Arc::new(Mutex::new(signaling)));
        self.set_state(ConnectionState::Connected(target_id.to_string()));

        Ok(())
    }

    pub async fn disconnect(&mut self) -> Result<()> {
        log::info!("Desconectando...");
        
        if let Some(signaling) = self.signaling.take() {
            let sig = signaling.lock().unwrap();
            sig.disconnect().await?;
        }

        self.set_state(ConnectionState::Disconnected);
        Ok(())
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}
