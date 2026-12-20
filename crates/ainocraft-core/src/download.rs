//! SHA-1 verification and atomic file downloads for game files.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use sha1::{Digest, Sha1};

use crate::assets::{asset_object_url, AssetIndex};
use crate::instance::InstanceLayout;
use crate::manifest::VersionEntry;
use crate::version::{fetch_version_details, VersionDetails};

/// Progress callback `(completed_bytes, total_bytes, status_line)`.
pub type ProgressFn<'a> = &'a mut dyn FnMut(u64, u64, String);

/// One file to download and verify against Mojang's SHA-1 hash.
#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub label: String,
    pub url: String,
    pub path: PathBuf,
    pub sha1: String,
    pub size: u64,
}

/// Convert raw bytes to lowercase hex without an extra crate.
pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn sha1_hex_bytes(data: &[u8]) -> String {
    let digest = Sha1::digest(data);
    to_hex(&digest)
}

pub fn sha1_hex_file(path: &Path) -> Result<String, String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(to_hex(&hasher.finalize()))
}

/// Return true if `path` exists and matches `expected_sha1`.
pub fn verify_file(path: &Path, expected_sha1: &str) -> bool {
    if !path.exists() {
        return false;
    }
    sha1_hex_file(path)
        .map(|actual| actual.eq_ignore_ascii_case(expected_sha1))
        .unwrap_or(false)
}

/// Build the download plan for client jar, asset index, and libraries
/// allowed on `(os_name, os_arch)`.
pub fn build_download_plan(
    details: &VersionDetails,
    layout: &InstanceLayout,
    os_name: &str,
    os_arch: &str,
) -> Vec<DownloadItem> {
    let mut items = Vec::new();

    items.push(DownloadItem {
        label: format!("client {}.jar", details.id),
        url: details.downloads.client.url.clone(),
        path: layout.client_jar_path(),
        sha1: details.downloads.client.sha1.clone(),
        size: details.downloads.client.size,
    });

    items.push(DownloadItem {
        label: format!("asset index {}.json", details.asset_index.id),
        url: details.asset_index.url.clone(),
        path: layout.asset_index_path(&details.asset_index.id),
        sha1: details.asset_index.sha1.clone(),
        size: details.asset_index.size,
    });

    for lib in details.active_libraries(os_name, os_arch) {
        if let Some(artifact) = lib.downloads.as_ref().and_then(|d| d.artifact.as_ref()) {
            if let Some(rel_path) = &artifact.path {
                items.push(DownloadItem {
                    label: lib.name.clone(),
                    url: artifact.url.clone(),
                    path: layout.libraries_dir.join(rel_path),
                    sha1: artifact.sha1.clone(),
                    size: artifact.size,
                });
            }
        }
    }

    items
}

/// Download a single item atomically via `.part` and verify SHA-1.
/// Skips the download if the existing file already matches.
pub fn download_verified(item: &DownloadItem) -> Result<bool, String> {
    if verify_file(&item.path, &item.sha1) {
        return Ok(false);
    }
    if let Some(parent) = item.path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }
    let part_path = item.path.with_extension("part");
    let response = ureq::get(&item.url)
        .call()
        .map_err(|e| format!("download {}: {e}", item.label))?;
    let mut reader = response.into_reader();
    let mut file = std::fs::File::create(&part_path)
        .map_err(|e| format!("create {}: {e}", part_path.display()))?;
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("read {}: {e}", item.label))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n])
            .map_err(|e| format!("write {}: {e}", part_path.display()))?;
    }
    file.flush()
        .map_err(|e| format!("flush {}: {e}", part_path.display()))?;
    drop(file);

    let actual = to_hex(&hasher.finalize());
    if !actual.eq_ignore_ascii_case(&item.sha1) {
        let _ = std::fs::remove_file(&part_path);
        return Err(format!(
            "SHA-1 mismatch for {}: expected {}, got {}",
            item.label, item.sha1, actual
        ));
    }
    std::fs::rename(&part_path, &item.path)
        .map_err(|e| format!("rename {}: {e}", item.path.display()))?;
    Ok(true)
}

/// Download and SHA-1 verify a version's JSON, client jar, libraries,
/// asset index, and asset objects into `layout`.
pub fn install_version(
    entry: &VersionEntry,
    layout: &InstanceLayout,
    os_name: &str,
    os_arch: &str,
    cancel: &AtomicBool,
    progress: ProgressFn,
) -> Result<VersionDetails, String> {
    layout.ensure_dirs()?;
    progress(0, 1, format!("Fetching metadata for {}...", entry.id));

    let details = fetch_version_details(&entry.url)?;
    let details_json =
        serde_json::to_string_pretty(&details).map_err(|e| format!("encode version json: {e}"))?;
    std::fs::write(layout.version_json_path(), details_json)
        .map_err(|e| format!("write version json: {e}"))?;

    if cancel.load(Ordering::Relaxed) {
        return Err("Download cancelled.".to_string());
    }

    let core_items = build_download_plan(&details, layout, os_name, os_arch);
    let core_total: u64 = core_items.iter().map(|i| i.size).sum();
    let mut completed: u64 = 0;

    for (idx, item) in core_items.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled.".to_string());
        }
        progress(
            completed,
            core_total.max(1),
            format!(
                "Core [{}/{}]: {}",
                idx + 1,
                core_items.len(),
                item.label
            ),
        );
        download_verified(item)?;
        completed = completed.saturating_add(item.size);
    }

    let index_path = layout.asset_index_path(&details.asset_index.id);
    let index_text = std::fs::read_to_string(&index_path)
        .map_err(|e| format!("read {}: {e}", index_path.display()))?;
    let asset_index = AssetIndex::from_json(&index_text)?;
    let asset_total = asset_index.total_bytes();
    let grand_total = core_total.saturating_add(asset_total).max(1);
    let total_assets = asset_index.objects.len();

    for (idx, (name, obj)) in asset_index.objects.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled.".to_string());
        }
        if idx % 10 == 0 || idx + 1 == total_assets {
            progress(
                completed,
                grand_total,
                format!("Assets [{}/{}]: {name}", idx + 1, total_assets),
            );
        }
        let item = DownloadItem {
            label: format!("asset {name}"),
            url: asset_object_url(&obj.hash),
            path: layout.asset_object_path(&obj.hash),
            sha1: obj.hash.clone(),
            size: obj.size,
        };
        download_verified(&item)?;
        completed = completed.saturating_add(obj.size);
    }

    progress(
        grand_total,
        grand_total,
        format!("Installed {} ({total_assets} assets).", details.id),
    );
    Ok(details)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_matches_known_vector() {
        assert_eq!(
            sha1_hex_bytes(b"hello"),
            "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"
        );
    }
}
