//! Pure-Rust touch control layout and input event mapping.
//!
//! Emits GLFW-compatible key codes and mouse events so the future
//! LWJGL native bridge can forward them straight into Minecraft.

pub mod layout;
pub mod state;

pub use layout::{ControlAction, ControlShape, TouchControl, TouchLayout};
pub use state::TouchInputState;

/// Subset of GLFW key codes used by Minecraft's default controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GlfwKey {
    W = 87,
    A = 65,
    S = 83,
    D = 68,
    Space = 32,
    LeftShift = 340,
    LeftControl = 341,
    E = 69,
    Q = 81,
    Escape = 256,
    T = 84,
    F5 = 294,
    Key1 = 49,
    Key2 = 50,
    Key3 = 51,
    Key4 = 52,
    Key5 = 53,
    Key6 = 54,
    Key7 = 55,
    Key8 = 56,
    Key9 = 57,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum MouseButton {
    Left = 0,
    Right = 1,
    Middle = 2,
}

/// Abstract input event ready to forward into the LWJGL/GLFW bridge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputEvent {
    KeyDown(GlfwKey),
    KeyUp(GlfwKey),
    MouseDown(MouseButton),
    MouseUp(MouseButton),
    LookDelta { dx: f32, dy: f32 },
}
