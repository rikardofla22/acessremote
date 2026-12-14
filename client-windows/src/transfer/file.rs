/**
 * transfer/file.rs - Transferência de arquivos entre técnico e cliente
 */

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChunk {
    pub file_id: String,
    pub chunk_index: usize,
    pub total_chunks: usize,
    pub data: Vec<u8>,
}

pub struct FileTransfer;

impl FileTransfer {
    /// Lê um arquivo e divide em chunks para transmissão
    pub fn read_file_chunks(path: &Path, chunk_size: usize) -> Result<Vec<FileChunk>> {
        let data = fs::read(path).context("Falha ao ler arquivo")?;
        let total_chunks = (data.len() + chunk_size - 1) / chunk_size;
        
        let file_id = format!(
            "{}_{}", 
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown"),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
        );

        let mut chunks = Vec::new();
        for (index, chunk_data) in data.chunks(chunk_size).enumerate() {
            chunks.push(FileChunk {
                file_id: file_id.clone(),
                chunk_index: index,
                total_chunks,
                data: chunk_data.to_vec(),
            });
        }

        Ok(chunks)
    }

    /// Recebe chunks e reconstrói o arquivo
    pub fn write_file_chunks(
        chunks: &[FileChunk],
        output_dir: &Path,
        filename: &str,
    ) -> Result<PathBuf> {
        // Ordena chunks por índice
        let mut sorted_chunks = chunks.to_vec();
        sorted_chunks.sort_by_key(|c| c.chunk_index);

        // Verifica se tem todos os chunks
        if sorted_chunks.len() != sorted_chunks[0].total_chunks {
            anyhow::bail!("Chunks incompletos: {}/{}", sorted_chunks.len(), sorted_chunks[0].total_chunks);
        }

        // Concatena dados
        let mut data = Vec::new();
        for chunk in sorted_chunks {
            data.extend_from_slice(&chunk.data);
        }

        // Salva arquivo
        let output_path = output_dir.join(filename);
        fs::write(&output_path, data).context("Falha ao escrever arquivo")?;

        Ok(output_path)
    }

    /// Obtém o diretório de Downloads do usuário
    pub fn get_downloads_dir() -> PathBuf {
        let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Public".to_string());
        PathBuf::from(home).join("Downloads")
    }

    /// Obtém o diretório de Área de Trabalho do usuário
    pub fn get_desktop_dir() -> PathBuf {
        let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Public".to_string());
        PathBuf::from(home).join("Desktop")
    }

    /// Obtém informações sobre um arquivo
    pub fn get_file_info(path: &Path) -> Result<FileInfo> {
        let metadata = fs::metadata(path).context("Falha ao obter metadata do arquivo")?;
        
        Ok(FileInfo {
            name: path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string(),
            size: metadata.len(),
            path: path.to_string_lossy().to_string(),
        })
    }
}
