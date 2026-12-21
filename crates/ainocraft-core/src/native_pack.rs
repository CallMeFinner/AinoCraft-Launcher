//! Downloadable native pack manifest and verification.
//!
//! The pack carries the Android native libraries Minecraft needs
//! (LWJGL, OpenAL, FreeType, GL4ES) as a versioned download, the
//! same pattern as the Java runtime, so the APK stays small. Every
//! file is SHA-256 pinned in the manifest and verified before the
//! game is allowed to load it. GLFW has no native library here:
//! the window/input side is our own stub jar plus bridge callbacks.

use std::fs::File;
use std::io::{self, Read};
use std::path::{Component, Path};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Native libraries the GL4ES pack must provide on every device,
/// before the renderer library itself is considered.
pub const REQUIRED_NATIVE_LIBS: [&str; 5] = [
    "liblwjgl.so",
    "liblwjgl_opengl.so",
    "liblwjgl_stb.so",
    "libopenal.so",
    "libfreetype.so",
];

/// Where the native pack archive is downloaded from, pinned by
/// checksum. The checksum/size stay empty until the first pack
/// release is published; the app must say so instead of guessing.
pub struct NativePackDownload {
    pub url: &'static str,
    pub file_name: &'static str,
    pub sha256_hex: &'static str,
    pub size_bytes: u64,
}

impl NativePackDownload {
    pub fn is_published(&self) -> bool {
        self.sha256_hex.len() == 64 && self.size_bytes > 0
    }
}

/// Native pack v1 (GL4ES renderer), arm64. Publish the archive
/// from scripts/assemble-native-pack.sh as this release asset,
/// then pin its SHA-256 + size here in the same commit.
pub const NATIVE_PACK_DOWNLOAD: NativePackDownload = NativePackDownload {
    url: "https://github.com/CallMeFinner/AinoCraft-Launcher/releases/download/native-pack-v1/ainocraft-native-pack-arm64-v8a.tar.xz",
    file_name: "ainocraft-native-pack-arm64-v8a.tar.xz",
    sha256_hex: "",
    size_bytes: 0,
};

/// One file inside the native pack, pinned by SHA-256.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativePackFile {
    pub name: String,
    pub sha256: String,
    pub size: u64,
}

/// Manifest shipped with a native pack download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativePackManifest {
    pub pack_version: String,
    pub abi: String,
    pub files: Vec<NativePackFile>,
    /// License/credit lines for the bundled upstream components.
    pub notices: Vec<String>,
}

/// Why a native pack failed verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativePackError {
    /// Manifest JSON did not parse.
    Parse(String),
    /// Manifest targets a different ABI than this device.
    WrongAbi { expected: String, found: String },
    /// A file name would escape the natives directory.
    UnsafeName(String),
    /// A required library is not listed in the manifest.
    NotListed(String),
    /// A listed file is missing on disk.
    Missing(String),
    /// A file's size or SHA-256 does not match the manifest.
    Mismatch(String),
    /// Reading a file failed.
    Io(String),
}

impl std::fmt::Display for NativePackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NativePackError::Parse(e) => write!(f, "native pack manifest parse failed: {e}"),
            NativePackError::WrongAbi { expected, found } => {
                write!(
                    f,
                    "native pack ABI {found} does not match device {expected}"
                )
            }
            NativePackError::UnsafeName(n) => write!(f, "unsafe native pack file name: {n}"),
            NativePackError::NotListed(n) => write!(f, "required library not in pack: {n}"),
            NativePackError::Missing(n) => write!(f, "native pack file missing: {n}"),
            NativePackError::Mismatch(n) => write!(f, "native pack checksum mismatch: {n}"),
            NativePackError::Io(e) => write!(f, "native pack read failed: {e}"),
        }
    }
}

impl std::error::Error for NativePackError {}

/// SHA-256 of a file as lowercase hex.
pub fn sha256_hex_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn is_safe_name(name: &str) -> bool {
    let path = Path::new(name);
    !name.is_empty()
        && path.components().count() == 1
        && matches!(path.components().next(), Some(Component::Normal(_)))
}

impl NativePackManifest {
    /// Parse a manifest from JSON text.
    pub fn parse(json: &str) -> Result<Self, NativePackError> {
        serde_json::from_str(json).map_err(|e| NativePackError::Parse(e.to_string()))
    }

