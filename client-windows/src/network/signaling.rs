/**
 * network/signaling.rs - Cliente WebSocket para sinalização
 */

use crate::core::session::PeerInfo;
use anyhow::{Context, Result};
use futures_util::{
    stream::{SplitSink, SplitStream},
    SinkExt, StreamExt,
};
use serde::{Deserialize, Serialize};
use tokio::net::TcpStream;
use tokio_tungstenite::{
    connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream,
};

type WsStream = WebSocketStream<MaybeTlsStream<TcpStream>>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SignalingMessage {
    Register {
        #[serde(rename = "peerId")]
        peer_id: String,
        password: String,
        role: String,
    },
    Registered {
        #[serde(rename = "peerId")]
        peer_id: String,
        password: String,
    },
    Connect {
        from: String,
        to: String,
        password: String,
    },
    Connected {
        #[serde(rename = "peerId")]
        peer_id: String,
    },
    Signal {
        from: String,
        to: String,
        signal: serde_json::Value,
    },
    Relay {
        payload: serde_json::Value,
    },
    Disconnect,
    Disconnected {
        #[serde(rename = "peerId")]
        peer_id: String,
    },
    Error {
        error: String,
    },
}

#[derive(Clone)]
pub struct SignalingClient {
    server_url: String,
    ws_sink: Option<Arc<Mutex<SplitSink<WsStream, Message>>>>,
    ws_read: Option<Arc<Mutex<SplitStream<WsStream>>>>,
}

use std::sync::Arc;
use tokio::sync::Mutex;

impl SignalingClient {
    pub fn new(server_url: &str) -> Self {
        Self {
            server_url: server_url.to_string(),
            ws_sink: None,
            ws_read: None,
        }
    }

    pub async fn connect(&mut self) -> Result<()> {
        log::info!("Conectando ao servidor de sinalização: {}", self.server_url);

        let (ws_stream, _) = connect_async(&self.server_url)
            .await
            .context("Falha ao conectar ao servidor WebSocket")?;

        let (sink, read) = ws_stream.split();
        self.ws_sink = Some(Arc::new(Mutex::new(sink)));
        self.ws_read = Some(Arc::new(Mutex::new(read)));
        log::info!("Conectado ao servidor de sinalização");

        Ok(())
    }

    pub async fn register(&self, peer_info: &PeerInfo) -> Result<()> {
        log::info!("Registrando peer: {}", peer_info.peer_id);

        let msg = SignalingMessage::Register {
            peer_id: peer_info.peer_id.clone(),
            password: peer_info.password.clone(),
            role: format!("{:?}", peer_info.role).to_lowercase(),
        };

        self.send_message(&msg).await?;

        // Aguarda confirmação de registro
        if let Some(response) = self.receive_message().await? {
            match response {
                SignalingMessage::Registered { peer_id, password } => {
                    log::info!("Registrado com sucesso: ID={}, Senha={}", peer_id, password);
                    Ok(())
                }
                SignalingMessage::Error { error } => {
                    anyhow::bail!("Erro ao registrar: {}", error)
                }
                _ => anyhow::bail!("Resposta inesperada do servidor"),
            }
        } else {
            anyhow::bail!("Nenhuma resposta do servidor")
        }
    }

    pub async fn connect_to_peer(&self, my_id: &str, target_id: &str, password: &str) -> Result<()> {
        log::info!("Conectando ao peer {}", target_id);

        let msg = SignalingMessage::Connect {
            from: my_id.to_string(),
            to: target_id.to_string(),
            password: password.to_string(),
        };

        self.send_message(&msg).await?;

        // Aguarda confirmação de conexão
        if let Some(response) = self.receive_message().await? {
            match response {
                SignalingMessage::Connected { peer_id } => {
                    log::info!("Conectado com sucesso ao peer: {}", peer_id);
                    Ok(())
                }
                SignalingMessage::Error { error } => {
                    anyhow::bail!("Erro ao conectar: {}", error)
                }
                _ => anyhow::bail!("Resposta inesperada do servidor"),
            }
        } else {
            anyhow::bail!("Nenhuma resposta do servidor")
        }
    }

    pub async fn disconnect(&self) -> Result<()> {
        log::info!("Desconectando do servidor");
        let msg = SignalingMessage::Disconnect;
        self.send_message(&msg).await?;
        Ok(())
    }

    pub async fn send_relay(&self, payload: serde_json::Value) -> Result<()> {
        let msg = SignalingMessage::Relay { payload };
        self.send_message(&msg).await
    }

    async fn send_message(&self, msg: &SignalingMessage) -> Result<()> {
        if let Some(ws_arc) = &self.ws_sink {
            let json = serde_json::to_string(msg)?;
            let mut ws = ws_arc.lock().await;
            ws.send(Message::Text(json))
                .await
                .context("Falha ao enviar mensagem")?;
            Ok(())
        } else {
            anyhow::bail!("WebSocket não está conectado")
        }
    }

    pub async fn receive_message(&self) -> Result<Option<SignalingMessage>> {
        if let Some(ws_arc) = &self.ws_read {
            let mut ws = ws_arc.lock().await;
            if let Some(msg) = ws.next().await {
                let msg = msg.context("Erro ao receber mensagem")?;
                if let Message::Text(text) = msg {
                    let parsed: SignalingMessage = serde_json::from_str(&text)?;
                    Ok(Some(parsed))
                } else {
                    Ok(None)
                }
            } else {
                Ok(None)
            }
        } else {
            anyhow::bail!("WebSocket não está conectado")
        }
    }
}
