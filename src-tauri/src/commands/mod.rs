pub mod notes;
pub mod tasks;
pub mod search;
pub mod workspace;
pub mod chat;
pub mod web_search;
pub mod ai;

use std::path::{Path, PathBuf};

/// Resolve a workspace-relative path to an existing file, guarding against
/// `..` traversal. Lexical `starts_with` checks alone can be bypassed
/// (`/workspace/../secret`), so both sides are canonicalized.
pub fn resolve_workspace_path(
    workspace: &Path,
    file_path: &str,
) -> Result<PathBuf, String> {
    let ws_canon = workspace
        .canonicalize()
        .map_err(|e| format!("Cannot resolve workspace: {}", e))?;

    let candidate = PathBuf::from(file_path);
    if candidate.is_absolute() {
        return Err("Path traversal not allowed".to_string());
    }

    let full = ws_canon.join(&candidate);
    let canon = full
        .canonicalize()
        .map_err(|e| format!("Cannot resolve path: {}", e))?;
    if !canon.starts_with(&ws_canon) {
        return Err("Path traversal not allowed".to_string());
    }
    Ok(canon)
}

/// Resolve a workspace-relative path whose file may not exist yet (for
/// writes). The parent directory is canonicalized; create it first if needed.
pub fn resolve_workspace_parent(
    workspace: &Path,
    file_path: &str,
) -> Result<PathBuf, String> {
    let ws_canon = workspace
        .canonicalize()
        .map_err(|e| format!("Cannot resolve workspace: {}", e))?;

    let candidate = PathBuf::from(file_path);
    if candidate.is_absolute() {
        return Err("Path traversal not allowed".to_string());
    }

    let parent = candidate.parent().unwrap_or_else(|| Path::new(""));
    let parent_canon = if parent.as_os_str().is_empty() {
        ws_canon.clone()
    } else {
        let full_parent = ws_canon.join(parent);
        std::fs::create_dir_all(&full_parent)
            .map_err(|e| format!("Failed to create directory: {}", e))?;
        full_parent
            .canonicalize()
            .map_err(|e| format!("Cannot resolve directory: {}", e))?
    };

    if !parent_canon.starts_with(&ws_canon) {
        return Err("Path traversal not allowed".to_string());
    }

    let file_name = candidate
        .file_name()
        .ok_or_else(|| "Invalid file path".to_string())?;
    Ok(parent_canon.join(file_name))
}
