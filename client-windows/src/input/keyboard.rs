/**
 * input/keyboard.rs - Injeção de eventos de teclado usando Win32 SendInput
 */

use anyhow::Result;
use windows::Win32::{
    Foundation::*,
    UI::Input::KeyboardAndMouse::*,
};

/// Virtual Key Codes do Windows (principais)
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum VirtualKey {
    // Teclas especiais
    Backspace = 0x08,
    Tab = 0x09,
    Enter = 0x0D,
    Shift = 0x10,
    Ctrl = 0x11,
    Alt = 0x12,
    Pause = 0x13,
    CapsLock = 0x14,
    Escape = 0x1B,
    Space = 0x20,
    
    // Teclas de navegação
    PageUp = 0x21,
    PageDown = 0x22,
    End = 0x23,
    Home = 0x24,
    Left = 0x25,
    Up = 0x26,
    Right = 0x27,
    Down = 0x28,
    
    // Teclas de edição
    Insert = 0x2D,
    Delete = 0x2E,
    
    // Números 0-9 (teclas principais)
    Key0 = 0x30,
    Key1 = 0x31,
    Key2 = 0x32,
    Key3 = 0x33,
    Key4 = 0x34,
    Key5 = 0x35,
    Key6 = 0x36,
    Key7 = 0x37,
    Key8 = 0x38,
    Key9 = 0x39,
    
    // Letras A-Z
    A = 0x41,
    B = 0x42,
    C = 0x43,
    D = 0x44,
    E = 0x45,
    F = 0x46,
    G = 0x47,
    H = 0x48,
    I = 0x49,
    J = 0x4A,
    K = 0x4B,
    L = 0x4C,
    M = 0x4D,
    N = 0x4E,
    O = 0x4F,
    P = 0x50,
    Q = 0x51,
    R = 0x52,
    S = 0x53,
    T = 0x54,
    U = 0x55,
    V = 0x56,
    W = 0x57,
    X = 0x58,
    Y = 0x59,
    Z = 0x5A,
    
    // Teclas do sistema
    LeftWin = 0x5B,
    RightWin = 0x5C,
    
    // Numpad
    Numpad0 = 0x60,
    Numpad1 = 0x61,
    Numpad2 = 0x62,
    Numpad3 = 0x63,
    Numpad4 = 0x64,
    Numpad5 = 0x65,
    Numpad6 = 0x66,
    Numpad7 = 0x67,
    Numpad8 = 0x68,
    Numpad9 = 0x69,
    
    // Teclas de função F1-F12
    F1 = 0x70,
    F2 = 0x71,
    F3 = 0x72,
    F4 = 0x73,
    F5 = 0x74,
    F6 = 0x75,
    F7 = 0x76,
    F8 = 0x77,
    F9 = 0x78,
    F10 = 0x79,
    F11 = 0x7A,
    F12 = 0x7B,
}

/// Injeta um pressionamento de tecla (down + up)
pub fn inject_keyboard_event(vk: VirtualKey) -> Result<()> {
    inject_key_down(vk)?;
    inject_key_up(vk)
}

/// Injeta apenas o pressionamento (key down)
pub fn inject_key_down(vk: VirtualKey) -> Result<()> {
    unsafe {
        let mut input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk as u16),
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
        Ok(())
    }
}

/// Injeta apenas a liberação (key up)
pub fn inject_key_up(vk: VirtualKey) -> Result<()> {
    unsafe {
        let mut input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk as u16),
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
        Ok(())
    }
}

/// Injeta um pressionamento ou liberação de tecla por código Virtual-Key (u16)
pub fn inject_vk_code(vk_code: u16, down: bool) -> Result<()> {
    unsafe {
        let flags = if down {
            KEYBD_EVENT_FLAGS(0)
        } else {
            KEYEVENTF_KEYUP
        };
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk_code),
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
        Ok(())
    }
}

/// Injeta um caractere Unicode diretamente via SendInput (KEYEVENTF_UNICODE)
pub fn inject_unicode_char(ch: char) -> Result<()> {
    let mut buf = [0u16; 2];
    let units = ch.encode_utf16(&mut buf);
    unsafe {
        for &code_unit in units.iter() {
            let down = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: code_unit,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            let up = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: code_unit,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            SendInput(&[down, up], std::mem::size_of::<INPUT>() as i32);
        }
        Ok(())
    }
}

/// Injeta uma combinação de teclas (ex: Ctrl+C)
pub fn inject_key_combo(modifiers: &[VirtualKey], key: VirtualKey) -> Result<()> {
    // Pressiona modificadores
    for modifier in modifiers {
        inject_key_down(*modifier)?;
    }

    // Pressiona tecla principal
    inject_keyboard_event(key)?;

    // Libera modificadores na ordem inversa
    for modifier in modifiers.iter().rev() {
        inject_key_up(*modifier)?;
    }

    Ok(())
}

/// Injeta Ctrl+Alt+Del (requer privilégios especiais)
pub fn inject_ctrl_alt_del() -> Result<()> {
    // Nota: SendInput não pode injetar Ctrl+Alt+Del por segurança
    // Isso requer executar como SYSTEM ou usar SAS (Secure Attention Sequence)
    anyhow::bail!("Ctrl+Alt+Del requer privilégios de SYSTEM")
}
