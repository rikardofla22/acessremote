/**
 * capture/encoder.rs - Compressão de frames para transmissão
 * 
 * Usa JPEG para compressão rápida e ajuste dinâmico de qualidade
 */

use super::Frame;
use anyhow::{Context, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Low,      // 30% - Alta compressão, baixa banda
    Medium,   // 60% - Balanceado
    High,     // 85% - Alta qualidade, mais banda
    Ultra,    // 95% - Qualidade máxima
}

impl Quality {
    pub fn to_percent(self) -> u8 {
        match self {
            Quality::Low => 30,
            Quality::Medium => 60,
            Quality::High => 85,
            Quality::Ultra => 95,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EncodedFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
    pub quality: Quality,
    pub timestamp: std::time::Instant,
    pub compression_ratio: f32,
}

pub struct FrameEncoder {
    quality: Quality,
}

impl FrameEncoder {
    pub fn new(quality: Quality) -> Self {
        Self { quality }
    }

    /// Codifica um frame BGRA em JPEG
    pub fn encode(&self, frame: &Frame) -> Result<EncodedFrame> {
        let original_size = frame.data.len();

        // Converte BGRA para RGB (JPEG não suporta BGRA nativo)
        let rgb_data = self.bgra_to_rgb(&frame.data, frame.width, frame.height);

        // Comprime para JPEG usando image crate
        let mut jpeg_data = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
            &mut jpeg_data,
            self.quality.to_percent(),
        );

        encoder
            .encode(
                &rgb_data,
                frame.width,
                frame.height,
                image::ColorType::Rgb8,
            )
            .context("Falha ao codificar JPEG")?;

        let compressed_size = jpeg_data.len();
        let compression_ratio = compressed_size as f32 / original_size as f32;

        Ok(EncodedFrame {
            width: frame.width,
            height: frame.height,
            data: jpeg_data,
            quality: self.quality,
            timestamp: frame.timestamp,
            compression_ratio,
        })
    }

    /// Converte BGRA para RGB
    fn bgra_to_rgb(&self, bgra: &[u8], width: u32, height: u32) -> Vec<u8> {
        let mut rgb = Vec::with_capacity((width * height * 3) as usize);

        for chunk in bgra.chunks_exact(4) {
            let b = chunk[0];
            let g = chunk[1];
            let r = chunk[2];
            // Alpha (chunk[3]) é ignorado

            rgb.push(r);
            rgb.push(g);
            rgb.push(b);
        }

        rgb
    }

    /// Ajusta a qualidade dinamicamente baseado na latência da rede
    pub fn adjust_quality(&mut self, latency_ms: u32) {
        self.quality = match latency_ms {
            0..=50 => Quality::Ultra,
            51..=100 => Quality::High,
            101..=200 => Quality::Medium,
            _ => Quality::Low,
        };
    }
}

impl Default for FrameEncoder {
    fn default() -> Self {
        Self::new(Quality::High)
    }
}
