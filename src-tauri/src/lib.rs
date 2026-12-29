use base64::{engine::general_purpose::STANDARD, Engine};
use std::{fs, path::PathBuf};
use tauri::Manager;

fn data_file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("data.json"))
}
#[tauri::command]
fn load_state(app: tauri::AppHandle) -> String {
    data_file(&app).ok().and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default()
}
#[tauri::command]
fn save_state(app: tauri::AppHandle, data: String) -> Result<(), String> {
    fs::write(data_file(&app)?, data).map_err(|e| e.to_string())
}
#[tauri::command]
fn export_folder(dir: String, prompt: String, images: Vec<String>) -> Result<(), String> {
    let d = PathBuf::from(dir);
    fs::write(d.join("prompt.txt"), prompt).map_err(|e| e.to_string())?;
    for (i, u) in images.iter().enumerate() {
        let (head, b) = u.split_once(',').ok_or("imagen inválida")?;
        let ext = if head.contains("png") { "png" } else { "jpg" };
        let bytes = STANDARD.decode(b).map_err(|e| e.to_string())?;
        fs::write(d.join(format!("Imagen{}.{}", i + 1, ext)), bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![load_state, save_state, export_folder])
        .run(tauri::generate_context!())
        .expect("error al iniciar ProyectAR");
}
