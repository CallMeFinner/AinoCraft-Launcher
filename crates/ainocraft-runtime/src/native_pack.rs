//! Download, extract, and verify the native pack.
//!
//! Same pattern as the Java runtime: the archive is pinned by
//! SHA-256 in `ainocraft-core`, downloaded to app-private
//! storage, extracted flat into `native-pack/`, and every file
//! is verified against the pack manifest before the game may
//! load it. Until the first pack release is published the pin
//! is empty and this fails with a clear message.

use std::path::{Path, PathBuf};

use ainocraft_core::{NativePackManifest, NATIVE_PACK_DOWNLOAD};

use crate::pack::RuntimePack;
use crate::{download, extract, StatusFn};

/// Device ABI this build targets. Arm64 first; other ABIs get
/// their own pack release later.
pub const DEVICE_ABI: &str = "arm64-v8a";

/// Result of making sure the native pack is present on disk.
#[derive(Debug)]
pub struct NativePackInstall {
    /// Directory holding the verified `.so` files + stub jar.
    pub natives_dir: PathBuf,
    pub pack_version: String,
    pub freshly_installed: bool,
}

fn verified_manifest(natives_dir: &Path) -> Option<NativePackManifest> {
    let json = std::fs::read_to_string(natives_dir.join("manifest.json")).ok()?;
    let manifest = NativePackManifest::parse(&json).ok()?;
    manifest.verify(natives_dir, DEVICE_ABI).ok()?;
    Some(manifest)
}

/// Ensure the pinned native pack exists under `base_dir`.
pub fn ensure_native_pack(base_dir: &Path, status: StatusFn) -> Result<NativePackInstall, String> {
    let natives_dir = base_dir.join("native-pack");
    if let Some(manifest) = verified_manifest(&natives_dir) {
        status(format!(
            "Native pack v{} already installed and verified",
            manifest.pack_version
        ));
        return Ok(NativePackInstall {
            natives_dir,
            pack_version: manifest.pack_version,
            freshly_installed: false,
        });
    }

    if !NATIVE_PACK_DOWNLOAD.is_published() {
        return Err(
            "native pack release not published yet (pin empty in native_pack.rs)".to_string(),
        );
    }

    std::fs::create_dir_all(base_dir).map_err(|e| format!("create {}: {e}", base_dir.display()))?;
    let archive = base_dir.join(NATIVE_PACK_DOWNLOAD.file_name);
    let pack = RuntimePack {
        label: "native pack",
        url: NATIVE_PACK_DOWNLOAD.url,
        file_name: NATIVE_PACK_DOWNLOAD.file_name,
        sha256_hex: NATIVE_PACK_DOWNLOAD.sha256_hex,
        size_bytes: NATIVE_PACK_DOWNLOAD.size_bytes,
    };
    download::download_verified(&pack, &archive, status)?;
    extract::extract_tar_xz(&archive, &natives_dir, "native pack", status)?;

    let manifest = verified_manifest(&natives_dir)
        .ok_or_else(|| "native pack manifest verification failed after extract".to_string())?;
    status(format!(
        "Native pack v{} installed and verified ({} files)",
        manifest.pack_version,
        manifest.files.len()
    ));
    Ok(NativePackInstall {
        natives_dir,
        pack_version: manifest.pack_version,
        freshly_installed: true,
    })
}
