//! Checker screen state, UI, and the Phase 0a proof flow.
//!
//! This is a diagnostic screen, not the final launcher interface.
//! Two roles share it, decided by process name:
//! - launcher process: shows status, Run button starts :game.
//! - :game process: auto-runs the proof (download runtime, start
//!   JVM, run hello.jar, trap System.exit), shows output, and can
//!   close its own process so the next run is a fresh process.
//!   Both append to one status file in app-private storage.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use ainocraft_auth::AccountStore;
use ainocraft_core::{
    build_launch_command, is_version_installed, InstanceLayout, LaunchConfig, LaunchMode,
    LaunchRequest, VersionDetails,
};

use crate::bridge;
use crate::demo::{missing_native_libs, DemoState, Tab};
use crate::egl_bridge;
use crate::gpu::{Gpu, CLEAR_COLOR};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Launcher,
    Game,
}

impl Role {
    fn detect() -> Self {
        // /proc/self/cmdline holds the process name, NUL-separated.
        let cmdline = std::fs::read_to_string("/proc/self/cmdline").unwrap_or_default();
        if cmdline.contains(":game") {
            Role::Game
        } else {
            Role::Launcher
        }
    }

    fn label(self) -> &'static str {
        match self {
            Role::Launcher => "launcher",
            Role::Game => "game",
        }
    }
}

/// Shared status lines, mirrored to the status file.
#[derive(Clone, Default)]
struct StatusLog {
    lines: Arc<Mutex<Vec<String>>>,
}

impl StatusLog {
    fn push(&self, role: Role, files_dir: Option<&PathBuf>, line: String) {
        log::info!("[{}] {line}", role.label());
        if let Some(dir) = files_dir {
            let path = dir.join("status.log");
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
            {
                let _ = writeln!(file, "[{}] {line}", role.label());
            }
        }
        if let Ok(mut lines) = self.lines.lock() {
            lines.push(line);
        }
    }

    fn snapshot(&self) -> Vec<String> {
        self.lines
            .lock()
            .map(|lines| lines.clone())
            .unwrap_or_default()
    }
}

pub(crate) struct App {
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    role: Role,
    files_dir: Option<PathBuf>,
    status: StatusLog,
    proof_started: bool,
    proof_done: Arc<Mutex<bool>>,
    last_status_read: Instant,
    demo: DemoState,
}

impl Default for App {
    fn default() -> Self {
        let files_dir = bridge::files_dir().ok();
        let demo = DemoState::new(files_dir.as_ref());
        Self {
            window: None,
            gpu: None,
            egui_ctx: egui::Context::default(),
            egui_state: None,
            role: Role::detect(),
            files_dir,
            status: StatusLog::default(),
            proof_started: false,
            proof_done: Arc::new(Mutex::new(false)),
            last_status_read: Instant::now() - Duration::from_secs(1),
            demo,
        }
    }
}

impl App {
    fn status_path(&self) -> Option<PathBuf> {
        self.files_dir.as_ref().map(|dir| dir.join("status.log"))
    }

    /// Launcher role: reload the shared status file so game-process
    /// lines appear here too.
    fn refresh_status_from_file(&mut self) {
        if self.role != Role::Launcher
            || self.last_status_read.elapsed() < Duration::from_millis(500)
        {
            return;
        }
        self.last_status_read = Instant::now();
        if let Some(dir) = &self.files_dir {
            let status_path = dir.join("status.log");
            let mut combined: Vec<String> = std::fs::read_to_string(&status_path)
                .map(|text| text.lines().map(str::to_string).collect())
                .unwrap_or_default();
            let has_java_lines = combined.iter().any(|line| line.contains("java> "));
            if !has_java_lines {
                let jvm_log_path = dir.join("jvm-output.log");
                if let Ok(jvm_text) = std::fs::read_to_string(&jvm_log_path) {
                    for line in jvm_text.lines() {
                        combined.push(format!("[jvm-output] {line}"));
                    }
                }
            }
            if let Ok(mut lines) = self.status.lines.lock() {
                *lines = combined;
            }
        }
    }

    /// Game role: run the proof once, on a worker thread so the
    /// checker screen keeps drawing status while it works.
    fn start_proof_once(&mut self) {
        if self.role != Role::Game || self.proof_started {
            return;
        }
        self.proof_started = true;
        let Some(files_dir) = self.files_dir.clone() else {
            self.status.push(
                self.role,
                None,
                "FAIL: no app-private storage path".to_string(),
            );
            return;
        };
        let status = self.status.clone();
        let proof_done = Arc::clone(&self.proof_done);
        std::thread::spawn(move || {
            run_proof(&files_dir, &status);
            if let Ok(mut done) = proof_done.lock() {
                *done = true;
            }
        });
    }

