//! Launcher UI tabs showcasing and driving the pure-Rust AinoCraft crates:
//! - Play / Phase 0a (`ainocraft-runtime` + `ainocraft-core`): run the
//!   Phase 0a JVM proof or launch an installed Minecraft version.
//! - Versions (`ainocraft-core`): Mojang manifest fetch, wave badge,
//!   required Java version, SHA-1 verified install with progress/cancel,
//!   RAM slider, and renderer selection.
//! - Account (`ainocraft-auth`): live Microsoft OAuth 2.0 device-code
//!   flow, ownership check, and saved session summary (no password ever
//!   touches the app).
//! - Touch Demo (`ainocraft-input`): interactive preview of the touch
//!   control overlay showing live emitted GLFW events and native bridge
//!   library checks.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ainocraft_auth::{
    complete_minecraft_login, poll_for_token, request_device_code, AccountSession, AccountStore,
    DeviceCodeResponse, TokenPollResult, MICROSOFT_CLIENT_ID_ENV,
};
use ainocraft_core::{
    fetch_manifest, install_version, is_version_installed, java_major_for_version, support_wave,
    InstanceLayout, RendererBackend, VersionEntry, VersionManifest,
};
use ainocraft_input::{ControlShape, InputEvent, TouchInputState, TouchLayout};

const MSA_CLIENT_ID_FILE: &str = "msa_client_id.txt";

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Tab {
    #[default]
    Phase0a,
    Versions,
    Account,
    TouchDemo,
}

#[derive(Clone)]
pub(crate) struct InstallProgress {
    pub running: bool,
    pub completed: u64,
    pub total: u64,
    pub message: String,
}

impl Default for InstallProgress {
    fn default() -> Self {
        Self {
            running: false,
            completed: 0,
            total: 1,
            message: "Ready to install.".to_string(),
        }
    }
}

#[derive(Default)]
pub(crate) struct AuthFlowState {
    pub running: bool,
    pub device_code: Option<DeviceCodeResponse>,
    pub status: String,
    pub completed_session: Option<AccountSession>,
}

/// Check which native bridge libraries required to render Minecraft
/// exist in the version's natives directory.
pub(crate) fn missing_native_libs(
    files_dir: &Path,
    version_id: &str,
    renderer: RendererBackend,
) -> Vec<&'static str> {
    let layout = InstanceLayout::new(files_dir, version_id);
    // GLFW has no native library on Android; the window/input side
    // is our stub jar plus bridge callbacks. The pack list lives in
    // ainocraft-core so the verifier and this check cannot drift.
    let mut missing = ainocraft_core::missing_required_libs(&layout.natives_dir);
    // A missing Zink library is not blocking when the GL4ES
    // fallback library is present; report the primary name only
    // when no renderer in the load order can run.
    let renderer_ready = renderer
        .select_available(|name| layout.natives_dir.join(name).is_file())
        .is_some();
    if !renderer_ready {
        missing.push(renderer.opengl_libname());
    }
    missing
}

pub(crate) struct DemoState {
    pub tab: Tab,
    pub include_snapshots: bool,
    pub selected_version: String,
    pub max_memory_mb: u32,
    pub renderer: RendererBackend,
    pub manifest: Arc<Mutex<Option<VersionManifest>>>,
    pub manifest_status: Arc<Mutex<String>>,
    pub manifest_loading: Arc<Mutex<bool>>,
    pub install_progress: Arc<Mutex<InstallProgress>>,
    pub install_cancel: Arc<AtomicBool>,
    pub account_session: Option<AccountSession>,
    pub msa_client_id: String,
    pub auth_flow: Arc<Mutex<AuthFlowState>>,
    pub auth_cancel: Arc<AtomicBool>,
    pub touch_state: TouchInputState,
    pub last_events: Vec<String>,
    pub pointer_active: bool,
}

