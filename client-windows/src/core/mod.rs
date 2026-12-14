/**
 * core/mod.rs - Lógica principal e máquina de estados da conexão
 */

pub mod connection;
pub mod session;

pub use connection::{ConnectionState, ConnectionManager};
pub use session::{PeerInfo, SessionRole};

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    Idle,           // Aguardando ação do usuário
    Registered,     // Cliente registrado aguardando conexão
    Connecting,     // Tentando conectar a um peer
    Connected,      // Conexão estabelecida
    InSession,      // Sessão remota ativa
    Disconnecting,  // Desconectando
    Error(String),  // Estado de erro
}

impl Default for AppState {
    fn default() -> Self {
        Self::Idle
    }
}
