/**
 * capture/mod.rs - Captura de tela Windows (DXGI + GDI fallback)
 * 
 * Implementa captura rápida da tela usando:
 * 1. DXGI Desktop Duplication API (Windows 8+) - Preferencial
 * 2. GDI BitBlt - Fallback para sistemas antigos ou hardware sem suporte
 */

pub mod screen;
pub mod encoder;

pub use screen::{ScreenCapture, CaptureMethod, Frame};
pub use encoder::{FrameEncoder, EncodedFrame, Quality};

use anyhow::Result;

/// Captura um frame da tela principal
pub fn capture_screen() -> Result<Frame> {
    screen::capture_primary_display()
}

/// Captura e codifica um frame em JPEG
pub fn capture_and_encode(quality: Quality) -> Result<EncodedFrame> {
    let frame = capture_screen()?;
    let encoder = FrameEncoder::new(quality);
    encoder.encode(&frame)
}
