/**
 * input/mouse.rs - Injeção de eventos de mouse usando Win32 SendInput
 */

use anyhow::Result;
use windows::Win32::{
    Foundation::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone)]
pub enum MouseEvent {
    Move { x: i32, y: i32 },
    Click { button: MouseButton },
    DoubleClick { button: MouseButton },
    Down { button: MouseButton },
    Up { button: MouseButton },
    Scroll { delta: i32 }, // Positivo = scroll up, Negativo = scroll down
}

/// Injeta um evento de mouse no sistema Windows
pub fn inject_mouse_event(event: MouseEvent) -> Result<()> {
    unsafe {
        match event {
            MouseEvent::Move { x, y } => inject_mouse_move(x, y),
            MouseEvent::Click { button } => {
                inject_mouse_down(button)?;
                inject_mouse_up(button)
            }
            MouseEvent::DoubleClick { button } => {
                inject_mouse_down(button)?;
                inject_mouse_up(button)?;
                inject_mouse_down(button)?;
                inject_mouse_up(button)
            }
            MouseEvent::Down { button } => inject_mouse_down(button),
            MouseEvent::Up { button } => inject_mouse_up(button),
            MouseEvent::Scroll { delta } => inject_mouse_scroll(delta),
        }
    }
}

unsafe fn inject_mouse_move(x: i32, y: i32) -> Result<()> {
    // Converte coordenadas absolutas para coordenadas normalizadas (0-65535)
    let screen_width = GetSystemMetrics(SM_CXSCREEN);
    let screen_height = GetSystemMetrics(SM_CYSCREEN);

    let normalized_x = (x * 65535) / screen_width;
    let normalized_y = (y * 65535) / screen_height;

    let mut input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: normalized_x,
                dy: normalized_y,
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    Ok(())
}

unsafe fn inject_mouse_down(button: MouseButton) -> Result<()> {
    let flags = match button {
        MouseButton::Left => MOUSEEVENTF_LEFTDOWN,
        MouseButton::Right => MOUSEEVENTF_RIGHTDOWN,
        MouseButton::Middle => MOUSEEVENTF_MIDDLEDOWN,
    };

    let mut input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    Ok(())
}

unsafe fn inject_mouse_up(button: MouseButton) -> Result<()> {
    let flags = match button {
        MouseButton::Right => MOUSEEVENTF_RIGHTUP,
        MouseButton::Left => MOUSEEVENTF_LEFTUP,
        MouseButton::Middle => MOUSEEVENTF_MIDDLEUP,
    };

    let mut input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    Ok(())
}

unsafe fn inject_mouse_scroll(delta: i32) -> Result<()> {
    let mut input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: (delta * 120) as u32, // WHEEL_DELTA = 120
                dwFlags: MOUSEEVENTF_WHEEL,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    Ok(())
}

/// Converte coordenadas relativas (0.0-1.0) para absolutas (pixels)
pub fn relative_to_absolute(rel_x: f32, rel_y: f32) -> (i32, i32) {
    unsafe {
        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_height = GetSystemMetrics(SM_CYSCREEN);

        let abs_x = (rel_x * screen_width as f32) as i32;
        let abs_y = (rel_y * screen_height as f32) as i32;

        (abs_x, abs_y)
    }
}
