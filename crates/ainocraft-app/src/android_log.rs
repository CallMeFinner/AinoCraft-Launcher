//! Logcat bridge for Android, with no extra crates.
//!
//! On Android, stdout/stderr go nowhere, so log output and panic
//! messages are invisible unless written to logcat.
//! View with: `adb logcat -s AinoCraft`.

use std::ffi::{c_char, c_int, CStr, CString};

#[link(name = "log")]
extern "C" {
    fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

const TAG: &CStr = c"AinoCraft";

// android/log.h priorities.
const PRIORITY_TRACE: c_int = 2;
const PRIORITY_DEBUG: c_int = 3;
const PRIORITY_INFO: c_int = 4;
const PRIORITY_WARN: c_int = 5;
const PRIORITY_ERROR: c_int = 6;

fn write(priority: c_int, message: &str) {
    let Ok(text) = CString::new(message.replace('\0', " ")) else {
        return;
    };
    // SAFETY: both pointers come from live, NUL-terminated values.
    unsafe {
        __android_log_write(priority, TAG.as_ptr(), text.as_ptr());
    }
}

struct AndroidLogger;

impl log::Log for AndroidLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let priority = match record.level() {
            log::Level::Error => PRIORITY_ERROR,
            log::Level::Warn => PRIORITY_WARN,
            log::Level::Info => PRIORITY_INFO,
            log::Level::Debug => PRIORITY_DEBUG,
            log::Level::Trace => PRIORITY_TRACE,
        };
        write(priority, &format!("{}", record.args()));
    }

    fn flush(&self) {}
}

static LOGGER: AndroidLogger = AndroidLogger;

/// Install the logcat logger and a panic hook that reports to it.
pub fn init() {
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Info);
    std::panic::set_hook(Box::new(|info| {
        write(PRIORITY_ERROR, &format!("panic: {info}"));
    }));
}
