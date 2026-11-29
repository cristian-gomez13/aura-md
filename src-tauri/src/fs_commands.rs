use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub extension: Option<String>,
    pub modified: Option<u64>,
}

#[tauri::command]
pub fn read_file(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| format!("Failed to read file '{}': {}", path, e))
}

#[tauri::command]
pub fn write_file_atomic(path: String, content: String) -> Result<(), String> {
    let target = Path::new(&path);
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create parent directory for '{}': {}", path, e))?;
        }
    }

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let tmp_path = format!("{}.tmp.{}", path, timestamp);
    let tmp = Path::new(&tmp_path);

    {
        let mut file = fs::File::create(tmp)
            .map_err(|e| format!("Failed to create temporary file '{}': {}", tmp_path, e))?;
        file.write_all(content.as_bytes())
            .map_err(|e| format!("Failed to write content to temporary file: {}", e))?;
        file.sync_all()
            .map_err(|e| format!("Failed to flush temporary file: {}", e))?;
    }

    if target.exists() {
        let backup_path = format!("{}.bak.{}", path, timestamp);
        let backup = Path::new(&backup_path);
        let _ = fs::rename(target, backup);
        if let Err(e) = fs::rename(tmp, target) {
            let _ = fs::rename(backup, target);
            let _ = fs::remove_file(tmp);
            return Err(format!("Atomic file replace failed: {}", e));
        }
        let _ = fs::remove_file(backup);
    } else {
        fs::rename(tmp, target)
            .map_err(|e| format!("Failed to move temporary file to '{}': {}", path, e))?;
    }

    Ok(())
}

#[tauri::command]
pub fn list_directory(path: String) -> Result<Vec<FileEntry>, String> {
    let dir = Path::new(&path);
    if !dir.exists() {
        return Err(format!("Directory does not exist: {}", path));
    }
    if !dir.is_dir() {
        return Err(format!("Path is not a directory: {}", path));
    }

    let entries =
        fs::read_dir(dir).map_err(|e| format!("Failed to read directory '{}': {}", path, e))?;

    let mut result = Vec::new();
    for entry in entries {
        if let Ok(entry) = entry {
            let entry_path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            // Ignore hidden files and system directories
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }

            let is_dir = entry_path.is_dir();
            let metadata = entry.metadata().ok();
            let size = metadata.as_ref().map(|m| m.len());
            let extension = if is_dir {
                None
            } else {
                entry_path
                    .extension()
                    .map(|s| s.to_string_lossy().to_string())
            };
            let modified = metadata.and_then(|m| m.modified().ok()).and_then(|t| {
                t.duration_since(std::time::UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_millis() as u64)
            });

            result.push(FileEntry {
                name,
                path: entry_path.to_string_lossy().to_string(),
                is_dir,
                size,
                extension,
                modified,
            });
        }
    }

    result.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });

    Ok(result)
}

#[tauri::command]
pub async fn browse_dialog(kind: String) -> Result<Option<String>, String> {
    let res = tokio::task::spawn_blocking(move || {
        let dialog = rfd::FileDialog::new();
        match kind.to_lowercase().as_str() {
            "directory" | "dir" | "folder" => dialog
                .pick_folder()
                .map(|p| p.to_string_lossy().to_string()),
            "save" | "save_file" => dialog
                .add_filter("Markdown Document (*.md)", &["md", "markdown"])
                .add_filter("Text File (*.txt)", &["txt"])
                .add_filter("All Files (*.*)", &["*"])
                .save_file()
                .map(|p| p.to_string_lossy().to_string()),
            _ => dialog
                .add_filter(
                    "Markdown Document (*.md, *.markdown)",
                    &["md", "markdown", "txt"],
                )
                .add_filter("All Files (*.*)", &["*"])
                .pick_file()
                .map(|p| p.to_string_lossy().to_string()),
        }
    })
    .await
    .map_err(|e| format!("Browse dialog error: {}", e))?;

    Ok(res)
}
