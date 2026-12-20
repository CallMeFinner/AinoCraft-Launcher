//! JVM + Minecraft launch argument builder.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::instance::InstanceLayout;
use crate::version::{rules_allow, ArgumentEntry, VersionDetails};

/// Graphics translation backend selectable by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RendererBackend {
    /// Probe device and pick best tested backend.
    Auto,
    /// OpenGL -> OpenGL ES (safe fallback).
    Gl4es,
    /// OpenGL -> Vulkan (Mesa Zink).
    Zink,
}

impl RendererBackend {
    pub fn label(self) -> &'static str {
        match self {
            RendererBackend::Auto => "Auto",
            RendererBackend::Gl4es => "GL4ES (OpenGL ES)",
            RendererBackend::Zink => "Zink (Vulkan)",
        }
    }

    /// Library name hint passed to `-Dorg.lwjgl.opengl.libname`.
    pub fn opengl_libname(self) -> &'static str {
        match self {
            RendererBackend::Auto | RendererBackend::Gl4es => "libgl4es_114.so",
            RendererBackend::Zink => "libOSMesa.so",
        }
    }
}

/// Mode passed from the launcher process to the `:game` process via
/// `launch_request.json` in app-private storage.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum LaunchMode {
    Phase0a,
    Minecraft {
        version_id: String,
        max_memory_mb: u32,
        renderer: RendererBackend,
    },
}

/// Persisted handoff file read by `:game` on startup.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LaunchRequest {
    pub action: LaunchMode,
}

impl LaunchRequest {
    pub fn file_path(app_files_dir: &Path) -> PathBuf {
        app_files_dir.join("launch_request.json")
    }

    pub fn phase0a() -> Self {
        Self {
            action: LaunchMode::Phase0a,
        }
    }

    pub fn minecraft(version_id: String, max_memory_mb: u32, renderer: RendererBackend) -> Self {
        Self {
            action: LaunchMode::Minecraft {
                version_id,
                max_memory_mb,
                renderer,
            },
        }
    }

    pub fn save(&self, app_files_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(app_files_dir)
            .map_err(|e| format!("create {}: {e}", app_files_dir.display()))?;
        let path = Self::file_path(app_files_dir);
        let text =
            serde_json::to_string_pretty(self).map_err(|e| format!("encode request: {e}"))?;
        std::fs::write(&path, text).map_err(|e| format!("write {}: {e}", path.display()))
    }

    pub fn load(app_files_dir: &Path) -> Self {
        let path = Self::file_path(app_files_dir);
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_else(Self::phase0a)
    }
}

/// Return true if a version's JSON metadata and client jar are present.
pub fn is_version_installed(app_files_dir: &Path, version_id: &str) -> bool {
    let layout = InstanceLayout::new(app_files_dir, version_id);
    layout.version_json_path().is_file() && layout.client_jar_path().is_file()
}

/// Inputs needed to construct a Minecraft launch command.
#[derive(Debug, Clone)]
pub struct LaunchConfig {
    pub player_name: String,
    pub player_uuid: String,
    pub access_token: String,
    pub user_type: String,
    pub max_memory_mb: u32,
    pub renderer: RendererBackend,
    pub os_name: String,
    pub os_arch: String,
}

impl LaunchConfig {
    pub fn demo_placeholder() -> Self {
        Self {
            player_name: "Player".to_string(),
            player_uuid: "00000000-0000-0000-0000-000000000000".to_string(),
            access_token: "DEMO_NOT_SIGNED_IN".to_string(),
            user_type: "msa".to_string(),
            max_memory_mb: 1024,
            renderer: RendererBackend::Auto,
            os_name: "linux".to_string(),
            os_arch: "arm64".to_string(),
        }
    }
}

/// Resolved command ready for in-process `JLI_Launch`.
#[derive(Debug, Clone)]
pub struct LaunchCommand {
    pub jvm_args: Vec<String>,
    pub main_class: String,
    pub game_args: Vec<String>,
    pub classpath: Vec<PathBuf>,
}

impl LaunchCommand {
    /// Flatten into the argv vector passed to `JLI_Launch`.
    pub fn to_argv(&self) -> Vec<String> {
        let mut argv = Vec::with_capacity(self.jvm_args.len() + self.game_args.len() + 2);
        argv.push("java".to_string());
        argv.extend(self.jvm_args.iter().cloned());
        argv.push(self.main_class.clone());
        argv.extend(self.game_args.iter().cloned());
        argv
    }
}

fn substitute(template: &str, vars: &HashMap<&str, String>) -> String {
    let mut out = template.to_string();
    for (key, value) in vars {
        let token = format!("${{{key}}}");
        if out.contains(&token) {
            out = out.replace(&token, value);
        }
    }
    out
}

