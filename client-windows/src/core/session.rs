/**
 * core/session.rs - Informações de sessão e papel do peer
 */

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionRole {
    Client,      // Aguarda conexão (gera ID/Senha)
    Technician,  // Inicia conexão (digita ID/Senha)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub peer_id: String,
    pub password: String,
    pub role: SessionRole,
}

impl PeerInfo {
    pub fn new_client(peer_id: String, password: String) -> Self {
        Self {
            peer_id,
            password,
            role: SessionRole::Client,
        }
    }

    pub fn new_technician(peer_id: String) -> Self {
        Self {
            peer_id,
            password: String::new(),
            role: SessionRole::Technician,
        }
    }
}

// Implementação manual de Serialize/Deserialize para SessionRole
impl Serialize for SessionRole {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            SessionRole::Client => serializer.serialize_str("client"),
            SessionRole::Technician => serializer.serialize_str("technician"),
        }
    }
}

impl<'de> Deserialize<'de> for SessionRole {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "client" => Ok(SessionRole::Client),
            "technician" => Ok(SessionRole::Technician),
            _ => Err(serde::de::Error::custom("Invalid role")),
        }
    }
}
