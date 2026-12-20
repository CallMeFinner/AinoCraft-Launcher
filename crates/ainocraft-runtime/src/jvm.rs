//! Start the JVM in-process and run a jar.
//!
//! There is no `java` executable on Android, so the runtime's
//! native libraries are dlopened in dependency order and the JVM
//! is entered through `JLI_Launch` in libjli — the same entry the
//! desktop `java` launcher uses. System.exit is trapped by the C
//! shim (see native/exit_shim.c); stdout/stderr are redirected to
//! a file so the checker screen can show exactly what Java printed.

use std::ffi::{c_char, c_int, c_void, CString};
use std::path::{Path, PathBuf};

use crate::StatusFn;

/// Outcome of one JVM run.
#[derive(Debug)]
pub struct JvmRun {
    /// Exit code: JLI_Launch's return, or the trapped System.exit code.
    pub exit_code: i32,
    /// True when System.exit was intercepted by the exit trap.
    pub trapped_exit: bool,
    /// Everything the jar printed to stdout/stderr.
    pub output: String,
}

type JliLaunch = unsafe extern "C" fn(
    c_int,                // argc
    *mut *mut c_char,     // argv
    c_int,                // jargc
    *const *const c_char, // jargv
    c_int,                // appclassc
    *const *const c_char, // appclassv
    *const c_char,        // fullversion
    *const c_char,        // dotversion
    *const c_char,        // pname
    *const c_char,        // lname
    u8,                   // javaargs (jboolean)
    u8,                   // cpwildcard (jboolean)
    u8,                   // javaw (jboolean)
    c_int,                // ergo
) -> c_int;

extern "C" {
    fn ainocraft_install_exit_hooks(path_prefix: *const c_char) -> c_int;
    fn ainocraft_run_trapped(
        function: extern "C" fn(*mut c_void) -> c_int,
        arg: *mut c_void,
        trapped: *mut c_int,
    ) -> c_int;
    fn ainocraft_redirect_stdio(path: *const c_char) -> c_int;
    fn ainocraft_restore_stdio();
}

struct LaunchArgs {
    launch: JliLaunch,
    argv: Vec<CString>,
}

extern "C" fn launch_trampoline(arg: *mut c_void) -> c_int {
    // SAFETY: arg points at a LaunchArgs owned by run_jar, which
    // outlives this call (the trap longjmps back into run_jar).
    let args = unsafe { &*(arg as *const LaunchArgs) };
    let mut argv_ptrs: Vec<*mut c_char> = args
        .argv
        .iter()
        .map(|text| text.as_ptr() as *mut c_char)
        .collect();
    // SAFETY: argv_ptrs points into args.argv CStrings, alive here.
    unsafe {
        (args.launch)(
            argv_ptrs.len() as c_int,
            argv_ptrs.as_mut_ptr(),
            0,
            std::ptr::null(),
            0,
            std::ptr::null(),
            c"1.8.0".as_ptr(),
            c"1.8".as_ptr(),
            c"java".as_ptr(),
            c"java".as_ptr(),
            0,
            0,
            0,
            0,
        )
    }
}

/// Native libraries to preload, in dependency order, relative to
/// JAVA_HOME. Preloading by full path registers each SONAME so
/// later DT_NEEDED lookups resolve inside the extracted runtime.
///
/// Order is load-bearing: Android's linker namespace does not
/// search the extracted runtime directory for transitive
/// dependencies (setting LD_LIBRARY_PATH in-process does not help
/// the already-created namespace), so every library must already
/// be loaded before a dependent that names it in DT_NEEDED.
/// Verified with readelf -d on the pinned runtime archive:
/// libverify needs libjvm; libjava needs libjvm + libverify;
/// libnet/libzip/libmanagement need libjava; libnio needs
/// libjava + libnet; libinstrument needs libtinyiconv + libjli.
/// Device-confirmed 2026-12-20: libjava before libverify failed
/// with `library "libverify.so" not found` on the OPPO A3x.
const PRELOAD_LIBS: &[&str] = &[
    "lib/aarch64/jli/libjli.so",
    "lib/aarch64/server/libjvm.so",
    "lib/aarch64/libverify.so",
    "lib/aarch64/libjava.so",
    "lib/aarch64/libtinyiconv.so",
    "lib/aarch64/libnet.so",
    "lib/aarch64/libnio.so",
    "lib/aarch64/libzip.so",
    "lib/aarch64/libinstrument.so",
    "lib/aarch64/libmanagement.so",
];

/// Run `jar_path` on the runtime at `java_home`, in this process.
///
/// `work_dir` becomes HOME/TMPDIR and holds the captured log.
/// Call this from the :game process: if the exit trap ever fails
/// to bind, only that process dies.
pub fn run_jar(
    java_home: &Path,
    jar_path: &Path,
    work_dir: &Path,
    status: StatusFn,
) -> Result<JvmRun, String> {
    let argv = vec![
        "java".to_string(),
        "-Djava.awt.headless=true".to_string(),
        "-jar".to_string(),
        jar_path.to_string_lossy().into_owned(),
    ];
    run_argv(java_home, &argv, work_dir, status)
}

