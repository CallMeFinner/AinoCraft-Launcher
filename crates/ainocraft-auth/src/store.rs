//! Local persistence for signed-in account tokens (no passwords).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountSession {
    pub player_name: String,
    pub player_uuid: String,
    pub mc_access_token: String,
    pub ms_refresh_token: Option<String>,
}

pub struct AccountStore {
    path: PathBuf,
}

impl AccountStore {
    pub fn new(app_files_dir: &Path) -> Self {
        Self {
            path: app_files_dir.join("account.json"),
        }
    }

    pub fn load(&self) -> Option<AccountSession> {
        let text = std::fs::read_to_string(&self.path).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn save(&self, session: &AccountSession) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let text =
            serde_json::to_string_pretty(session).map_err(|e| format!("encode session: {e}"))?;
        std::fs::write(&self.path, text)
            .map_err(|e| format!("write {}: {e}", self.path.display()))
    }

    pub fn clear(&self) -> Result<(), String> {
        if self.path.exists() {
            std::fs::remove_file(&self.path)
                .map_err(|e| format!("remove {}: {e}", self.path.display()))?;
        }
        Ok(())
    }
}
