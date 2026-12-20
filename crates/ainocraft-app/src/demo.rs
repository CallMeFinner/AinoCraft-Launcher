//! Demo tabs showcasing the pure-Rust AinoCraft crates:
//! - Versions (`ainocraft-core`): Mojang manifest fetch, wave badge,
//!   required Java version, renderer selection.
//! - Account (`ainocraft-auth`): Microsoft device-code flow status
//!   and saved session summary (no password ever touches the app).
//! - Touch Demo (`ainocraft-input`): interactive preview of the
//!   touch control overlay showing live emitted GLFW events.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ainocraft_auth::{AccountSession, AccountStore};
use ainocraft_core::{
    fetch_manifest, java_major_for_version, support_wave, RendererBackend, VersionManifest,
};
use ainocraft_input::{ControlShape, InputEvent, TouchInputState, TouchLayout};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Tab {
    #[default]
    Phase0a,
    Versions,
    Account,
    TouchDemo,
}

pub(crate) struct DemoState {
    pub tab: Tab,
    pub include_snapshots: bool,
    pub selected_version: String,
    pub renderer: RendererBackend,
    pub manifest: Arc<Mutex<Option<VersionManifest>>>,
    pub manifest_status: Arc<Mutex<String>>,
    pub manifest_loading: Arc<Mutex<bool>>,
    pub account_session: Option<AccountSession>,
    pub account_status: String,
    pub touch_state: TouchInputState,
    pub last_events: Vec<String>,
    pub pointer_active: bool,
}

impl DemoState {
    pub fn new(files_dir: Option<&PathBuf>) -> Self {
        let account_session = files_dir.and_then(|dir| AccountStore::new(dir).load());
        Self {
            tab: Tab::Phase0a,
            include_snapshots: false,
            selected_version: "1.16.5".to_string(),
            renderer: RendererBackend::Auto,
            manifest: Arc::new(Mutex::new(None)),
            manifest_status: Arc::new(Mutex::new(
                "Tap 'Fetch Mojang Manifest' to load versions.".to_string(),
            )),
            manifest_loading: Arc::new(Mutex::new(false)),
            account_session,
            account_status: "Not signed in (Microsoft device-code flow, no password stored)."
                .to_string(),
            touch_state: TouchInputState::new(TouchLayout::default_minecraft()),
            last_events: Vec::new(),
            pointer_active: false,
        }
    }

