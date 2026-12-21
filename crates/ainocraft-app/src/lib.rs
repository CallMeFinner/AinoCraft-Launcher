//! AinoCraft Launcher app.
//!
//! Phase 0a: a diagnostic checker screen, not the final launcher
//! interface. The launcher process shows status and a Run button;
//! the :game process downloads the Java runtime, starts the JVM
//! in-process, runs the hello jar, and reports output + exit code.
//! Both processes append to one shared status file so a single
//! screenshot proves PASS or shows exactly where it failed.
//!
//! Modules: `app` owns state/UI/proof flow, `gpu` owns the wgpu
//! surface, `bridge` is the thin JNI layer (start :game activity,
//! read the hello.jar asset, finish/kill the game process),
//! `android_log` routes logs to logcat.

#[cfg(target_os = "android")]
mod android_log;
mod app;
mod bridge;
mod demo;
mod egl_bridge;
mod gpu;

use winit::event_loop::{ControlFlow, EventLoop};

use app::App;

fn run_with_event_loop(event_loop: EventLoop<()>) {
    let mut app = App::default();
    event_loop.set_control_flow(ControlFlow::Poll);
    if let Err(error) = event_loop.run_app(&mut app) {
        log::error!("event loop error: {error}");
    }
}

/// Desktop entry (development compile check). Android uses
/// `android_main` below.
pub fn run() {
    match EventLoop::new() {
        Ok(event_loop) => run_with_event_loop(event_loop),
        Err(error) => log::error!("event loop creation failed: {error}"),
    }
}

/// Android entry point, called by NativeActivity (both the
/// launcher activity and the :game activity load this library;
/// the process name decides which role runs).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_log::init();
    bridge::store_android_app(app.clone());
    match EventLoop::builder().with_android_app(app).build() {
        Ok(event_loop) => run_with_event_loop(event_loop),
        Err(error) => log::error!("event loop creation failed: {error}"),
    }
}
