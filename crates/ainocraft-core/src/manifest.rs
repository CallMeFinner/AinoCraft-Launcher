//! Mojang `version_manifest_v2.json` parsing and version era helpers.

use serde::{Deserialize, Serialize};

/// Official Mojang v2 version manifest endpoint.
pub const VERSION_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

/// Release channel for a Minecraft version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionType {
    Release,
    Snapshot,
    OldBeta,
    OldAlpha,
}

/// Top-level `version_manifest_v2.json` payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

/// Single version entry in the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: VersionType,
    pub url: String,
    pub sha1: String,
    #[serde(rename = "releaseTime")]
    pub release_time: String,
}

/// Rollout wave matching `PLAN.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportWave {
    /// Wave 1: 1.16.5 (first target, Java 8).
    Wave1Target,
    /// Wave 2: 1.13–1.16.4 and 1.17–1.20.4 (LWJGL 3 era).
    Wave2Lwjgl3,
    /// Wave 3: 1.20.5+ (Java 21+).
    Wave3Modern,
    /// Wave 4: 1.12.2 and older, Alpha/Beta (LWJGL 2 era).
    Wave4Legacy,
    /// Wave 5: Snapshots (opt-in).
    Wave5Snapshot,
}

impl SupportWave {
    pub fn label(self) -> &'static str {
        match self {
            SupportWave::Wave1Target => "Wave 1 (Target)",
            SupportWave::Wave2Lwjgl3 => "Wave 2 (LWJGL 3)",
            SupportWave::Wave3Modern => "Wave 3 (Java 21+)",
            SupportWave::Wave4Legacy => "Wave 4 (LWJGL 2)",
            SupportWave::Wave5Snapshot => "Wave 5 (Snapshot)",
        }
    }
}

/// Parse a `major.minor[.patch]` release id into `(major, minor, patch)`.
pub fn parse_release_tuple(id: &str) -> Option<(u32, u32, u32)> {
    let mut parts = id.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = match parts.next() {
        Some(p) => p.parse().ok()?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Map a manifest entry to its rollout wave from `PLAN.md`.
pub fn support_wave(entry: &VersionEntry) -> SupportWave {
    match entry.kind {
        VersionType::Snapshot => SupportWave::Wave5Snapshot,
        VersionType::OldBeta | VersionType::OldAlpha => SupportWave::Wave4Legacy,
        VersionType::Release => {
            let Some((major, minor, patch)) = parse_release_tuple(&entry.id) else {
                return SupportWave::Wave5Snapshot;
            };
            if (major, minor, patch) == (1, 16, 5) {
                SupportWave::Wave1Target
            } else if major == 1 && minor <= 12 {
                SupportWave::Wave4Legacy
            } else if (major, minor, patch) >= (1, 20, 5) || major > 1 {
                SupportWave::Wave3Modern
            } else {
                SupportWave::Wave2Lwjgl3
            }
        }
    }
}

/// Default OpenJDK major version required for a release id.
pub fn java_major_for_version(id: &str) -> u32 {
    let Some((major, minor, patch)) = parse_release_tuple(id) else {
        return 17;
    };
    if major > 1 || (major, minor, patch) >= (1, 20, 5) {
        21
    } else if (major, minor, patch) >= (1, 18, 0) {
        17
    } else if (major, minor, patch) >= (1, 17, 0) {
        16
    } else {
        8
    }
}

impl VersionManifest {
    /// Parse raw JSON text into a `VersionManifest`.
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("parse version manifest: {e}"))
    }

    /// Find an entry by exact version id (e.g. `"1.16.5"`).
    pub fn find(&self, id: &str) -> Option<&VersionEntry> {
        self.versions.iter().find(|v| v.id == id)
    }

    /// Return entries filtered by whether snapshots should be shown.
    pub fn filtered(&self, include_snapshots: bool) -> Vec<&VersionEntry> {
        self.versions
            .iter()
            .filter(|v| include_snapshots || v.kind == VersionType::Release)
            .collect()
    }
}

/// Fetch and parse Mojang's `version_manifest_v2.json`.
pub fn fetch_manifest() -> Result<VersionManifest, String> {
    let body = ureq::get(VERSION_MANIFEST_URL)
        .call()
        .map_err(|e| format!("fetch version manifest: {e}"))?
        .into_string()
        .map_err(|e| format!("read version manifest: {e}"))?;
    VersionManifest::from_json(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "latest": { "release": "1.21.4", "snapshot": "25w02a" },
        "versions": [
            {
                "id": "1.21.4",
                "type": "release",
                "url": "https://piston-meta.mojang.com/1.21.4.json",
                "sha1": "aaa",
                "releaseTime": "2024-12-03T10:12:57+00:00"
            },
            {
                "id": "1.16.5",
                "type": "release",
                "url": "https://piston-meta.mojang.com/1.16.5.json",
                "sha1": "bbb",
                "releaseTime": "2021-01-14T16:05:32+00:00"
            },
            {
                "id": "1.12.2",
                "type": "release",
                "url": "https://piston-meta.mojang.com/1.12.2.json",
                "sha1": "ccc",
                "releaseTime": "2017-09-18T08:39:46+00:00"
            },
            {
                "id": "25w02a",
                "type": "snapshot",
                "url": "https://piston-meta.mojang.com/25w02a.json",
                "sha1": "ddd",
                "releaseTime": "2025-01-08T13:00:00+00:00"
            }
        ]
    }"#;

    #[test]
    fn parse_and_classify_waves() {
        let manifest = VersionManifest::from_json(SAMPLE).unwrap();
        assert_eq!(manifest.filtered(false).len(), 3);
        assert_eq!(manifest.filtered(true).len(), 4);

        let v1165 = manifest.find("1.16.5").unwrap();
        assert_eq!(support_wave(v1165), SupportWave::Wave1Target);
        assert_eq!(java_major_for_version("1.16.5"), 8);

        let v1214 = manifest.find("1.21.4").unwrap();
        assert_eq!(support_wave(v1214), SupportWave::Wave3Modern);
        assert_eq!(java_major_for_version("1.21.4"), 21);

        let v1122 = manifest.find("1.12.2").unwrap();
        assert_eq!(support_wave(v1122), SupportWave::Wave4Legacy);
        assert_eq!(java_major_for_version("1.12.2"), 8);

        assert_eq!(java_major_for_version("1.20.4"), 17);
        assert_eq!(java_major_for_version("1.20.5"), 21);
        assert_eq!(java_major_for_version("1.17.1"), 16);
    }
}
