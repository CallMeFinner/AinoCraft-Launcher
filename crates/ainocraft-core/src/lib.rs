//! Core Minecraft launcher logic for AinoCraft (pure Rust).
//!
//! Covers Mojang manifest parsing, version metadata & OS rule
//! evaluation, asset index URLs, instance folder layout, SHA-1
//! verified downloads, and JVM launch argument construction.

pub mod assets;
pub mod download;
pub mod instance;
pub mod launch;
pub mod manifest;
pub mod native_pack;
pub mod version;

pub use assets::{asset_object_url, AssetIndex, AssetObject};
pub use download::{
    build_download_plan, download_verified, install_version, sha1_hex_bytes, sha1_hex_file,
    verify_file, DownloadItem, ProgressFn,
};
pub use instance::InstanceLayout;
pub use launch::{
    build_launch_command, is_version_installed, LaunchCommand, LaunchConfig, LaunchMode,
    LaunchRequest, RendererBackend,
};
pub use manifest::{
    fetch_manifest, java_major_for_version, support_wave, LatestVersions, SupportWave,
    VersionEntry, VersionManifest, VersionType, VERSION_MANIFEST_URL,
};
pub use native_pack::{
    missing_required_libs, NativePackDownload, NativePackError, NativePackFile, NativePackManifest,
    NATIVE_PACK_DOWNLOAD, REQUIRED_NATIVE_LIBS,
};
pub use version::{
    fetch_version_details, rules_allow, ArgumentEntry, Arguments, Artifact, AssetIndexRef,
    Downloads, JavaVersionInfo, Library, LibraryDownloads, OsRule, Rule, VersionDetails,
};
