//! Java runtime handling for AinoCraft Launcher.
//!
//! Phase 0a scope: download a pinned OpenJDK 8 ARM64 Android runtime,
//! verify its SHA-256, extract it into app-private storage, and start
//! the JVM in-process to run a hello-world jar. Later phases grow
//! this into multi-runtime management (Java 8/17/21 per game version).
//!
//! Modules: `pack` pins the runtime download, `download` fetches and
//! verifies it, `extract` unpacks the tar.xz, `jvm` starts the JVM
//! through the small C exit-trap shim in `native/exit_shim.c`.

mod download;
mod extract;
mod jvm;
mod native_pack;
mod pack;

pub use jvm::{run_argv, run_jar, JvmRun};
pub use native_pack::{ensure_native_pack, NativePackInstall, DEVICE_ABI};
pub use pack::RUNTIME_PACK;

use std::path::{Path, PathBuf};

/// Progress/status lines are reported through this callback so the
/// app can show them on screen (the Phase 0a checker screen) and
/// also write them to the shared status file.
pub type StatusFn<'a> = &'a mut dyn FnMut(String);

/// Result of making sure the runtime is present on disk.
#[derive(Debug)]
pub struct RuntimeInstall {
    /// Directory that acts as JAVA_HOME (contains `bin/`, `lib/`).
    pub java_home: PathBuf,
    /// Version string read from the runtime `release` file.
    pub version: String,
    /// True when this call downloaded/extracted; false when an
    /// existing verified install was reused.
    pub freshly_installed: bool,
}

/// Ensure the pinned Java 8 runtime exists under `base_dir`.
///
/// Layout: `base_dir/runtime-jre8/` is JAVA_HOME, and a marker file
/// next to it records the verified archive checksum so later runs
/// can skip the download without trusting a half-extracted tree.
pub fn ensure_runtime(base_dir: &Path, status: StatusFn) -> Result<RuntimeInstall, String> {
    let java_home = base_dir.join("runtime-jre8");
    let marker = base_dir.join("runtime-jre8.verified");
    let expected_marker = format!("{} {}", RUNTIME_PACK.file_name, RUNTIME_PACK.sha256_hex);

    if java_home.join("lib/aarch64/jli/libjli.so").is_file()
        && std::fs::read_to_string(&marker)
            .map(|text| text.trim() == expected_marker)
            .unwrap_or(false)
    {
        let version = read_release_version(&java_home);
        status(format!("Runtime already installed: Java {version}"));
        return Ok(RuntimeInstall {
            java_home,
            version,
            freshly_installed: false,
        });
    }

    std::fs::create_dir_all(base_dir).map_err(|e| format!("create {}: {e}", base_dir.display()))?;
    let archive = base_dir.join(RUNTIME_PACK.file_name);

    download::download_verified(&RUNTIME_PACK, &archive, status)?;
    extract::extract_tar_xz(&archive, &java_home, "Java runtime", status)?;

    // Only mark verified after extraction produced the key library;
    // a killed extract must not look like a good install next run.
    if !java_home.join("lib/aarch64/jli/libjli.so").is_file() {
        return Err("extract finished but libjli.so is missing".to_string());
    }
    std::fs::write(&marker, &expected_marker)
        .map_err(|e| format!("write {}: {e}", marker.display()))?;

    let version = read_release_version(&java_home);
    status(format!("Runtime ready: Java {version}"));
    Ok(RuntimeInstall {
        java_home,
        version,
        freshly_installed: true,
    })
}

/// Read `JAVA_VERSION` from the runtime `release` file, for display.
fn read_release_version(java_home: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(java_home.join("release")) else {
        return "unknown".to_string();
    };
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("JAVA_VERSION=") {
            return value.trim_matches('"').to_string();
        }
    }
    "unknown".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_version_parsing() {
        let dir = std::env::temp_dir().join("ainocraft-runtime-test-release");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(
            dir.join("release"),
            "JAVA_VERSION=\"1.8.0_482\"\nOS_ARCH=\"aarch64\"\n",
        )
        .unwrap();
        assert_eq!(read_release_version(&dir), "1.8.0_482");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
