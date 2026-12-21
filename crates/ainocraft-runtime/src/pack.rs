//! The pinned Java runtime download.
//!
//! Source choice (verified 2026-12-20): the Amethyst project's
//! OpenJDK build repository publishes a stable GitHub release used
//! as a download center for its JREs. The ARM64 pack is a complete
//! OpenJDK 8 runtime (1.8.0_482, `rt.jar` present, no `.pack`
//! files, so no unpack200 step is needed). OpenJDK is GPLv2 with
//! the Classpath Exception; see NOTICE.md for credits.
//!
//! The checksum below is the SHA-256 published by GitHub for the
//! release asset, re-verified locally by downloading the file.
//! Bump URL + checksum + size together, in their own commit.

/// One downloadable runtime archive, pinned by checksum.
pub struct RuntimePack {
    pub label: &'static str,
    pub url: &'static str,
    pub file_name: &'static str,
    pub sha256_hex: &'static str,
    pub size_bytes: u64,
}

/// OpenJDK 8, Android ARM64 — the runtime Minecraft 1.16.5 needs.
pub const RUNTIME_PACK: RuntimePack = RuntimePack {
    label: "Java runtime",
    url: "https://github.com/AngelAuraMC/angelauramc-openjdk-build/releases/download/download_jre8/jre8-android-arm64.tar.xz",
    file_name: "jre8-android-arm64.tar.xz",
    sha256_hex: "9a59124d9791957d55c68be664ab76831f336cf2e1e1cd4414220c6fdbf0e06d",
    size_bytes: 28_026_736,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_pack_is_well_formed() {
        assert!(RUNTIME_PACK.url.starts_with("https://"));
        assert!(RUNTIME_PACK.url.ends_with(RUNTIME_PACK.file_name));
        assert_eq!(RUNTIME_PACK.sha256_hex.len(), 64);
        assert!(RUNTIME_PACK
            .sha256_hex
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        const { assert!(RUNTIME_PACK.size_bytes > 0) }
    }
}