    fn render(&mut self) {
        self.refresh_status_from_file();
        self.start_proof_once();

        let status_path = self.status_path();
        let files_dir = self.files_dir.clone();
        let (Some(window), Some(gpu), Some(egui_state)) = (
            self.window.clone(),
            self.gpu.as_mut(),
            self.egui_state.as_mut(),
        ) else {
            return;
        };

        let raw_input = egui_state.take_egui_input(&window);
        let role = self.role;
        let lines = self.status.snapshot();
        let proof_done = *self.proof_done.lock().unwrap_or_else(|e| e.into_inner());
        let backend = gpu.backend_name.clone();
        let adapter = gpu.adapter_name.clone();
        let mut run_clicked = false;
        let mut play_clicked = false;
        let mut triangle_clicked = false;
        let mut close_clicked = false;

        self.demo.sync_auth_result();
        let demo = &mut self.demo;
        let full_output = self.egui_ctx.run_pass(raw_input, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    ui.heading("AinoCraft Launcher — Pure Rust");
                    ui.label(format!(
                        "Process: {} · GPU: {adapter} ({backend})",
                        role.label()
                    ));
                    if role == Role::Launcher {
                        demo.render_tabs(ui);
                    }
                    ui.separator();

                    let active_tab = if role == Role::Game {
                        Tab::Phase0a
                    } else {
                        demo.tab
                    };

                    match active_tab {
                        Tab::Phase0a => {
                            let ver = demo.selected_version.clone();
                            let installed = files_dir
                                .as_ref()
                                .map(|dir| is_version_installed(dir, &ver))
                                .unwrap_or(false);
                            let signed_in = demo.account_session.is_some();
                            let missing_natives = files_dir
                                .as_ref()
                                .map(|dir| missing_native_libs(dir, &ver, demo.renderer))
                                .unwrap_or_default();

                            match role {
                                Role::Launcher => {
                                    ui.horizontal_wrapped(|ui| {
                                        if ui
                                            .add_sized(
                                                [240.0, 50.0],
                                                egui::Button::new("▶ Run Phase 0a proof"),
                                            )
                                            .clicked()
                                        {
                                            run_clicked = true;
                                        }
                                        if ui
                                            .add_sized(
                                                [200.0, 50.0],
                                                egui::Button::new("▶ Triangle test"),
                                            )
                                            .clicked()
                                        {
                                            triangle_clicked = true;
                                        }
                                        let can_play = installed && signed_in;
                                        if ui
                                            .add_enabled(
                                                can_play,
                                                egui::Button::new(format!("▶ Launch {ver}"))
                                                    .min_size(egui::vec2(220.0, 50.0)),
                                            )
                                            .clicked()
                                        {
                                            play_clicked = true;
                                        }
                                    });
                                    let mut notes = Vec::new();
                                    if !signed_in {
                                        notes.push("sign in on Account tab");
                                    }
                                    if !installed {
                                        notes.push("install version on Versions tab");
                                    }
                                    if !missing_natives.is_empty() {
                                        notes.push("LWJGL/GL4ES native bridge not yet bundled");
                                    }
                                    if !notes.is_empty() {
                                        ui.label(format!(
                                            "Remaining for play: {}",
                                            notes.join(" · ")
                                        ));
                                    }
                                }
                                Role::Game => {
                                    if proof_done
                                        && ui
                                            .add_sized(
                                                [320.0, 56.0],
                                                egui::Button::new(
                                                    "Close game process (fresh next run)",
                                                ),
                                            )
                                            .clicked()
                                    {
                                        close_clicked = true;
                                    }
                                }
                            }
                            ui.separator();

                            egui::ScrollArea::vertical()
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    for line in &lines {
                                        ui.monospace(line);
                                    }
                                });
                        }
                        Tab::Versions => demo.render_versions(ui, files_dir.as_ref()),
                        Tab::Account => demo.render_account(ui, files_dir.as_ref()),
                        Tab::TouchDemo => demo.render_touch_demo(ui, files_dir.as_ref()),
                    }
                });
            });
        });

        if run_clicked || play_clicked || triangle_clicked {
            // Clear the previous run's status and JVM output so this
            // run's lines are unambiguous in a screenshot.
            if let Some(path) = &status_path {
                let _ = std::fs::write(path, "");
            }
            if let Some(dir) = &files_dir {
                let _ = std::fs::remove_file(dir.join("jvm-output.log"));
                let request = if triangle_clicked {
                    LaunchRequest::triangle()
                } else if play_clicked {
                    LaunchRequest::minecraft(
                        self.demo.selected_version.clone(),
                        self.demo.max_memory_mb,
                        self.demo.renderer,
                    )
                } else {
                    LaunchRequest::phase0a()
                };
                if let Err(error) = request.save(dir) {
                    self.status.push(
                        self.role,
                        files_dir.as_ref(),
                        format!("FAIL: save launch request: {error}"),
                    );
                }
            }
            if let Ok(mut lines) = self.status.lines.lock() {
                lines.clear();
            }
            match bridge::start_game_activity() {
                Ok(()) => self.status.push(
                    self.role,
                    files_dir.as_ref(),
                    if triangle_clicked {
                        "Started :game process (triangle test)...".to_string()
                    } else if play_clicked {
                        format!(
                            "Started :game process for Minecraft {}...",
                            self.demo.selected_version
                        )
                    } else {
                        "Started :game process (Phase 0a proof)...".to_string()
                    },
                ),
                Err(error) => self.status.push(
                    self.role,
                    files_dir.as_ref(),
                    format!("FAIL: start game activity: {error}"),
                ),
            }
        }
        if close_clicked {
            bridge::finish_and_kill_process();
        }

        let paint_jobs = self
            .egui_ctx
            .tessellate(full_output.shapes, full_output.pixels_per_point);
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [gpu.config.width, gpu.config.height],
            pixels_per_point: full_output.pixels_per_point,
        };
        for (id, deltas) in &full_output.textures_delta.set {
            for delta in deltas {
                gpu.egui_renderer
                    .update_texture(&gpu.device, &gpu.queue, *id, delta);
            }
        }

        let frame = match gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated => {
                gpu.resize(gpu.config.width, gpu.config.height);
                return;
            }
            _ => return,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ainocraft checker"),
            });
        let user_buffers = gpu.egui_renderer.update_buffers(
            &gpu.device,
            &gpu.queue,
            &mut encoder,
            &paint_jobs,
            &screen,
        );
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ainocraft checker pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(CLEAR_COLOR),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime();
            gpu.egui_renderer.render(&mut pass, &paint_jobs, &screen);
        }
        gpu.queue.submit(
            user_buffers
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
        gpu.queue.present(frame);
        for id in &full_output.textures_delta.free {
            gpu.egui_renderer.free_texture(id);
        }
        window.request_redraw();
    }
}