/// Run an arbitrary `JLI_Launch` argv vector on the runtime at
/// `java_home`, in this process.
///
/// Used both by the Phase 0a proof (`run_jar`) and to launch
/// Minecraft's main class with its full classpath and arguments.
pub fn run_argv(
    java_home: &Path,
    argv: &[String],
    work_dir: &Path,
    status: StatusFn,
) -> Result<JvmRun, String> {
    if argv.is_empty() {
        return Err("argv must not be empty".to_string());
    }
    std::fs::create_dir_all(work_dir).map_err(|e| format!("create {}: {e}", work_dir.display()))?;
    set_environment(java_home, work_dir);

    status("Loading JVM libraries...".to_string());
    let launch = preload_libraries(java_home, status)?;

    let java_home_c = CString::new(java_home.to_string_lossy().into_owned())
        .map_err(|_| "JAVA_HOME contains NUL".to_string())?;
    // SAFETY: java_home_c is a live NUL-terminated path prefix.
    let patched_slots = unsafe { ainocraft_install_exit_hooks(java_home_c.as_ptr()) };
    status(format!(
        "Exit hooks installed ({patched_slots} GOT/PLT slots patched)"
    ));

    let log_path = work_dir.join("jvm-output.log");
    let log_c = CString::new(log_path.to_string_lossy().into_owned())
        .map_err(|_| "log path contains NUL".to_string())?;

    let mut c_argv = Vec::with_capacity(argv.len());
    for arg in argv {
        c_argv.push(
            CString::new(arg.as_str()).map_err(|_| format!("JVM arg contains NUL: {arg}"))?,
        );
    }

    let args = Box::into_raw(Box::new(LaunchArgs {
        launch,
        argv: c_argv,
    }));

    status("Starting JVM (JLI_Launch)...".to_string());
    // SAFETY: log_c is a live NUL-terminated path for the call.
    let redirect_rc = unsafe { ainocraft_redirect_stdio(log_c.as_ptr()) };
    if redirect_rc != 0 {
        status("WARN: stdio redirect failed; Java output may not be captured".to_string());
    }
    let mut trapped: c_int = 0;
    // SAFETY: args is heap-allocated and only dropped below when the
    // worker thread finished normally (not detached on trapped exit).
    let exit_code =
        unsafe { ainocraft_run_trapped(launch_trampoline, args as *mut c_void, &mut trapped) };
    if redirect_rc == 0 {
        // SAFETY: stdio was redirected above.
        unsafe { ainocraft_restore_stdio() };
    }
    let trapped_exit = trapped != 0;
    if !trapped_exit {
        // SAFETY: worker thread was joined, so no other thread accesses args.
        unsafe { drop(Box::from_raw(args)) };
    }

    let output = std::fs::read_to_string(&log_path).unwrap_or_default();
    status(format!(
        "JVM finished: exit code {exit_code}{}",
        if trapped_exit {
            " (System.exit trapped, app survived)"
        } else {
            ""
        }
    ));
    Ok(JvmRun {
        exit_code,
        trapped_exit,
        output,
    })
}

fn set_environment(java_home: &Path, work_dir: &Path) {
    let lib_dir = java_home.join("lib/aarch64");
    let library_path = [lib_dir.clone(), lib_dir.join("server"), lib_dir.join("jli")]
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(":");

    // The JVM locates itself through JAVA_HOME and its libraries
    // through LD_LIBRARY_PATH; HOME/TMPDIR keep it inside app data.
    std::env::set_var("JAVA_HOME", java_home);
    std::env::set_var("HOME", work_dir);
    std::env::set_var("TMPDIR", work_dir);
    std::env::set_var("LD_LIBRARY_PATH", library_path);
    std::env::set_var("PATH", java_home.join("bin"));
}

fn preload_libraries(java_home: &Path, status: StatusFn) -> Result<JliLaunch, String> {
    use libloading::os::unix::{Library, RTLD_GLOBAL, RTLD_NOW};

    let mut jli_launch: Option<JliLaunch> = None;
    for relative in PRELOAD_LIBS {
        let path: PathBuf = java_home.join(relative);
        // SAFETY: loading the runtime's own libraries by full path
        // is the point of this proof; handles are leaked on purpose
        // because the JVM must stay loaded for the process lifetime.
        let library = unsafe { Library::open(Some(&path), RTLD_NOW | RTLD_GLOBAL) }
            .map_err(|e| format!("dlopen {} failed: {e}", path.display()))?;
        status(format!("Loaded {relative}"));
        if *relative == PRELOAD_LIBS[0] {
            // SAFETY: JLI_Launch is libjli's documented entry point
            // with the signature declared above.
            let symbol = unsafe { library.get::<JliLaunch>(b"JLI_Launch") }
                .map_err(|e| format!("JLI_Launch not found in libjli.so: {e}"))?;
            jli_launch = Some(*symbol);
        }
        std::mem::forget(library);
    }
    jli_launch.ok_or_else(|| "libjli.so was not loaded".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn position(name: &str) -> usize {
        PRELOAD_LIBS
            .iter()
            .position(|path| path.ends_with(name))
            .unwrap_or_else(|| panic!("{name} missing from PRELOAD_LIBS"))
    }

    /// DT_NEEDED chain from readelf -d on the pinned runtime:
    /// each dependency must preload before its dependents, or
    /// Android's namespace cannot resolve it (device FAIL
    /// 2026-12-20: libjava before libverify).
    #[test]
    fn preload_order_respects_dt_needed() {
        let edges = [
            ("libjvm.so", "libverify.so"),
            ("libjvm.so", "libjava.so"),
            ("libverify.so", "libjava.so"),
            ("libjava.so", "libnet.so"),
            ("libjava.so", "libnio.so"),
            ("libnet.so", "libnio.so"),
            ("libjava.so", "libzip.so"),
            ("libtinyiconv.so", "libinstrument.so"),
            ("libjli.so", "libinstrument.so"),
            ("libjava.so", "libmanagement.so"),
        ];
        for (dependency, dependent) in edges {
            assert!(
                position(dependency) < position(dependent),
                "{dependency} must preload before {dependent}"
            );
        }
    }
}
