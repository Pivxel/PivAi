#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gpu;
mod model;
mod projects;

use std::sync::Mutex;
use tauri::Manager;

/// The model in use and its name. Only one is kept, so it fits on small cards.
struct Loaded(Mutex<Option<(String, model::Model)>>);

#[tauri::command]
async fn generate(
    app: tauri::AppHandle,
    model: String,
    prompt: String,
    count: usize,
) -> Result<model::Drawing, String> {
    // off the main thread, so the window does not freeze
    tauri::async_runtime::spawn_blocking(move || -> Result<model::Drawing, String> {
        let loaded = app.state::<Loaded>();
        let mut slot = loaded.0.lock().map_err(|e| e.to_string())?;
        if slot.as_ref().map(|(name, _)| name) != Some(&model) {
            gpu::load(&app);
            // the project's own copy while developing, the installed one otherwise
            let mut folder = if cfg!(debug_assertions) {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../model")
            } else {
                app.path().resource_dir().map_err(|e| e.to_string())?.join("model")
            };
            match model.as_str() {
                "64" => {}
                "16" => folder.push("16"),
                "2" => folder.push("2"),
                other => return Err(format!("No model called {other}")),
            }
            *slot = None; // free the old one first
            *slot = Some((model.clone(), model::Model::load(&folder)?));
        }
        let drawing = slot.as_mut().unwrap().1.draw(&prompt, count.clamp(1, 8));
        drawing
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn save(rgba: Vec<u8>, size: u32, prompt: String) -> Result<String, String> {
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).map_err(|e| e.to_string())?;
    let folder = std::path::Path::new(&home).join("Pictures").join("PivAi");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let name: String = prompt
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(40)
        .collect();
    // never write over an earlier sprite
    let path = (1..)
        .map(|n| folder.join(format!("{name}_{n}.png")))
        .find(|p| !p.exists())
        .unwrap();
    image::save_buffer(&path, &rgba, size, size, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

fn main() {
    tauri::Builder::default()
        .manage(Loaded(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            generate,
            save,
            projects::projects,
            projects::open_project,
            projects::save_project,
            projects::delete_project,
            gpu::gpu_offer,
            gpu::gpu_skip,
            gpu::gpu_download
        ])
        .run(tauri::generate_context!())
        .expect("PivAi could not start");
}