impl DemoState {
    pub fn new(files_dir: Option<&PathBuf>) -> Self {
        let account_session = files_dir.and_then(|dir| AccountStore::new(dir).load());
        let saved_client_id = files_dir
            .and_then(|dir| std::fs::read_to_string(dir.join(MSA_CLIENT_ID_FILE)).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let msa_client_id = std::env::var(MICROSOFT_CLIENT_ID_ENV)
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or(saved_client_id)
            .unwrap_or_default();

        Self {
            tab: Tab::Phase0a,
            include_snapshots: false,
            selected_version: "1.16.5".to_string(),
            max_memory_mb: 1024,
            renderer: RendererBackend::Auto,
            manifest: Arc::new(Mutex::new(None)),
            manifest_status: Arc::new(Mutex::new(
                "Tap 'Fetch Mojang Manifest' to load versions.".to_string(),
            )),
            manifest_loading: Arc::new(Mutex::new(false)),
            install_progress: Arc::new(Mutex::new(InstallProgress::default())),
            install_cancel: Arc::new(AtomicBool::new(false)),
            account_session,
            msa_client_id,
            auth_flow: Arc::new(Mutex::new(AuthFlowState {
                status: "Not signed in (Microsoft device-code flow, no password stored)."
                    .to_string(),
                ..AuthFlowState::default()
            })),
            auth_cancel: Arc::new(AtomicBool::new(false)),
            touch_state: TouchInputState::new(TouchLayout::default_minecraft()),
            last_events: Vec::new(),
            pointer_active: false,
        }
    }

    /// Pull any completed sign-in session from the background auth thread.
    pub fn sync_auth_result(&mut self) {
        if let Ok(mut flow) = self.auth_flow.lock() {
            if let Some(session) = flow.completed_session.take() {
                self.account_session = Some(session);
            }
        }
    }

    pub fn render_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.tab, Tab::Phase0a, "Play / Phase 0a");
            ui.selectable_value(&mut self.tab, Tab::Versions, "Versions");
            ui.selectable_value(&mut self.tab, Tab::Account, "Account");
            ui.selectable_value(&mut self.tab, Tab::TouchDemo, "Touch Demo");
        });
    }

    pub fn render_versions(&mut self, ui: &mut egui::Ui, files_dir: Option<&PathBuf>) {
        ui.heading("Versions & Install");
        let loading = *self
            .manifest_loading
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let status = self
            .manifest_status
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let install = self
            .install_progress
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
            ui.label("RAM (MB):");
            ui.add(egui::Slider::new(&mut self.max_memory_mb, 512..=3072).step_by(128.0));
        });

        let installed = files_dir
            .map(|dir| is_version_installed(dir, &self.selected_version))
            .unwrap_or(false);
        ui.label(format!(
            "Selected: {} {} · Java {} · Renderer: {} ({}) · RAM: {} MB",
            self.selected_version,
            if installed {
                "[installed]"
            } else {
                "[not installed]"
            },
            java_major_for_version(&self.selected_version),
            self.renderer.label(),
            self.renderer.opengl_libname(),
            self.max_memory_mb
        ));

        let manifest_opt = self
            .manifest
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();

        ui.horizontal_wrapped(|ui| {
            let selected_entry = manifest_opt.as_ref().and_then(|m| {
                m.versions
                    .iter()
                    .find(|v| v.id == self.selected_version)
                    .cloned()
            });
            let can_install = !install.running && selected_entry.is_some() && files_dir.is_some();
            if ui
                .add_enabled(can_install, egui::Button::new("Install / Verify selected"))
                .clicked()
            {
                if let (Some(entry), Some(dir)) = (selected_entry, files_dir.cloned()) {
                    self.start_version_install(entry, dir);
                }
            }
            if install.running && ui.button("Cancel download").clicked() {
                self.install_cancel.store(true, Ordering::Relaxed);
            }
        });

        if install.running || install.message != "Ready to install." {
            let frac = (install.completed as f32 / install.total.max(1) as f32).clamp(0.0, 1.0);
            ui.add(egui::ProgressBar::new(frac).show_percentage());
            ui.monospace(&install.message);
        }

        ui.label(status);
        ui.separator();

        if let Some(manifest) = manifest_opt {
            let entries = manifest.filtered(self.include_snapshots);
            egui::ScrollArea::vertical().show(ui, |ui| {
                for entry in entries.iter().take(60) {
                    let wave = support_wave(entry);
                    let java_ver = java_major_for_version(&entry.id);
                    let is_inst = files_dir
                        .map(|dir| is_version_installed(dir, &entry.id))
                        .unwrap_or(false);
                    let selected = self.selected_version == entry.id;
                    let badge = if is_inst { " [installed]" } else { "" };
                    let label = format!(
                        "{}{badge}  ·  {}  ·  Java {}",
                        entry.id,
                        wave.label(),
                        java_ver
                    );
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

    fn start_version_install(&self, entry: VersionEntry, files_dir: PathBuf) {
        self.install_cancel.store(false, Ordering::Relaxed);
        let cancel = Arc::clone(&self.install_cancel);
        let progress = Arc::clone(&self.install_progress);
        if let Ok(mut p) = progress.lock() {
            p.running = true;
            p.completed = 0;
            p.total = 1;
            p.message = format!("Starting install for {}...", entry.id);
        }
        std::thread::spawn(move || {
            let layout = InstanceLayout::new(&files_dir, &entry.id);
            let mut report = |completed: u64, total: u64, message: String| {
                if let Ok(mut p) = progress.lock() {
                    p.completed = completed;
                    p.total = total.max(1);
                    p.message = message;
                }
            };
            let result = install_version(&entry, &layout, "linux", "arm64", &cancel, &mut report);
            if let Ok(mut p) = progress.lock() {
                p.running = false;
                if let Err(err) = result {
                    p.message = format!("FAIL: {err}");
                }
            }
        });
    }

    pub fn render_account(&mut self, ui: &mut egui::Ui, files_dir: Option<&PathBuf>) {
        self.sync_auth_result();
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
                if let Ok(mut flow) = self.auth_flow.lock() {
                    flow.device_code = None;
                    flow.status = "Signed out.".to_string();
                }
            }
            return;
        }

        let (running, device_code, status) = {
            let flow = self.auth_flow.lock().unwrap_or_else(|e| e.into_inner());
            (flow.running, flow.device_code.clone(), flow.status.clone())
        };

        ui.horizontal_wrapped(|ui| {
            ui.label("Azure Client ID:");
            ui.add_enabled(
                !running,
                egui::TextEdit::singleline(&mut self.msa_client_id)
                    .hint_text(MICROSOFT_CLIENT_ID_ENV),
            );
        });

        ui.horizontal_wrapped(|ui| {
            let can_start =
                !running && !self.msa_client_id.trim().is_empty() && files_dir.is_some();
            if ui
                .add_enabled(can_start, egui::Button::new("Start Microsoft Sign-In"))
                .clicked()
            {
                if let Some(dir) = files_dir.cloned() {
                    let client_id = self.msa_client_id.trim().to_string();
                    let _ = std::fs::write(dir.join(MSA_CLIENT_ID_FILE), &client_id);
                    self.start_device_code_auth(client_id, dir);
                }
            }
            if running && ui.button("Cancel").clicked() {
                self.auth_cancel.store(true, Ordering::Relaxed);
            }
        });

        if let Some(dc) = device_code {
            ui.separator();
            ui.label(format!("Open: {}", dc.verification_uri));
            ui.heading(format!("Code: {}", dc.user_code));
            ui.label(&dc.message);
        }

        ui.separator();
        ui.label(status);
    }

    fn start_device_code_auth(&self, client_id: String, files_dir: PathBuf) {
        self.auth_cancel.store(false, Ordering::Relaxed);
        let cancel = Arc::clone(&self.auth_cancel);
        let flow = Arc::clone(&self.auth_flow);
        if let Ok(mut f) = flow.lock() {
            f.running = true;
            f.device_code = None;
            f.status = "Requesting device code from Microsoft...".to_string();
        }
        std::thread::spawn(move || {
            let dc = match request_device_code(&client_id) {
                Ok(dc) => dc,
                Err(err) => {
                    if let Ok(mut f) = flow.lock() {
                        f.running = false;
                        f.status = format!("FAIL: {err}");
                    }
                    return;
                }
            };
            let mut interval_secs = dc.interval.max(2);
            let device_code_val = dc.device_code.clone();
            if let Ok(mut f) = flow.lock() {
                f.device_code = Some(dc);
                f.status = "Waiting for sign-in confirmation in browser...".to_string();
            }

            loop {
                if cancel.load(Ordering::Relaxed) {
                    if let Ok(mut f) = flow.lock() {
                        f.running = false;
                        f.device_code = None;
                        f.status = "Sign-in cancelled.".to_string();
                    }
                    return;
                }
                std::thread::sleep(Duration::from_secs(interval_secs));
                match poll_for_token(&client_id, &device_code_val) {
                    Ok(TokenPollResult::Authorized(token)) => {
                        if let Ok(mut f) = flow.lock() {
                            f.device_code = None;
                            f.status = "Authorized! Checking Xbox Live & Minecraft ownership..."
                                .to_string();
                        }
                        match complete_minecraft_login(&token.access_token, token.refresh_token) {
                            Ok(session) => {
                                if let Err(err) = AccountStore::new(&files_dir).save(&session) {
                                    if let Ok(mut f) = flow.lock() {
                                        f.running = false;
                                        f.status = format!("Signed in, but save failed: {err}");
                                        f.completed_session = Some(session);
                                    }
                                    return;
                                }
                                if let Ok(mut f) = flow.lock() {
                                    f.running = false;
                                    f.status = format!("Signed in as {}.", session.player_name);
                                    f.completed_session = Some(session);
                                }
                            }
                            Err(err) => {
                                if let Ok(mut f) = flow.lock() {
                                    f.running = false;
                                    f.status = format!("FAIL: {err}");
                                }
                            }
                        }
                        return;
                    }
                    Ok(TokenPollResult::Pending) => {}
                    Ok(TokenPollResult::SlowDown) => {
                        interval_secs = interval_secs.saturating_add(2);
                    }
                    Ok(TokenPollResult::Expired) => {
                        if let Ok(mut f) = flow.lock() {
                            f.running = false;
                            f.device_code = None;
                            f.status = "Device code expired. Try again.".to_string();
                        }
                        return;
                    }
                    Ok(TokenPollResult::Denied) => {
                        if let Ok(mut f) = flow.lock() {
                            f.running = false;
                            f.device_code = None;
                            f.status = "Sign-in was declined.".to_string();
                        }
                        return;
                    }
                    Err(err) => {
                        if let Ok(mut f) = flow.lock() {
                            f.running = false;
                            f.device_code = None;
                            f.status = format!("FAIL: {err}");
                        }
                        return;
                    }
                }
            }
        });
    }

    pub fn render_touch_demo(&mut self, ui: &mut egui::Ui, files_dir: Option<&PathBuf>) {
        ui.heading("Touch Controls & Native Bridge");
        if let Some(dir) = files_dir {
            let missing = missing_native_libs(dir, &self.selected_version, self.renderer);
            if missing.is_empty() {
                ui.label("Native bridge: all required .so libraries present.");
            } else {
                ui.label(format!(
                    "Native bridge missing for {}: {}",
                    self.selected_version,
                    missing.join(", ")
                ));
            }
        }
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