    pub fn render_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.tab, Tab::Phase0a, "Phase 0a (JVM)");
            ui.selectable_value(&mut self.tab, Tab::Versions, "Versions");
            ui.selectable_value(&mut self.tab, Tab::Account, "Account");
            ui.selectable_value(&mut self.tab, Tab::TouchDemo, "Touch Demo");
        });
    }

    pub fn render_versions(&mut self, ui: &mut egui::Ui) {
        ui.heading("Versions & Launch Plan");
        let loading = *self
            .manifest_loading
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let status = self
            .manifest_status
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();

        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!loading, egui::Button::new("Fetch Mojang Manifest"))
                .clicked()
            {
                self.start_manifest_fetch();
            }
            ui.checkbox(&mut self.include_snapshots, "Show snapshots");
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("Renderer:");
            ui.selectable_value(&mut self.renderer, RendererBackend::Auto, "Auto");
            ui.selectable_value(&mut self.renderer, RendererBackend::Gl4es, "GL4ES");
            ui.selectable_value(&mut self.renderer, RendererBackend::Zink, "Zink (Vulkan)");
        });

        ui.label(format!(
            "Selected: {} · Java {} · Renderer: {} ({})",
            self.selected_version,
            java_major_for_version(&self.selected_version),
            self.renderer.label(),
            self.renderer.opengl_libname()
        ));
        ui.label(status);
        ui.separator();

        let manifest_opt = self
            .manifest
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(manifest) = manifest_opt {
            let entries = manifest.filtered(self.include_snapshots);
            egui::ScrollArea::vertical().show(ui, |ui| {
                for entry in entries.iter().take(60) {
                    let wave = support_wave(entry);
                    let java_ver = java_major_for_version(&entry.id);
                    let selected = self.selected_version == entry.id;
                    let label = format!("{}  ·  {}  ·  Java {}", entry.id, wave.label(), java_ver);
                    if ui.selectable_label(selected, label).clicked() {
                        self.selected_version = entry.id.clone();
                    }
                }
            });
        } else {
            ui.label("First target wave: 1.16.5 (Java 8, LWJGL 3).");
            ui.label("Once fetched, all Mojang versions appear with their wave tag.");
        }
    }

    fn start_manifest_fetch(&self) {
        let manifest = Arc::clone(&self.manifest);
        let status = Arc::clone(&self.manifest_status);
        let loading = Arc::clone(&self.manifest_loading);
        if let Ok(mut flag) = loading.lock() {
            *flag = true;
        }
        if let Ok(mut msg) = status.lock() {
            *msg = "Fetching version_manifest_v2.json from Mojang...".to_string();
        }
        std::thread::spawn(move || {
            match fetch_manifest() {
                Ok(parsed) => {
                    let count = parsed.versions.len();
                    let latest = parsed.latest.release.clone();
                    if let Ok(mut slot) = manifest.lock() {
                        *slot = Some(parsed);
                    }
                    if let Ok(mut msg) = status.lock() {
                        *msg = format!("Loaded {count} versions (latest release: {latest}).");
                    }
                }
                Err(err) => {
                    if let Ok(mut msg) = status.lock() {
                        *msg = format!("FAIL: {err}");
                    }
                }
            }
            if let Ok(mut flag) = loading.lock() {
                *flag = false;
            }
        });
    }

    pub fn render_account(&mut self, ui: &mut egui::Ui, files_dir: Option<&PathBuf>) {
        ui.heading("Microsoft Account");
        ui.label("AinoCraft uses Microsoft OAuth 2.0 device-code sign-in.");
        ui.label("Your password never touches the app. Cracked accounts are not supported.");
        ui.separator();

        if let Some(session) = &self.account_session {
            ui.label(format!("Signed in as: {}", session.player_name));
            ui.monospace(format!("UUID: {}", session.player_uuid));
            if ui.button("Sign out").clicked() {
                if let Some(dir) = files_dir {
                    let _ = AccountStore::new(dir).clear();
                }
                self.account_session = None;
                self.account_status = "Signed out.".to_string();
            }
        } else {
            ui.label(&self.account_status);
            let has_client_id = std::env::var(ainocraft_auth::MICROSOFT_CLIENT_ID_ENV)
                .map(|v| !v.is_empty())
                .unwrap_or(false);
            if has_client_id {
                ui.label("Ready to start device-code flow (client ID configured).");
            } else {
                ui.label(format!(
                    "Set {} (Azure app client ID) to enable live Microsoft sign-in.",
                    ainocraft_auth::MICROSOFT_CLIENT_ID_ENV
                ));
            }
        }
    }

    pub fn render_touch_demo(&mut self, ui: &mut egui::Ui) {
        ui.heading("Touch Controls Demo (ainocraft-input)");
        ui.label("Tap buttons, drag MOVE stick, or drag empty space to look around.");

        let avail = ui.available_size();
        let canvas_size = egui::vec2(avail.x.max(240.0), (avail.y - 72.0).max(160.0));
        let (rect, response) = ui.allocate_exact_size(canvas_size, egui::Sense::drag());

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(20, 24, 34));

        // Handle pointer interaction with the normalized touch state machine.
        if let Some(pos) = response.interact_pointer_pos() {
            let nx = ((pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
            let ny = ((pos.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
            let events = if !self.pointer_active {
                self.pointer_active = true;
                self.touch_state.pointer_down(1, nx, ny)
            } else {
                self.touch_state.pointer_move(1, nx, ny)
            };
            self.record_events(events);
        } else if self.pointer_active {
            self.pointer_active = false;
            let events = self.touch_state.pointer_up(1);
            self.record_events(events);
        }

        // Draw controls.
        for (idx, ctrl) in self.touch_state.layout.controls.iter().enumerate() {
            let pressed = self.touch_state.is_control_pressed(idx);
            let center = egui::pos2(
                rect.left() + ctrl.cx * rect.width(),
                rect.top() + ctrl.cy * rect.height(),
            );
            let half = egui::vec2(ctrl.rx * rect.width(), ctrl.ry * rect.height());
            let fill = if pressed {
                egui::Color32::from_rgba_unmultiplied(90, 185, 255, 190)
            } else {
                egui::Color32::from_rgba_unmultiplied(230, 235, 245, 70)
            };
            let stroke = egui::Stroke::new(
                1.5,
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 150),
            );

            match ctrl.shape {
                ControlShape::Circle => {
                    let radius = half.x.min(half.y);
                    painter.circle(center, radius, fill, stroke);
                }
                ControlShape::RoundedRect => {
                    let r = egui::Rect::from_center_size(center, half * 2.0);
                    painter.rect(r, 8.0, fill, stroke, egui::StrokeKind::Inside);
                }
            }
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                &ctrl.label,
                egui::FontId::proportional(13.0),
                egui::Color32::WHITE,
            );
        }

        ui.separator();
        let summary = if self.last_events.is_empty() {
            "Events: (none yet)".to_string()
        } else {
            format!("Events: {}", self.last_events.join(" | "))
        };
        ui.monospace(summary);
    }

    fn record_events(&mut self, events: Vec<InputEvent>) {
        for ev in events {
            let text = format!("{ev:?}");
            self.last_events.push(text);
        }
        if self.last_events.len() > 5 {
            let drain = self.last_events.len() - 5;
            self.last_events.drain(0..drain);
        }
    }
}