/// Build the full JVM + game argument list for a `VersionDetails`.
pub fn build_launch_command(
    details: &VersionDetails,
    layout: &InstanceLayout,
    config: &LaunchConfig,
) -> LaunchCommand {
    let mut classpath = Vec::new();
    for lib in details.active_libraries(&config.os_name, &config.os_arch) {
        if let Some(rel_path) = lib
            .downloads
            .as_ref()
            .and_then(|d| d.artifact.as_ref())
            .and_then(|a| a.path.as_ref())
        {
            classpath.push(layout.libraries_dir.join(rel_path));
        }
    }
    classpath.push(layout.client_jar_path());

    let cp_joined = classpath
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(":");

    let mut vars = HashMap::new();
    vars.insert("auth_player_name", config.player_name.clone());
    vars.insert("version_name", details.id.clone());
    vars.insert(
        "game_directory",
        layout.game_dir.to_string_lossy().into_owned(),
    );
    vars.insert(
        "assets_root",
        layout.assets_dir.to_string_lossy().into_owned(),
    );
    vars.insert("assets_index_name", details.asset_index.id.clone());
    vars.insert("auth_uuid", config.player_uuid.clone());
    vars.insert("auth_access_token", config.access_token.clone());
    vars.insert("user_type", config.user_type.clone());
    vars.insert(
        "version_type",
        details
            .kind
            .clone()
            .unwrap_or_else(|| "release".to_string()),
    );
    vars.insert(
        "natives_directory",
        layout.natives_dir.to_string_lossy().into_owned(),
    );
    vars.insert("launcher_name", "AinoCraft".to_string());
    vars.insert("launcher_version", env!("CARGO_PKG_VERSION").to_string());
    vars.insert("classpath", cp_joined.clone());

    let mut jvm_args = vec![
        format!("-Xmx{}M", config.max_memory_mb),
        "-Xms256M".to_string(),
        format!("-Djava.library.path={}", layout.natives_dir.display()),
        format!(
            "-Dorg.lwjgl.opengl.libname={}",
            config.renderer.opengl_libname()
        ),
        "-Dorg.lwjgl.freetype.libname=libfreetype.so".to_string(),
        "-Duser.home=".to_string() + &layout.game_dir.to_string_lossy(),
        "-Dfml.ignoreInvalidMinecraftCertificates=true".to_string(),
        "-cp".to_string(),
        cp_joined,
    ];

    if let Some(args) = &details.arguments {
        for entry in &args.jvm {
            match entry {
                ArgumentEntry::Simple(s) => {
                    let resolved = substitute(s, &vars);
                    if resolved != "-cp" && resolved != vars["classpath"] {
                        jvm_args.push(resolved);
                    }
                }
                ArgumentEntry::Conditional { rules, value } => {
                    if rules_allow(rules, &config.os_name, &config.os_arch) {
                        for s in value.as_slice_vec() {
                            jvm_args.push(substitute(s, &vars));
                        }
                    }
                }
            }
        }
    }

    let mut game_args = Vec::new();
    if let Some(args) = &details.arguments {
        for entry in &args.game {
            match entry {
                ArgumentEntry::Simple(s) => game_args.push(substitute(s, &vars)),
                ArgumentEntry::Conditional { rules, value } => {
                    if rules_allow(rules, &config.os_name, &config.os_arch) {
                        for s in value.as_slice_vec() {
                            game_args.push(substitute(s, &vars));
                        }
                    }
                }
            }
        }
    } else if let Some(legacy) = &details.minecraft_arguments {
        for token in legacy.split_whitespace() {
            game_args.push(substitute(token, &vars));
        }
    }

    LaunchCommand {
        jvm_args,
        main_class: details.main_class.clone(),
        game_args,
        classpath,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn builds_command_with_substitutions() {
        let json = r#"{
            "id": "1.16.5",
            "mainClass": "net.minecraft.client.main.Main",
            "assetIndex": { "id": "1.16", "sha1": "abc", "size": 10, "url": "https://example.com/1.16.json" },
            "assets": "1.16",
            "downloads": {
                "client": { "sha1": "def", "size": 20, "url": "https://example.com/client.jar" }
            },
            "libraries": [
                {
                    "name": "com.example:lib:1.0",
                    "downloads": {
                        "artifact": {
                            "path": "com/example/lib/1.0/lib-1.0.jar",
                            "sha1": "111",
                            "size": 5,
                            "url": "https://example.com/lib.jar"
                        }
                    }
                }
            ],
            "arguments": {
                "game": ["--username", "${auth_player_name}", "--version", "${version_name}"],
                "jvm": []
            }
        }"#;
        let details = VersionDetails::from_json(json).unwrap();
        let layout = InstanceLayout::new(Path::new("/app"), "1.16.5");
        let cfg = LaunchConfig::demo_placeholder();
        let cmd = build_launch_command(&details, &layout, &cfg);
        assert_eq!(cmd.main_class, "net.minecraft.client.main.Main");
        assert_eq!(cmd.classpath.len(), 2);
        assert_eq!(
            cmd.game_args,
            vec!["--username", "Player", "--version", "1.16.5"]
        );
    }

    #[test]
    fn launch_request_roundtrips() {
        let req = LaunchRequest::minecraft("1.16.5".to_string(), 1024, RendererBackend::Gl4es);
        let json = serde_json::to_string(&req).unwrap();
        let back: LaunchRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(back, req);
    }
}