/// Dispatch the `:game` process worker thread based on `launch_request.json`.
fn run_proof(files_dir: &PathBuf, status: &StatusLog) {
    let request = LaunchRequest::load(files_dir);
    match request.action {
        LaunchMode::Phase0a => run_phase0a_proof(files_dir, status),
        LaunchMode::Triangle => run_triangle_test(files_dir, status),
        LaunchMode::Minecraft {
            version_id,
            max_memory_mb,
            renderer,
        } => run_minecraft_launch(files_dir, status, &version_id, max_memory_mb, renderer),
    }
}

/// Launch an installed Minecraft version in `:game`.
fn run_minecraft_launch(
    files_dir: &PathBuf,
    status: &StatusLog,
    version_id: &str,
    max_memory_mb: u32,
    renderer: ainocraft_core::RendererBackend,
) {
    let role = Role::Game;
    let mut report = |line: String| status.push(role, Some(files_dir), line);

    report(format!(
        "Preparing Minecraft {version_id} ({max_memory_mb} MB, {})",
        renderer.label()
    ));

    let Some(session) = AccountStore::new(files_dir).load() else {
        report("FAIL: no signed-in Microsoft account found.".to_string());
        return;
    };

    let layout = InstanceLayout::new(files_dir, version_id);
    let version_json = match std::fs::read_to_string(layout.version_json_path()) {
        Ok(text) => text,
        Err(err) => {
            report(format!("FAIL: read version json: {err}"));
            return;
        }
    };
    let details = match VersionDetails::from_json(&version_json) {
        Ok(details) => details,
        Err(err) => {
            report(format!("FAIL: parse version json: {err}"));
            return;
        }
    };

    let missing = missing_native_libs(files_dir, version_id, renderer);
    if !missing.is_empty() {
        report(format!(
            "BLOCKED: missing Android native bridge libraries in {}: {}",
            layout.natives_dir.display(),
            missing.join(", ")
        ));
        report("Game files and account are ready; LWJGL3/GL4ES native pack is next.".to_string());
        return;
    }

    // Degrade to the fallback renderer when the chosen one's
    // library is absent, instead of failing the launch.
    let renderer = renderer
        .select_available(|name| layout.natives_dir.join(name).is_file())
        .unwrap_or_else(|| renderer.resolved());
    report(format!("Renderer: {}", renderer.label()));
    for (key, value) in renderer.env_vars() {
        std::env::set_var(key, value);
    }

    match ainocraft_runtime::ensure_native_pack(files_dir, &mut report) {
        Ok(pack) => report(format!(
            "Native pack v{} at {}",
            pack.pack_version,
            pack.natives_dir.display()
        )),
        Err(error) => report(format!("Native pack: {error}")),
    }
    match egl_bridge::init_egl() {
        Ok(info) => report(info),
        Err(error) => {
            report(format!("BLOCKED: surface/EGL bridge: {error}"));
            return;
        }
    }

    let install = match ainocraft_runtime::ensure_runtime(files_dir, &mut report) {
        Ok(install) => install,
        Err(error) => {
            report(format!("FAIL: runtime install: {error}"));
            return;
        }
    };

    let cfg = LaunchConfig {
        player_name: session.player_name,
        player_uuid: session.player_uuid,
        access_token: session.mc_access_token,
        user_type: "msa".to_string(),
        max_memory_mb,
        renderer,
        os_name: "linux".to_string(),
        os_arch: "arm64".to_string(),
    };
    let cmd = build_launch_command(&details, &layout, &cfg);
    let argv = cmd.to_argv();
    report(format!(
        "Launching {} ({} classpath entries, {} args)...",
        cmd.main_class,
        cmd.classpath.len(),
        argv.len()
    ));

    match ainocraft_runtime::run_argv(&install.java_home, &argv, files_dir, &mut report) {
        Ok(run) => {
            for line in run
                .output
                .lines()
                .rev()
                .take(40)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                report(format!("java> {line}"));
            }
            report(format!(
                "Minecraft exited: code {} (trapped={})",
                run.exit_code, run.trapped_exit
            ));
        }
        Err(error) => report(format!("FAIL: JVM launch: {error}")),
    }
}

