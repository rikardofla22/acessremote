/**
 * capture/screen.rs - Captura de tela usando DXGI Desktop Duplication
 * 
 * DXGI é mais rápido e eficiente que GDI pois:
 * - Captura direto da GPU (sem copiar para RAM desnecessariamente)
 * - Detecta regiões alteradas (dirty rects) para transmitir apenas mudanças
 * - Suporta múltiplos monitores nativamente
 */

use anyhow::{Context, Result};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::{
            Dxgi::{Common::*, *},
            Direct3D::*,
            Direct3D11::*,
            Gdi::*,
        },
        UI::WindowsAndMessaging::*,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureMethod {
    DXGI,
    GDI,
}

#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub data: Vec<u8>,
    pub timestamp: std::time::Instant,
    pub method: CaptureMethod,
}

pub struct ScreenCapture {
    method: CaptureMethod,
    // DXGI resources (None se usar GDI)
    device: Option<ID3D11Device>,
    context: Option<ID3D11DeviceContext>,
    duplication: Option<IDXGIOutputDuplication>,
}

impl ScreenCapture {
    /// Cria um capturador tentando DXGI primeiro, fallback para GDI
    pub fn new() -> Result<Self> {
        match Self::try_dxgi() {
            Ok(capture) => {
                log::info!("[Capture] Usando DXGI Desktop Duplication");
                Ok(capture)
            }
            Err(e) => {
                log::warn!("[Capture] DXGI falhou: {}. Usando GDI fallback", e);
                Ok(Self {
                    method: CaptureMethod::GDI,
                    device: None,
                    context: None,
                    duplication: None,
                })
            }
        }
    }

    /// Tenta inicializar DXGI Desktop Duplication
    fn try_dxgi() -> Result<Self> {
        unsafe {
            // Cria dispositivo D3D11
            let mut device: Option<ID3D11Device> = None;
            let mut context: Option<ID3D11DeviceContext> = None;
            let mut feature_level = D3D_FEATURE_LEVEL_11_0;

            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_DEBUG,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                Some(&mut feature_level),
                Some(&mut context),
            )
            .context("Falha ao criar dispositivo D3D11")?;

            let device = device.context("Dispositivo D3D11 é nulo")?;
            let context = context.context("Contexto D3D11 é nulo")?;

            // Obtém o adaptador DXGI
            let dxgi_device: IDXGIDevice = device.cast()?;
            let adapter = dxgi_device.GetAdapter()?;
            
            // Obtém o output (monitor) principal
            let output = adapter.EnumOutputs(0)?;
            let output1: IDXGIOutput1 = output.cast()?;

            // Cria a duplicação do desktop
            let duplication = output1.DuplicateOutput(&device)?;

            Ok(Self {
                method: CaptureMethod::DXGI,
                device: Some(device),
                context: Some(context),
                duplication: Some(duplication),
            })
        }
    }

    /// Captura um frame
    pub fn capture_frame(&mut self) -> Result<Frame> {
        match self.method {
            CaptureMethod::DXGI => self.capture_dxgi(),
            CaptureMethod::GDI => self.capture_gdi(),
        }
    }

    /// Captura usando DXGI
    fn capture_dxgi(&mut self) -> Result<Frame> {
        unsafe {
            let duplication = self.duplication.as_ref().context("DXGI não inicializado")?;
            let device = self.device.as_ref().context("Device D3D11 não inicializado")?;
            let context = self.context.as_ref().context("Context D3D11 não inicializado")?;

            // Aguarda o próximo frame (timeout 1000ms)
            let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut desktop_resource: Option<IDXGIResource> = None;

            duplication
                .AcquireNextFrame(1000, &mut frame_info, &mut desktop_resource)
                .context("Falha ao adquirir frame")?;

            let desktop_resource = desktop_resource.context("Desktop resource é nulo")?;
            let desktop_texture: ID3D11Texture2D = desktop_resource.cast()?;

            // Obtém descrição da textura
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            desktop_texture.GetDesc(&mut desc);

            // Cria textura staging para ler dados da GPU
            let staging_desc = D3D11_TEXTURE2D_DESC {
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
                ..desc
            };

            let mut staging_texture: Option<ID3D11Texture2D> = None;
            device.CreateTexture2D(&staging_desc, None, Some(&mut staging_texture))?;
            let staging_texture = staging_texture.unwrap();

            // Copia da GPU para staging
            context.CopyResource(&staging_texture, &desktop_texture);

            // Mapeia a textura staging para leitura da CPU
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(&staging_texture, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;

            // Copia os dados da textura
            let width = desc.Width;
            let height = desc.Height;
            let stride = mapped.RowPitch;
            let data_size = (stride * height) as usize;
            
            let mut data = vec![0u8; data_size];
            std::ptr::copy_nonoverlapping(
                mapped.pData as *const u8,
                data.as_mut_ptr(),
                data_size,
            );

            // Desmapeia e libera recursos
            context.Unmap(&staging_texture, 0);
            duplication.ReleaseFrame()?;

            Ok(Frame {
                width,
                height,
                stride,
                data,
                timestamp: std::time::Instant::now(),
                method: CaptureMethod::DXGI,
            })
        }
    }

    /// Captura usando GDI (fallback)
    fn capture_gdi(&self) -> Result<Frame> {
        unsafe {
            // Obtém handle do desktop
            let desktop_dc = GetDC(HWND::default());
            if desktop_dc.is_invalid() {
                anyhow::bail!("Falha ao obter DC do desktop");
            }

            // Obtém dimensões da tela
            let width = GetSystemMetrics(SM_CXSCREEN) as u32;
            let height = GetSystemMetrics(SM_CYSCREEN) as u32;

            // Cria DC compatível e bitmap
            let mem_dc = CreateCompatibleDC(desktop_dc);
            let bitmap = CreateCompatibleBitmap(desktop_dc, width as i32, height as i32);
            SelectObject(mem_dc, bitmap);

            // Copia a tela para o bitmap
            BitBlt(
                mem_dc,
                0,
                0,
                width as i32,
                height as i32,
                desktop_dc,
                0,
                0,
                SRCCOPY,
            )?;

            // Obtém info do bitmap
            let mut bmp_info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width as i32,
                    biHeight: -(height as i32), // Top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0 as u32,
                    ..Default::default()
                },
                ..Default::default()
            };

            // Aloca buffer para os dados
            let stride = ((width * 4 + 3) / 4) * 4; // Alinhamento de 4 bytes
            let data_size = (stride * height) as usize;
            let mut data = vec![0u8; data_size];

            // Lê os pixels do bitmap
            GetDIBits(
                mem_dc,
                bitmap,
                0,
                height,
                Some(data.as_mut_ptr() as *mut _),
                &mut bmp_info,
                DIB_RGB_COLORS,
            );

            // Limpa recursos GDI
            DeleteObject(bitmap);
            DeleteDC(mem_dc);
            ReleaseDC(HWND::default(), desktop_dc);

            Ok(Frame {
                width,
                height,
                stride,
                data,
                timestamp: std::time::Instant::now(),
                method: CaptureMethod::GDI,
            })
        }
    }
}

impl Default for ScreenCapture {
    fn default() -> Self {
        Self::new().expect("Falha ao criar ScreenCapture")
    }
}

/// Função auxiliar para capturar a tela principal
pub fn capture_primary_display() -> Result<Frame> {
    let mut capturer = ScreenCapture::new()?;
    capturer.capture_frame()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capture_screen() {
        let frame = capture_primary_display().expect("Falha ao capturar tela");
        assert!(frame.width > 0);
        assert!(frame.height > 0);
        assert!(!frame.data.is_empty());
    }
}
