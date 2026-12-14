/**
 * transfer/mod.rs - Transferência de arquivos e sincronização de clipboard
 */

pub mod clipboard;
pub mod file;

pub use clipboard::ClipboardManager;
pub use file::FileTransfer;
