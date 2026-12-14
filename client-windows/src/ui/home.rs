/**
 * ui/home.rs - Tela inicial (modo Cliente ou Técnico)
 */

use super::App;
use egui::{Color32, RichText, Ui};

pub fn render_home(app: &mut App, ui: &mut Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(20.0);
        
        ui.heading(RichText::new("Aguardando Conexão Remota").size(24.0));
        ui.add_space(10.0);
        ui.label("Compartilhe este ID e Senha com o técnico:");
        
        ui.add_space(20.0);
        
        if ui.button(RichText::new("Gerar ID e Senha").size(18.0)).clicked() {
            app.register_as_client();
        }
    });

    ui.separator();
    ui.add_space(20.0);

    ui.vertical_centered(|ui| {
        ui.heading(RichText::new("Conectar a um Computador").size(20.0));
        ui.add_space(10.0);
        
        ui.horizontal(|ui| {
            ui.label("ID do Parceiro:");
            ui.text_edit_singleline(&mut app.target_peer_id);
        });
        
        ui.horizontal(|ui| {
            ui.label("Senha:          ");
            ui.text_edit_singleline(&mut app.target_password);
        });
        
        ui.add_space(10.0);
        
        let can_connect = !app.target_peer_id.is_empty() && !app.target_password.is_empty();
        
        if ui.add_enabled(can_connect, egui::Button::new("Conectar")).clicked() {
            app.connect_as_technician();
        }
    });

    ui.separator();
    ui.add_space(10.0);
    
    ui.horizontal(|ui| {
        ui.label("Servidor:");
        ui.text_edit_singleline(&mut app.server_url);
    });

    ui.add_space(20.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Desenvolvido por Ricardo Martins").small().color(Color32::GRAY));
        ui.label(RichText::new("O Senhor é meu pastor e nada me faltará").small().italics().color(Color32::GRAY));
    });
}

pub fn render_registered(app: &mut App, ui: &mut Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(20.0);
        
        ui.heading(RichText::new("Aguardando Conexão").size(24.0));
        ui.add_space(20.0);
        
        // Exibe ID em destaque
        ui.group(|ui| {
            ui.vertical_centered(|ui| {
                ui.label("Seu ID:");
                ui.heading(RichText::new(&app.my_peer_id)
                    .size(32.0)
                    .color(Color32::from_rgb(50, 150, 250)));
            });
        });
        
        ui.add_space(10.0);
        
        // Exibe Senha em destaque
        ui.group(|ui| {
            ui.vertical_centered(|ui| {
                ui.label("Sua Senha:");
                ui.heading(RichText::new(&app.my_password)
                    .size(32.0)
                    .color(Color32::from_rgb(50, 200, 100)));
            });
        });
        
        ui.add_space(20.0);
        
        if ui.button("Copiar ID").clicked() {
            ui.output_mut(|o| o.copied_text = app.my_peer_id.clone());
        }
        
        ui.horizontal(|ui| {});
        
        if ui.button("Copiar Senha").clicked() {
            ui.output_mut(|o| o.copied_text = app.my_password.clone());
        }
        
        ui.add_space(20.0);
        ui.spinner();
        ui.label("Aguardando técnico se conectar...");
        
        ui.add_space(20.0);
        
        if ui.button("Cancelar").clicked() {
            app.state = crate::core::AppState::Idle;
        }
    });
}
