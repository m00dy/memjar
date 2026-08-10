use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const CONFIG_FILE: &str = "workspace.json";

#[derive(Debug, Serialize, Deserialize)]
struct WorkspaceConfig {
    path: String,
}

fn config_dir(default_workspace: &Path) -> PathBuf {
    default_workspace.join(".memjar")
}

/// The active workspace is persisted in the default workspace's config dir so
/// it can be read before the database opens on the next launch.
pub fn load_workspace_path(default_workspace: &Path) -> PathBuf {
    let file = config_dir(default_workspace).join(CONFIG_FILE);
    std::fs::read_to_string(file)
        .ok()
        .and_then(|raw| serde_json::from_str::<WorkspaceConfig>(&raw).ok())
        .map(|cfg| PathBuf::from(cfg.path))
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| default_workspace.to_path_buf())
}

pub fn save_workspace_path(default_workspace: &Path, path: &str) -> Result<(), String> {
    let dir = config_dir(default_workspace);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Failed to create config directory: {}", e))?;
    let cfg = WorkspaceConfig {
        path: path.to_string(),
    };
    let raw = serde_json::to_string_pretty(&cfg)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;
    std::fs::write(dir.join(CONFIG_FILE), raw)
        .map_err(|e| format!("Failed to write config: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("memjar-ws-config-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        let target = dir.join("real-workspace");
        std::fs::create_dir_all(&target).unwrap();
        save_workspace_path(&dir, target.to_str().unwrap()).unwrap();

        assert_eq!(load_workspace_path(&dir), target);

        // Missing/invalid config falls back to the default workspace.
        let empty = std::env::temp_dir().join(format!("memjar-ws-empty-{}", uuid::Uuid::new_v4()));
        assert_eq!(load_workspace_path(&empty), empty);

        std::fs::remove_dir_all(&dir).ok();
        std::fs::remove_dir_all(&empty).ok();
    }
}