/// The Phase 0a proof itself, run on the game-process worker thread.
/// Phase 3 gate: triangle through GLFW stub + GL4ES + EGL swap.
fn run_triangle_test(files_dir: &PathBuf, status: &StatusLog) {
    let role = Role::Game;
    let mut report = |line: String| status.push(role, Some(files_dir), line);
    report("Triangle test started in :game process".to_string());

    let pack = match ainocraft_runtime::ensure_native_pack(files_dir, &mut report) {
        Ok(pack) => pack,
        Err(error) => {
            report(format!("BLOCKED: native pack: {error}"));
            return;
        }
    };
    match egl_bridge::init_egl() {
        Ok(info) => report(info),
        Err(error) => {
            report(format!("BLOCKED: surface/EGL bridge: {error}"));
            return;
        }
    }
    let install = match ainocraft_runtime::ensure_runtime(files_dir, &mut report) {
        Ok(install) => install,
        Err(error) => {
            report(format!("FAIL: runtime install: {error}"));
            return;
        }
    };
    let jar_path = files_dir.join("triangle.jar");
    match bridge::read_asset("triangle.jar") {
        Ok(bytes) => {
            if let Err(error) = std::fs::write(&jar_path, &bytes) {
                report(format!("FAIL: write triangle.jar: {error}"));
                return;
            }
            report(format!("triangle.jar ready ({} bytes)", bytes.len()));
        }
        Err(error) => {
            report(format!("FAIL: read triangle.jar asset: {error}"));
            return;
        }
    }
    let (width, height) = egl_bridge::window_size();
    let bridge_lib = app_library_path().unwrap_or_default();
    let classpath = format!(
        "{}:{}",
        jar_path.display(),
        pack.natives_dir.join("ainocraft-glfw-stub.jar").display()
    );
    let argv = vec![
        "java".to_string(),
        "-Djava.awt.headless=true".to_string(),
        format!("-Dainocraft.nativesDir={}", pack.natives_dir.display()),
        format!("-Dainocraft.windowWidth={}", width.max(1)),
        format!("-Dainocraft.windowHeight={}", height.max(1)),
        format!("-Dainocraft.bridgeLib={bridge_lib}"),
        "-cp".to_string(),
        classpath,
        "com.ainsoft.ainocraft.triangle.Triangle".to_string(),
    ];
    match ainocraft_runtime::run_argv(&install.java_home, &argv, files_dir, &mut report) {
        Ok(run) => {
            for line in run.output.lines() {
                report(format!("java> {line}"));
            }
            if run.output.contains("AINOCRAFT-TRIANGLE-OK") && run.exit_code == 7 {
                report("RESULT: PASS — triangle drawn, exit code 7 trapped".to_string());
            } else {
                report(format!(
                    "RESULT: FAIL — exit_code={}, trapped={}",
                    run.exit_code, run.trapped_exit
                ));
            }
        }
        Err(error) => report(format!("FAIL: JVM run: {error}")),
    }
}

