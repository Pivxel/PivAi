//! Projects are `.pvai` files (JSON) in Documents/PivAi.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::Manager;

#[derive(Serialize, Deserialize)]
pub struct Draw {
    /// "64" or "16"; projects from before there was a choice have none
    #[serde(default)]
    model: String,
    prompt: String,
    size: usize,
    sprites: Vec<Vec<u8>>,
}

#[derive(Serialize, Deserialize)]
pub struct Project {
    version: u32,
    draws: Vec<Draw>,
}

fn folder(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let folder = app.path().document_dir().map_err(|e| e.to_string())?.join("PivAi");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    Ok(folder)
}

/// The file of a project. A name can never point outside the folder.
fn file(folder: &Path, name: &str) -> Result<PathBuf, String> {
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return Err(format!("Not a project name: {name}"));
    }
    Ok(folder.join(format!("{name}.pvai")))
}

/// Names of the saved projects, last changed first.
#[tauri::command]
pub fn projects(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let mut found: Vec<_> = std::fs::read_dir(folder(&app)?)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "pvai"))
        .filter_map(|path| {
            let changed = path.metadata().and_then(|m| m.modified()).ok();
            Some((changed, path.file_stem()?.to_str()?.to_string()))
        })
        .collect();
    found.sort_by(|a, b| b.cmp(a));
    Ok(found.into_iter().map(|(_, name)| name).collect())
}

#[tauri::command]
pub fn open_project(app: tauri::AppHandle, name: String) -> Result<Project, String> {
    let text = std::fs::read_to_string(file(&folder(&app)?, &name)?).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| format!("{name}.pvai is broken: {e}"))
}

/// Saves and returns the name. A project without one is named after its first prompt.
#[tauri::command]
pub fn save_project(app: tauri::AppHandle, name: Option<String>, project: Project) -> Result<String, String> {
    let folder = folder(&app)?;
    let name = match name {
        Some(name) => name,
        None => {
            let first = project.draws.first().map_or("project", |d| d.prompt.as_str());
            let base: String = first
                .chars()
                .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '_' })
                .take(40)
                .collect();
            // never write over another project
            (1..)
                .map(|n| if n == 1 { base.clone() } else { format!("{base} {n}") })
                .find(|n| !folder.join(format!("{n}.pvai")).exists())
                .unwrap()
        }
    };
    let path = file(&folder, &name)?;
    // written beside it first, so a crash cannot leave half a project
    let part = path.with_extension("part");
    let text = serde_json::to_string(&project).map_err(|e| e.to_string())?;
    std::fs::write(&part, text).map_err(|e| e.to_string())?;
    std::fs::rename(&part, &path).map_err(|e| e.to_string())?;
    Ok(name)
}

#[tauri::command]
pub fn delete_project(app: tauri::AppHandle, name: String) -> Result<(), String> {
    std::fs::remove_file(file(&folder(&app)?, &name)?).map_err(|e| e.to_string())
}
