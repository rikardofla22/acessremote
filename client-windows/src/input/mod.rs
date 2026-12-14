/**
 * input/mod.rs - Injeção de eventos de mouse e teclado (Win32 SendInput)
 */

pub mod mouse;
pub mod keyboard;

pub use mouse::{inject_mouse_event, MouseButton, MouseEvent};
pub use keyboard::{inject_keyboard_event, inject_unicode_char, inject_vk_code, VirtualKey};