    /// Verify the extracted pack in `natives_dir` for `device_abi`:
    /// ABI matches, every required library is listed, and every
    /// listed file exists with matching size and SHA-256.
    pub fn verify(&self, natives_dir: &Path, device_abi: &str) -> Result<(), NativePackError> {
        if self.abi != device_abi {
            return Err(NativePackError::WrongAbi {
                expected: device_abi.to_string(),
                found: self.abi.clone(),
            });
        }
        for required in REQUIRED_NATIVE_LIBS {
            if !self.files.iter().any(|f| f.name == required) {
                return Err(NativePackError::NotListed(required.to_string()));
            }
        }
        for file in &self.files {
            if !is_safe_name(&file.name) {
                return Err(NativePackError::UnsafeName(file.name.clone()));
            }
            let path = natives_dir.join(&file.name);
            let metadata = std::fs::metadata(&path)
                .map_err(|_| NativePackError::Missing(file.name.clone()))?;
            if metadata.len() != file.size {
                return Err(NativePackError::Mismatch(file.name.clone()));
            }
            let digest = sha256_hex_file(&path)
                .map_err(|e| NativePackError::Io(format!("{}: {e}", file.name)))?;
            if !digest.eq_ignore_ascii_case(&file.sha256) {
                return Err(NativePackError::Mismatch(file.name.clone()));
            }
        }
        Ok(())
    }
}

/// Required libraries missing from `natives_dir`, in pack order.
pub fn missing_required_libs(natives_dir: &Path) -> Vec<&'static str> {
    REQUIRED_NATIVE_LIBS
        .into_iter()
        .filter(|name| !natives_dir.join(name).is_file())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ainocraft-native-pack-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_pack(dir: &Path) -> NativePackManifest {
        let mut files = Vec::new();
        for name in REQUIRED_NATIVE_LIBS {
            let bytes = format!("fake-{name}").into_bytes();
            std::fs::write(dir.join(name), &bytes).unwrap();
            files.push(NativePackFile {
                name: name.to_string(),
                sha256: sha256_hex_file(&dir.join(name)).unwrap(),
                size: bytes.len() as u64,
            });
        }
        NativePackManifest {
            pack_version: "1".to_string(),
            abi: "arm64-v8a".to_string(),
            files,
            notices: vec!["GL4ES (MIT)".to_string()],
        }
    }

    #[test]
    fn valid_pack_verifies() {
        let dir = temp_dir("valid");
        let manifest = write_pack(&dir);
        assert_eq!(manifest.verify(&dir, "arm64-v8a"), Ok(()));
        assert!(missing_required_libs(&dir).is_empty());
    }

    #[test]
    fn tampered_file_is_rejected() {
        let dir = temp_dir("tampered");
        let manifest = write_pack(&dir);
        std::fs::write(dir.join("libopenal.so"), b"fake-libopenal.sX").unwrap();
        assert_eq!(
            manifest.verify(&dir, "arm64-v8a"),
            Err(NativePackError::Mismatch("libopenal.so".to_string()))
        );
    }

    #[test]
    fn wrong_abi_and_missing_are_reported() {
        let dir = temp_dir("abi");
        let manifest = write_pack(&dir);
        assert!(matches!(
            manifest.verify(&dir, "armeabi-v7a"),
            Err(NativePackError::WrongAbi { .. })
        ));
        std::fs::remove_file(dir.join("libfreetype.so")).unwrap();
        assert_eq!(missing_required_libs(&dir), vec!["libfreetype.so"]);
        assert_eq!(
            manifest.verify(&dir, "arm64-v8a"),
            Err(NativePackError::Missing("libfreetype.so".to_string()))
        );
    }

    #[test]
    fn manifest_roundtrips_and_unsafe_names_fail() {
        let dir = temp_dir("roundtrip");
        let mut manifest = write_pack(&dir);
        let json = serde_json::to_string(&manifest).unwrap();
        assert_eq!(NativePackManifest::parse(&json).unwrap(), manifest);
        manifest.files.push(NativePackFile {
            name: "../evil.so".to_string(),
            sha256: "00".to_string(),
            size: 0,
        });
        assert_eq!(
            manifest.verify(&dir, "arm64-v8a"),
            Err(NativePackError::UnsafeName("../evil.so".to_string()))
        );
    }
}
