//! Download a runtime archive and verify its SHA-256.
//!
//! The archive is only trusted after the checksum matches the pin
//! in `pack.rs`; a mismatch deletes the file and fails loudly
//! instead of extracting something unexpected.

use std::io::{Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::pack::RuntimePack;
use crate::StatusFn;

/// Download `pack` to `destination`, reporting percent progress,
/// then verify size and SHA-256 against the pin.
pub fn download_verified(
    pack: &RuntimePack,
    destination: &Path,
    status: StatusFn,
) -> Result<(), String> {
    status(format!(
        "Downloading {} ({:.1} MB)...",
        pack.label,
        pack.size_bytes as f64 / 1_000_000.0
    ));

    let response = ureq::get(pack.url)
        .call()
        .map_err(|e| format!("download request failed: {e}"))?;
    let mut reader = response.into_reader();

    let partial = destination.with_extension("part");
    let mut file = std::fs::File::create(&partial)
        .map_err(|e| format!("create {}: {e}", partial.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut done: u64 = 0;
    let mut last_percent: u64 = u64::MAX;

    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|e| format!("download read failed: {e}"))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .map_err(|e| format!("write {}: {e}", partial.display()))?;
        hasher.update(&buffer[..read]);
        done += read as u64;

        let percent = done.saturating_mul(100) / pack.size_bytes.max(1);
        if percent != last_percent && percent.is_multiple_of(5) {
            last_percent = percent;
            status(format!("Downloading {}... {percent}%", pack.label));
        }
    }
    file.flush()
        .map_err(|e| format!("flush {}: {e}", partial.display()))?;
    drop(file);

    if done != pack.size_bytes {
        let _ = std::fs::remove_file(&partial);
        return Err(format!(
            "download size mismatch: got {done} bytes, expected {}",
            pack.size_bytes
        ));
    }
    let digest = format!("{:x}", hasher.finalize());
    if digest != pack.sha256_hex {
        let _ = std::fs::remove_file(&partial);
        return Err(format!(
            "SHA-256 mismatch: got {digest}, expected {}",
            pack.sha256_hex
        ));
    }
    std::fs::rename(&partial, destination)
        .map_err(|e| format!("rename to {}: {e}", destination.display()))?;
    status("Download verified (SHA-256 OK)".to_string());
    Ok(())
}
