/**
 * ui/mod.rs - Interface gráfica minimalista
 */

mod home;

use crate::capture::{FrameEncoder, Quality, ScreenCapture};
use crate::core::{AppState, ConnectionManager, PeerInfo};
use crate::input::{inject_mouse_event, inject_unicode_char, inject_vk_code, mouse::relative_to_absolute, MouseButton, MouseEvent};
use crate::network::SignalingClient;
use crate::network::signaling::SignalingMessage;
use rand::Rng;
use std::sync::{Arc, Mutex};

pub struct App {
    state: AppState,
    shared_state: Arc<Mutex<AppState>>,
    shared_signaling: Arc<Mutex<Option<SignalingClient>>>,
    latest_frame: Arc<Mutex<Option<(u32, u32, Vec<u8>)>>>,
    remote_texture: Option<egui::TextureHandle>,
    connection: ConnectionManager,
    
    // Dados do Cliente
    my_peer_id: String,
    my_password: String,
    
    // Dados do Técnico
    target_peer_id: String,
    target_password: String,
    
    // Configuração
    server_url: String,
    
    // Runtime assíncrono
    runtime: tokio::runtime::Runtime,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let runtime = tokio::runtime::Runtime::new().expect("Falha ao criar runtime Tokio");
        
        Self {
            state: AppState::Idle,
            shared_state: Arc::new(Mutex::new(AppState::Idle)),
            shared_signaling: Arc::new(Mutex::new(None)),
            latest_frame: Arc::new(Mutex::new(None)),
            remote_texture: None,
            connection: ConnectionManager::new(),
            my_peer_id: String::new(),
            my_password: String::new(),
            target_peer_id: String::new(),
            target_password: String::new(),
            server_url: "wss://access-remote-server.onrender.com/ws".to_string(),
            runtime,
        }
    }

    fn generate_credentials(&mut self) {
        // Gera ID de 9 dígitos
        let mut rng = rand::thread_rng();
        self.my_peer_id = format!("{:09}", rng.gen_range(100_000_000..999_999_999));
        
        // Gera senha de 6 caracteres
        const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        self.my_password = (0..6)
            .map(|_| {
                let idx = rng.gen_range(0..CHARS.len());
                CHARS[idx] as char
            })
            .collect();
    }

    fn register_as_client(&mut self) {
        if self.my_peer_id.is_empty() {
            self.generate_credentials();
        }

        let peer_info = PeerInfo::new_client(
            self.my_peer_id.clone(),
            self.my_password.clone(),
        );

        let server_url = self.server_url.clone();
        let shared_state = self.shared_state.clone();

        // Cria um novo ConnectionManager para a task
        let mut conn = ConnectionManager::new();

        self.runtime.spawn(async move {
            match conn.register_as_client(&server_url, &peer_info).await {
                Ok(_) => {
                    log::info!("Cliente registrado com sucesso");
                    if let Some(sig) = conn.get_signaling() {
                        let mut capturing = false;
                        loop {
                            match sig.receive_message().await {
                                Ok(Some(SignalingMessage::Connected { peer_id })) => {
                                    log::info!("Técnico conectado: {}", peer_id);
                                    *shared_state.lock().unwrap() = AppState::InSession;
                                    if !capturing {
                                        capturing = true;
                                        let sig_tx = sig.clone();
                                        let state_ref = shared_state.clone();
                                        tokio::spawn(async move {
                                            let mut capture = match ScreenCapture::new() {
                                                Ok(c) => c,
                                                Err(e) => {
                                                    log::error!("Falha ao iniciar captura: {}", e);
                                                    return;
                                                }
                                            };
                                            let encoder = FrameEncoder::new(Quality::Low);
                                            loop {
                                                if !matches!(*state_ref.lock().unwrap(), AppState::InSession) {
                                                    break;
                                                }
                                                if let Ok(frame) = capture.capture_frame() {
                                                    if let Ok(encoded) = encoder.encode(&frame) {
                                                        let payload = serde_json::json!({
                                                            "kind": "frame",
                                                            "w": encoded.width,
                                                            "h": encoded.height,
                                                            "data": encoded.data,
                                                        });
                                                        if sig_tx.send_relay(payload).await.is_err() {
                                                            break;
                                                        }
                                                    }
                                                }
                                                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                                            }
                                        });
                                    }
                                }
                                Ok(Some(SignalingMessage::Relay { payload })) => {
                                    if let Some(kind) = payload.get("kind").and_then(|v| v.as_str()) {
                                        match kind {
                                            "mouse_move" => {
                                                if let (Some(rx), Some(ry)) = (
                                                    payload.get("x").and_then(|v| v.as_f64()),
                                                    payload.get("y").and_then(|v| v.as_f64()),
                                                ) {
                                                    let (ax, ay) = relative_to_absolute(rx as f32, ry as f32);
                                                    let _ = inject_mouse_event(MouseEvent::Move { x: ax, y: ay });
                                                }
                                            }
                                            "mouse_click" => {
                                                let down = payload.get("down").and_then(|v| v.as_bool()).unwrap_or(true);
                                                let ev = if down {
                                                    MouseEvent::Down { button: MouseButton::Left }
                                                } else {
                                                    MouseEvent::Up { button: MouseButton::Left }
                                                };
                                                let _ = inject_mouse_event(ev);
                                            }
                                            "key" => {
                                                if let (Some(vk), Some(down)) = (
                                                    payload.get("vk").and_then(|v| v.as_u64()),
                                                    payload.get("down").and_then(|v| v.as_bool()),
                                                ) {
                                                    let _ = inject_vk_code(vk as u16, down);
                                                }
                                            }
                                            "text" => {
                                                if let Some(text) = payload.get("text").and_then(|v| v.as_str()) {
                                                    for ch in text.chars() {
                                                        let _ = inject_unicode_char(ch);
                                                    }
                                                }
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                                Ok(Some(SignalingMessage::Disconnected { .. })) | Ok(None) => {
                                    log::info!("Sessão encerrada");
                                    *shared_state.lock().unwrap() = AppState::Registered;
                                    break;
                                }
                                Ok(Some(_)) => {}
                                Err(e) => {
                                    log::error!("Erro no WebSocket do cliente: {}", e);
                                    *shared_state.lock().unwrap() = AppState::Error(e.to_string());
                                    break;
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    log::error!("Erro ao registrar cliente: {}", e);
                    *shared_state.lock().unwrap() = AppState::Error(e.to_string());
                }
            }
        });

        self.state = AppState::Registered;
        *self.shared_state.lock().unwrap() = AppState::Registered;
    }

    fn connect_as_technician(&mut self) {
        let my_id = format!("{:09}", rand::thread_rng().gen_range(100_000_000..999_999_999));
        let target_id = self.target_peer_id.clone();
        let password = self.target_password.clone();
        let server_url = self.server_url.clone();
        let shared_state = self.shared_state.clone();
        let shared_signaling = self.shared_signaling.clone();
        let latest_frame = self.latest_frame.clone();

        // Cria um novo ConnectionManager para a task
        let mut conn = ConnectionManager::new();

        self.runtime.spawn(async move {
            match conn.connect_as_technician(&server_url, &my_id, &target_id, &password).await {
                Ok(_) => {
                    log::info!("Conectado ao peer com sucesso");
                    if let Some(sig) = conn.get_signaling() {
                        *shared_signaling.lock().unwrap() = Some(sig.clone());
                        *shared_state.lock().unwrap() = AppState::InSession;
                        loop {
                            match sig.receive_message().await {
                                Ok(Some(SignalingMessage::Relay { payload })) => {
                                    if payload.get("kind").and_then(|v| v.as_str()) == Some("frame") {
                                        if let Some(arr) = payload.get("data").and_then(|v| v.as_array()) {
                                            let bytes: Vec<u8> = arr
                                                .iter()
                                                .filter_map(|v| v.as_u64().map(|n| n as u8))
                                                .collect();
                                            if let Ok(img) = image::load_from_memory_with_format(
                                                &bytes,
                                                image::ImageFormat::Jpeg,
                                            ) {
                                                let rgba = img.to_rgba8();
                                                let (w, h) = rgba.dimensions();
                                                *latest_frame.lock().unwrap() =
                                                    Some((w, h, rgba.into_raw()));
                                            }
                                        }
                                    }
                                }
                                Ok(Some(SignalingMessage::Disconnected { .. })) | Ok(None) => {
                                    log::info!("Desconectado do peer");
                                    *shared_signaling.lock().unwrap() = None;
                                    *shared_state.lock().unwrap() = AppState::Idle;
                                    break;
                                }
                                Ok(Some(_)) => {}
                                Err(e) => {
                                    log::error!("Erro no WebSocket do técnico: {}", e);
                                    *shared_signaling.lock().unwrap() = None;
                                    *shared_state.lock().unwrap() = AppState::Error(e.to_string());
                                    break;
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    log::error!("Erro ao conectar: {}", e);
                    *shared_state.lock().unwrap() = AppState::Error(e.to_string());
                }
            }
        });

        self.state = AppState::Connecting;
        *self.shared_state.lock().unwrap() = AppState::Connecting;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.state = self.shared_state.lock().unwrap().clone();
        ctx.request_repaint_after(std::time::Duration::from_millis(50));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Access Remote");
            ui.separator();

            match &self.state {
                AppState::Idle => home::render_home(self, ui),
                AppState::Registered => home::render_registered(self, ui),
                AppState::Connecting => {
                    ui.label("Conectando...");
                    ui.spinner();
                }
                AppState::Connected => {
                    ui.label("Conectado com sucesso!");
                    ui.label("Sessão remota iniciará em breve...");
                }
                AppState::InSession => {
                    ui.horizontal(|ui| {
                        ui.label("🟢 Sessão remota ativa");
                        if ui.button("Desconectar").clicked() {
                            *self.shared_state.lock().unwrap() = AppState::Idle;
                            if let Some(sig) = self.shared_signaling.lock().unwrap().take() {
                                self.runtime.spawn(async move {
                                    let _ = sig.disconnect().await;
                                });
                            }
                        }
                    });
                    ui.separator();

                    if let Some((w, h, rgba)) = self.latest_frame.lock().unwrap().take() {
                        let color_img = egui::ColorImage::from_rgba_unmultiplied(
                            [w as usize, h as usize],
                            &rgba,
                        );
                        self.remote_texture = Some(ctx.load_texture(
                            "remote_screen",
                            color_img,
                            egui::TextureOptions::LINEAR,
                        ));
                    }

                    if let Some(tex) = &self.remote_texture {
                        let avail = ui.available_size();
                        let tex_size = tex.size_vec2();
                        let scale = (avail.x / tex_size.x).min(avail.y / tex_size.y).min(1.0);
                        let display_size = tex_size * scale;

                        let response = ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(display_size)
                                .sense(egui::Sense::click_and_drag()),
                        );

                        if let Some(pos) = response.hover_pos() {
                            let rect = response.rect;
                            let rel_x = ((pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0);
                            let rel_y = ((pos.y - rect.min.y) / rect.height()).clamp(0.0, 1.0);
                            if let Some(sig) = self.shared_signaling.lock().unwrap().clone() {
                                if response.clicked() {
                                    let sig_c = sig.clone();
                                    self.runtime.spawn(async move {
                                        let _ = sig_c.send_relay(serde_json::json!({
                                            "kind": "mouse_move", "x": rel_x, "y": rel_y
                                        })).await;
                                        let _ = sig_c.send_relay(serde_json::json!({
                                            "kind": "mouse_click", "down": true
                                        })).await;
                                        let _ = sig_c.send_relay(serde_json::json!({
                                            "kind": "mouse_click", "down": false
                                        })).await;
                                    });
                                }
                            }
                        }

                        // Captura e envia eventos de teclado para o host remoto
                        if let Some(sig) = self.shared_signaling.lock().unwrap().clone() {
                            let events = ctx.input(|i| i.events.clone());
                            for ev in events {
                                match ev {
                                    egui::Event::Text(text) if !text.is_empty() => {
                                        let sig_c = sig.clone();
                                        self.runtime.spawn(async move {
                                            let _ = sig_c.send_relay(serde_json::json!({
                                                "kind": "text", "text": text
                                            })).await;
                                        });
                                    }
                                    egui::Event::Key { key, pressed, .. } => {
                                        if let Some(vk) = egui_key_to_vk(key) {
                                            let sig_c = sig.clone();
                                            self.runtime.spawn(async move {
                                                let _ = sig_c.send_relay(serde_json::json!({
                                                    "kind": "key", "vk": vk, "down": pressed
                                                })).await;
                                            });
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    } else {
                        ui.label("Compartilhando / aguardando vídeo...");
                    }
                }
                AppState::Disconnecting => {
                    ui.label("Desconectando...");
                }
                AppState::Error(msg) => {
                    ui.colored_label(egui::Color32::RED, format!("Erro: {}", msg));
                    if ui.button("Voltar").clicked() {
                        self.state = AppState::Idle;
                    }
                }
            }
        });
    }
}

/// Mapeia teclas especiais/navegação do egui para códigos Virtual-Key do Windows
fn egui_key_to_vk(key: egui::Key) -> Option<u16> {
    use egui::Key;
    match key {
        Key::Backspace => Some(0x08),
        Key::Tab => Some(0x09),
        Key::Enter => Some(0x0D),
        Key::Escape => Some(0x1B),
        Key::PageUp => Some(0x21),
        Key::PageDown => Some(0x22),
        Key::End => Some(0x23),
        Key::Home => Some(0x24),
        Key::ArrowLeft => Some(0x25),
        Key::ArrowUp => Some(0x26),
        Key::ArrowRight => Some(0x27),
        Key::ArrowDown => Some(0x28),
        Key::Insert => Some(0x2D),
        Key::Delete => Some(0x2E),
        Key::F1 => Some(0x70),
        Key::F2 => Some(0x71),
        Key::F3 => Some(0x72),
        Key::F4 => Some(0x73),
        Key::F5 => Some(0x74),
        Key::F6 => Some(0x75),
        Key::F7 => Some(0x76),
        Key::F8 => Some(0x77),
        Key::F9 => Some(0x78),
        Key::F10 => Some(0x79),
        Key::F11 => Some(0x7A),
        Key::F12 => Some(0x7B),
        _ => None,
    }
}
