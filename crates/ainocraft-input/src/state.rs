//! Multi-touch pointer state machine emitting `InputEvent`s.

use std::collections::HashMap;

use crate::layout::{ControlAction, TouchLayout};
use crate::{GlfwKey, InputEvent, MouseButton};

#[derive(Debug, Clone)]
enum PointerBinding {
    Button(usize),
    MoveStick { control_index: usize },
    Look { last_x: f32, last_y: f32 },
}

/// Converts normalized touch pointer events into GLFW key/mouse events.
#[derive(Debug, Clone)]
pub struct TouchInputState {
    pub layout: TouchLayout,
    pointers: HashMap<u64, PointerBinding>,
    pub stick_offset: (f32, f32),
    stick_keys: [bool; 4], // W, A, S, D
}

impl TouchInputState {
    pub fn new(layout: TouchLayout) -> Self {
        Self {
            layout,
            pointers: HashMap::new(),
            stick_offset: (0.0, 0.0),
            stick_keys: [false; 4],
        }
    }

    /// True if a button at `index` is currently held by any pointer.
    pub fn is_control_pressed(&self, index: usize) -> bool {
        self.pointers.values().any(|binding| match binding {
            PointerBinding::Button(i) => *i == index,
            PointerBinding::MoveStick { control_index } => *control_index == index,
            PointerBinding::Look { .. } => false,
        })
    }

    pub fn pointer_down(&mut self, id: u64, x: f32, y: f32) -> Vec<InputEvent> {
        let mut events = Vec::new();
        if let Some(index) = self.layout.controls.iter().position(|c| c.contains(x, y)) {
            match self.layout.controls[index].action {
                ControlAction::MoveStick => {
                    self.pointers.insert(
                        id,
                        PointerBinding::MoveStick {
                            control_index: index,
                        },
                    );
                    self.update_stick(index, x, y, &mut events);
                }
                ControlAction::Key(code) => {
                    self.pointers.insert(id, PointerBinding::Button(index));
                    if let Some(key) = key_from_code(code) {
                        events.push(InputEvent::KeyDown(key));
                    }
                }
                ControlAction::Mouse(btn) => {
                    self.pointers.insert(id, PointerBinding::Button(index));
                    if let Some(button) = mouse_from_code(btn) {
                        events.push(InputEvent::MouseDown(button));
                    }
                }
            }
        } else {
            self.pointers.insert(
                id,
                PointerBinding::Look {
                    last_x: x,
                    last_y: y,
                },
            );
        }
        events
    }

    pub fn pointer_move(&mut self, id: u64, x: f32, y: f32) -> Vec<InputEvent> {
        let mut events = Vec::new();
        let Some(binding) = self.pointers.get_mut(&id) else {
            return events;
        };
        match binding {
            PointerBinding::MoveStick { control_index } => {
                let idx = *control_index;
                self.update_stick(idx, x, y, &mut events);
            }
            PointerBinding::Look { last_x, last_y } => {
                let dx = (x - *last_x) * self.layout.look_sensitivity * 400.0;
                let dy = (y - *last_y) * self.layout.look_sensitivity * 400.0;
                *last_x = x;
                *last_y = y;
                if dx.abs() > 0.01 || dy.abs() > 0.01 {
                    events.push(InputEvent::LookDelta { dx, dy });
                }
            }
            PointerBinding::Button(_) => {}
        }
        events
    }

    pub fn pointer_up(&mut self, id: u64) -> Vec<InputEvent> {
        let mut events = Vec::new();
        let Some(binding) = self.pointers.remove(&id) else {
            return events;
        };
        match binding {
            PointerBinding::Button(index) => match self.layout.controls[index].action {
                ControlAction::Key(code) => {
                    if let Some(key) = key_from_code(code) {
                        events.push(InputEvent::KeyUp(key));
                    }
                }
                ControlAction::Mouse(btn) => {
                    if let Some(button) = mouse_from_code(btn) {
                        events.push(InputEvent::MouseUp(button));
                    }
                }
                ControlAction::MoveStick => {}
            },
            PointerBinding::MoveStick { .. } => {
                self.stick_offset = (0.0, 0.0);
                self.sync_stick_keys([false; 4], &mut events);
            }
            PointerBinding::Look { .. } => {}
        }
        events
    }

