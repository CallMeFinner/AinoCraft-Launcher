//! Standard directory layout for a Minecraft installation/instance.

use std::path::{Path, PathBuf};

/// Paths inside app-private storage for one launcher root + version.
#[derive(Debug, Clone)]
pub struct InstanceLayout {
    pub root: PathBuf,
    pub game_dir: PathBuf,
    pub versions_dir: PathBuf,
    pub libraries_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub assets_indexes_dir: PathBuf,
    pub assets_objects_dir: PathBuf,
    pub natives_dir: PathBuf,
    pub version_id: String,
}

impl InstanceLayout {
    pub fn new(root: &Path, version_id: &str) -> Self {
        let game_dir = root.join("minecraft");
        let assets_dir = game_dir.join("assets");
        Self {
            root: root.to_path_buf(),
            versions_dir: game_dir.join("versions"),
            libraries_dir: game_dir.join("libraries"),
            assets_indexes_dir: assets_dir.join("indexes"),
            assets_objects_dir: assets_dir.join("objects"),
            natives_dir: game_dir.join("natives").join(version_id),
            assets_dir,
            game_dir,
            version_id: version_id.to_string(),
        }
    }

    pub fn version_dir(&self) -> PathBuf {
        self.versions_dir.join(&self.version_id)
    }

    pub fn version_json_path(&self) -> PathBuf {
        self.version_dir().join(format!("{}.json", self.version_id))
    }

    pub fn client_jar_path(&self) -> PathBuf {
        self.version_dir().join(format!("{}.jar", self.version_id))
    }

    pub fn asset_index_path(&self, index_id: &str) -> PathBuf {
        self.assets_indexes_dir.join(format!("{index_id}.json"))
    }

    pub fn asset_object_path(&self, hash: &str) -> PathBuf {
        let prefix = if hash.len() >= 2 { &hash[..2] } else { hash };
        self.assets_objects_dir.join(prefix).join(hash)
    }

    /// Create all required instance directories.
    pub fn ensure_dirs(&self) -> Result<(), String> {
        let dirs = [
            &self.game_dir,
            &self.versions_dir,
            &self.libraries_dir,
            &self.assets_dir,
            &self.assets_indexes_dir,
            &self.assets_objects_dir,
            &self.natives_dir,
        ];
        for dir in dirs {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("create dir {}: {e}", dir.display()))?;
        }
        std::fs::create_dir_all(self.version_dir())
            .map_err(|e| format!("create version dir: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_paths_are_consistent() {
        let layout = InstanceLayout::new(Path::new("/data/ainocraft"), "1.16.5");
        assert!(layout
            .client_jar_path()
            .ends_with("versions/1.16.5/1.16.5.jar"));
        assert!(layout
            .asset_index_path("1.16")
            .ends_with("assets/indexes/1.16.json"));
        assert!(layout
            .asset_object_path("abcd1234")
            .ends_with("assets/objects/ab/abcd1234"));
    }
}
