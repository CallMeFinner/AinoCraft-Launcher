//! Normalized touch control layout (`0.0..=1.0` screen coords).

use serde::{Deserialize, Serialize};

use crate::{GlfwKey, MouseButton};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlShape {
    Circle,
    RoundedRect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlAction {
    /// Virtual thumbstick emitting W/A/S/D based on offset from center.
    MoveStick,
    Key(i32),
    Mouse(i32),
}

impl ControlAction {
    pub fn key(k: GlfwKey) -> Self {
        ControlAction::Key(k as i32)
    }

    pub fn mouse(b: MouseButton) -> Self {
        ControlAction::Mouse(b as i32)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TouchControl {
    pub id: String,
    pub label: String,
    /// Center X in normalized screen coordinates (`0.0..=1.0`).
    pub cx: f32,
    /// Center Y in normalized screen coordinates (`0.0..=1.0`).
    pub cy: f32,
    /// Half-width in normalized screen coordinates.
    pub rx: f32,
    /// Half-height in normalized screen coordinates.
    pub ry: f32,
    pub shape: ControlShape,
    pub action: ControlAction,
}

impl TouchControl {
    /// Hit-test a normalized touch coordinate `(x, y)`.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let dx = (x - self.cx) / self.rx.max(0.001);
        let dy = (y - self.cy) / self.ry.max(0.001);
        match self.shape {
            ControlShape::Circle => dx * dx + dy * dy <= 1.0,
            ControlShape::RoundedRect => dx.abs() <= 1.0 && dy.abs() <= 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TouchLayout {
    pub name: String,
    pub opacity: f32,
    pub look_sensitivity: f32,
    pub controls: Vec<TouchControl>,
}

impl TouchLayout {
    /// Landscape mobile default tuned for 16:9 / 20:9 phones (e.g. OPPO A3x).
    pub fn default_minecraft() -> Self {
        Self {
            name: "Default".to_string(),
            opacity: 0.65,
            look_sensitivity: 1.4,
            controls: vec![
                TouchControl {
                    id: "move".into(),
                    label: "MOVE".into(),
                    cx: 0.14,
                    cy: 0.72,
                    rx: 0.10,
                    ry: 0.20,
                    shape: ControlShape::Circle,
                    action: ControlAction::MoveStick,
                },
                TouchControl {
                    id: "sneak".into(),
                    label: "SNK".into(),
                    cx: 0.14,
                    cy: 0.44,
                    rx: 0.045,
                    ry: 0.075,
                    shape: ControlShape::RoundedRect,
                    action: ControlAction::key(GlfwKey::LeftShift),
                },
                TouchControl {
                    id: "jump".into(),
                    label: "JMP".into(),
                    cx: 0.88,
                    cy: 0.76,
                    rx: 0.06,
                    ry: 0.11,
                    shape: ControlShape::Circle,
                    action: ControlAction::key(GlfwKey::Space),
                },
                TouchControl {
                    id: "attack".into(),
                    label: "ATK".into(),
                    cx: 0.80,
                    cy: 0.54,
                    rx: 0.055,
                    ry: 0.10,
                    shape: ControlShape::Circle,
                    action: ControlAction::mouse(MouseButton::Left),
                },
                TouchControl {
                    id: "use".into(),
                    label: "USE".into(),
                    cx: 0.91,
                    cy: 0.52,
                    rx: 0.055,
                    ry: 0.10,
                    shape: ControlShape::Circle,
                    action: ControlAction::mouse(MouseButton::Right),
                },
                TouchControl {
                    id: "inv".into(),
                    label: "INV".into(),
                    cx: 0.76,
                    cy: 0.84,
                    rx: 0.045,
                    ry: 0.075,
                    shape: ControlShape::RoundedRect,
                    action: ControlAction::key(GlfwKey::E),
                },
                TouchControl {
                    id: "drop".into(),
                    label: "Q".into(),
                    cx: 0.05,
                    cy: 0.24,
                    rx: 0.035,
                    ry: 0.065,
                    shape: ControlShape::RoundedRect,
                    action: ControlAction::key(GlfwKey::Q),
                },
                TouchControl {
                    id: "chat".into(),
                    label: "CHAT".into(),
                    cx: 0.85,
                    cy: 0.12,
                    rx: 0.045,
                    ry: 0.065,
                    shape: ControlShape::RoundedRect,
                    action: ControlAction::key(GlfwKey::T),
                },
                TouchControl {
                    id: "pause".into(),
                    label: "||".into(),
                    cx: 0.94,
                    cy: 0.12,
                    rx: 0.038,
                    ry: 0.065,
                    shape: ControlShape::RoundedRect,
                    action: ControlAction::key(GlfwKey::Escape),
                },
            ],
        }
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| format!("encode touch layout: {e}"))
    }

    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("parse touch layout: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_test_circle_and_rect() {
        let layout = TouchLayout::default_minecraft();
        let jump = layout.controls.iter().find(|c| c.id == "jump").unwrap();
        assert!(jump.contains(jump.cx, jump.cy));
        assert!(!jump.contains(0.1, 0.1));

        let roundtrip = TouchLayout::from_json(&layout.to_json().unwrap()).unwrap();
        assert_eq!(roundtrip.controls.len(), layout.controls.len());
    }
}
