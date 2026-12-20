//! Mojang asset index JSON parsing and object URL helper.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const RESOURCES_BASE_URL: &str = "https://resources.download.minecraft.net";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetIndex {
    pub objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

impl AssetIndex {
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("parse asset index: {e}"))
    }

    pub fn total_bytes(&self) -> u64 {
        self.objects.values().map(|o| o.size).sum()
    }
}

/// Build the Mojang object download URL for an asset SHA-1 hash.
pub fn asset_object_url(hash: &str) -> String {
    let prefix = if hash.len() >= 2 { &hash[..2] } else { hash };
    format!("{RESOURCES_BASE_URL}/{prefix}/{hash}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_resource_url() {
        assert_eq!(
            asset_object_url("abcdef123456"),
            "https://resources.download.minecraft.net/ab/abcdef123456"
        );
    }

    #[test]
    fn parses_asset_index() {
        let json = r#"{"objects":{"icons/icon_16x16.png":{"hash":"1234abcd","size":42}}}"#;
        let idx = AssetIndex::from_json(json).unwrap();
        assert_eq!(idx.objects.len(), 1);
        assert_eq!(idx.total_bytes(), 42);
    }
}
