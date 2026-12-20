//! Per-version Mojang JSON metadata and OS/arch rule evaluation.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Detailed version metadata fetched from a `VersionEntry::url`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDetails {
    pub id: String,
    #[serde(rename = "mainClass")]
    pub main_class: String,
    #[serde(rename = "assetIndex")]
    pub asset_index: AssetIndexRef,
    pub assets: String,
    pub downloads: Downloads,
    #[serde(default)]
    pub libraries: Vec<Library>,
    #[serde(rename = "minecraftArguments")]
    pub minecraft_arguments: Option<String>,
    pub arguments: Option<Arguments>,
    #[serde(rename = "javaVersion")]
    pub java_version: Option<JavaVersionInfo>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaVersionInfo {
    pub component: String,
    #[serde(rename = "majorVersion")]
    pub major_version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    #[serde(rename = "totalSize")]
    pub total_size: Option<u64>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Downloads {
    pub client: Artifact,
    pub server: Option<Artifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub path: Option<String>,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    pub name: String,
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub rules: Vec<Rule>,
    pub natives: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryDownloads {
    pub artifact: Option<Artifact>,
    pub classifiers: Option<HashMap<String, Artifact>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub action: String,
    pub os: Option<OsRule>,
    pub features: Option<HashMap<String, bool>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsRule {
    pub name: Option<String>,
    pub arch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Arguments {
    #[serde(default)]
    pub game: Vec<ArgumentEntry>,
    #[serde(default)]
    pub jvm: Vec<ArgumentEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgumentEntry {
    Simple(String),
    Conditional {
        #[serde(default)]
        rules: Vec<Rule>,
        value: StringOrList,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StringOrList {
    One(String),
    Many(Vec<String>),
}

impl StringOrList {
    pub fn as_slice_vec(&self) -> Vec<&str> {
        match self {
            StringOrList::One(s) => vec![s.as_str()],
            StringOrList::Many(v) => v.iter().map(String::as_str).collect(),
        }
    }
}

/// Evaluate Mojang's `rules` list for a target `(os_name, os_arch)`.
///
/// Android uses Linux libraries where Java-only jars are selected, so
/// callers pass `"linux"` and `"arm64"` (or `"x86_64"` in desktop tests).
/// Rules with `features` (demo mode, custom resolution, etc.) are
/// skipped unless the feature flag is explicitly enabled.
pub fn rules_allow(rules: &[Rule], os_name: &str, os_arch: &str) -> bool {
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for rule in rules {
        if rule.features.is_some() {
            continue;
        }
        let os_matches = match &rule.os {
            None => true,
            Some(os) => {
                let name_ok = os
                    .name
                    .as_deref()
                    .map(|n| n == os_name)
                    .unwrap_or(true);
                let arch_ok = os
                    .arch
                    .as_deref()
                    .map(|a| a == os_arch)
                    .unwrap_or(true);
                name_ok && arch_ok
            }
        };
        if os_matches {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

impl VersionDetails {
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("parse version details: {e}"))
    }

    /// Libraries whose rules allow them on `(os_name, os_arch)`.
    pub fn active_libraries<'a>(&'a self, os_name: &str, os_arch: &str) -> Vec<&'a Library> {
        self.libraries
            .iter()
            .filter(|lib| rules_allow(&lib.rules, os_name, os_arch))
            .collect()
    }
}

/// Fetch and parse a version's detailed JSON from Mojang.
pub fn fetch_version_details(url: &str) -> Result<VersionDetails, String> {
    let body = ureq::get(url)
        .call()
        .map_err(|e| format!("fetch version details: {e}"))?
        .into_string()
        .map_err(|e| format!("read version details: {e}"))?;
    VersionDetails::from_json(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluate_os_rules() {
        let rules = vec![
            Rule {
                action: "allow".to_string(),
                os: None,
                features: None,
            },
            Rule {
                action: "disallow".to_string(),
                os: Some(OsRule {
                    name: Some("osx".to_string()),
                    arch: None,
                }),
                features: None,
            },
        ];
        assert!(rules_allow(&rules, "linux", "arm64"));
        assert!(!rules_allow(&rules, "osx", "arm64"));

        let linux_only = vec![Rule {
            action: "allow".to_string(),
            os: Some(OsRule {
                name: Some("linux".to_string()),
                arch: None,
            }),
            features: None,
        }];
        assert!(rules_allow(&linux_only, "linux", "arm64"));
        assert!(!rules_allow(&linux_only, "windows", "x86_64"));
    }
}