    fn update_stick(&mut self, idx: usize, x: f32, y: f32, events: &mut Vec<InputEvent>) {
        let ctrl = &self.layout.controls[idx];
        let nx = ((x - ctrl.cx) / ctrl.rx.max(0.001)).clamp(-1.0, 1.0);
        let ny = ((y - ctrl.cy) / ctrl.ry.max(0.001)).clamp(-1.0, 1.0);
        self.stick_offset = (nx, ny);
        let deadzone = 0.28;
        let next = [ny < -deadzone, nx < -deadzone, ny > deadzone, nx > deadzone];
        self.sync_stick_keys(next, events);
    }

    fn sync_stick_keys(&mut self, next: [bool; 4], events: &mut Vec<InputEvent>) {
        const KEYS: [GlfwKey; 4] = [GlfwKey::W, GlfwKey::A, GlfwKey::S, GlfwKey::D];
        for i in 0..4 {
            if next[i] != self.stick_keys[i] {
                self.stick_keys[i] = next[i];
                events.push(if next[i] {
                    InputEvent::KeyDown(KEYS[i])
                } else {
                    InputEvent::KeyUp(KEYS[i])
                });
            }
        }
    }
}

fn key_from_code(code: i32) -> Option<GlfwKey> {
    match code {
        87 => Some(GlfwKey::W),
        65 => Some(GlfwKey::A),
        83 => Some(GlfwKey::S),
        68 => Some(GlfwKey::D),
        32 => Some(GlfwKey::Space),
        340 => Some(GlfwKey::LeftShift),
        341 => Some(GlfwKey::LeftControl),
        69 => Some(GlfwKey::E),
        81 => Some(GlfwKey::Q),
        256 => Some(GlfwKey::Escape),
        84 => Some(GlfwKey::T),
        294 => Some(GlfwKey::F5),
        49 => Some(GlfwKey::Key1),
        50 => Some(GlfwKey::Key2),
        51 => Some(GlfwKey::Key3),
        52 => Some(GlfwKey::Key4),
        53 => Some(GlfwKey::Key5),
        54 => Some(GlfwKey::Key6),
        55 => Some(GlfwKey::Key7),
        56 => Some(GlfwKey::Key8),
        57 => Some(GlfwKey::Key9),
        _ => None,
    }
}

fn mouse_from_code(code: i32) -> Option<MouseButton> {
    match code {
        0 => Some(MouseButton::Left),
        1 => Some(MouseButton::Right),
        2 => Some(MouseButton::Middle),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_and_joystick_emit_events() {
        let mut state = TouchInputState::new(TouchLayout::default_minecraft());
        let jump = state
            .layout
            .controls
            .iter()
            .find(|c| c.id == "jump")
            .unwrap()
            .clone();
        let down = state.pointer_down(1, jump.cx, jump.cy);
        assert_eq!(down, vec![InputEvent::KeyDown(GlfwKey::Space)]);
        let up = state.pointer_up(1);
        assert_eq!(up, vec![InputEvent::KeyUp(GlfwKey::Space)]);

        let stick = state
            .layout
            .controls
            .iter()
            .find(|c| c.id == "move")
            .unwrap()
            .clone();
        let _ = state.pointer_down(2, stick.cx, stick.cy);
        let moved = state.pointer_move(2, stick.cx, stick.cy - stick.ry * 0.8);
        assert_eq!(moved, vec![InputEvent::KeyDown(GlfwKey::W)]);
        let released = state.pointer_up(2);
        assert_eq!(released, vec![InputEvent::KeyUp(GlfwKey::W)]);
    }

    #[test]
    fn unmapped_drag_emits_look_delta() {
        let mut state = TouchInputState::new(TouchLayout::default_minecraft());
        assert!(state.pointer_down(3, 0.5, 0.4).is_empty());
        let ev = state.pointer_move(3, 0.55, 0.42);
        assert!(matches!(ev.as_slice(), [InputEvent::LookDelta { .. }]));
    }
}