/// Path of this app's own .so, for the stub jar to load the EGL
/// swap + triangle JNI entries into the OpenJDK JVM.
fn app_library_path() -> Option<String> {
    let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
    for line in maps.lines() {
        if line.contains("libainocraft_app.so") {
            if let Some(path) = line.split_whitespace().last() {
                return Some(path.to_string());
            }
        }
    }
    None
}

fn run_phase0a_proof(files_dir: &PathBuf, status: &StatusLog) {
    let role = Role::Game;
    let mut report = |line: String| status.push(role, Some(files_dir), line);

    report("Phase 0a proof started in :game process".to_string());

    let install = match ainocraft_runtime::ensure_runtime(files_dir, &mut report) {
        Ok(install) => install,
        Err(error) => {
            report(format!("FAIL: runtime install: {error}"));
            return;
        }
    };

    // hello.jar is compiled from hello/Hello.java at build time and
    // packaged as an APK asset; write it next to the runtime.
    let jar_path = files_dir.join("hello.jar");
    match bridge::read_asset("hello.jar") {
        Ok(bytes) => {
            if let Err(error) = std::fs::write(&jar_path, &bytes) {
                report(format!("FAIL: write hello.jar: {error}"));
                return;
            }
            report(format!("hello.jar ready ({} bytes)", bytes.len()));
        }
        Err(error) => {
            report(format!("FAIL: read hello.jar asset: {error}"));
            return;
        }
    }

    match ainocraft_runtime::run_jar(&install.java_home, &jar_path, files_dir, &mut report) {
        Ok(run) => {
            for line in run.output.lines() {
                report(format!("java> {line}"));
            }
            let hello_ok = run.output.contains("AINOCRAFT-HELLO-OK");
            if hello_ok && run.exit_code == 7 {
                report(format!(
                    "RESULT: PASS — hello ran, exit code 7{}",
                    if run.trapped_exit {
                        ", System.exit trapped"
                    } else {
                        ""
                    }
                ));
            } else {
                report(format!(
                    "RESULT: FAIL — hello_ok={hello_ok}, exit_code={}, trapped={}",
                    run.exit_code, run.trapped_exit
                ));
            }
        }
        Err(error) => report(format!("FAIL: JVM run: {error}")),
    }
}

/// ANativeWindow pointer for the EGL bridge (Android only).
fn native_window_ptr(window: &Window) -> usize {
    #[cfg(target_os = "android")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(handle) = window.window_handle() {
            if let RawWindowHandle::AndroidNdk(handle) = handle.as_raw() {
                return handle.a_native_window.as_ptr() as usize;
            }
        }
        0
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = window;
        0
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = Arc::new(
                event_loop
                    .create_window(Window::default_attributes().with_title("AinoCraft"))
                    .expect("create window"),
            );
            self.egui_state = Some(egui_winit::State::new(
                self.egui_ctx.clone(),
                egui::ViewportId::ROOT,
                &window,
                Some(window.scale_factor() as f32),
                None,
                None,
            ));
            self.window = Some(window);
        }
        if let Some(window) = &self.window {
            let size = window.inner_size();
            egl_bridge::set_native_window(native_window_ptr(window), size.width, size.height);
        }
        if self.gpu.is_none() {
            if let Some(window) = self.window.clone() {
                self.gpu = Gpu::new(window);
            }
        }
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        egl_bridge::shutdown();
        // Android can take the surface away; drop GPU state and
        // recreate it on resume.
        self.gpu = None;
        // egui uploads its font atlas once; a fresh GPU renderer
        // needs a fresh context or the UI renders blank.
        self.egui_ctx = egui::Context::default();
        self.egui_state = None;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let (Some(window), Some(egui_state)) = (&self.window, &mut self.egui_state) {
            let _ = egui_state.on_window_event(window, &event);
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => self.render(),
            _ => {}
        }
    }
}
