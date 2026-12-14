/**
 * main.rs - Ponto de entrada do cliente Windows
 * 
 * Decide entre modo GUI (padrão) ou modo Serviço Windows (futuro)
 */

mod core;
mod network;
mod ui;
mod capture;
mod input;
mod transfer;

use anyhow::Result;
use env_logger::Env;

fn main() -> Result<()> {
    // Inicializa o logger
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    log::info!("╔═══════════════════════════════════════════════════════════╗");
    log::info!("║  🚀 Access Remote Client v{}                           ║", env!("CARGO_PKG_VERSION"));
    log::info!("╚═══════════════════════════════════════════════════════════╝");

    // TODO: Detectar se foi iniciado como serviço Windows
    // Por enquanto, sempre inicia em modo GUI
    
    start_gui_mode()?;

    Ok(())
}

fn start_gui_mode() -> Result<()> {
    log::info!("Iniciando em modo GUI");
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Access Remote")
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Access Remote",
        options,
        Box::new(|cc| Box::new(ui::App::new(cc))),
    )
    .map_err(|e| anyhow::anyhow!("Erro ao iniciar GUI: {}", e))?;

    Ok(())
}
