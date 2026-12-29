#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs, path::PathBuf, process::Command};
use tauri::Manager;

/// El instalador NSIS real de la app, metido adentro de este .exe por el workflow.
const SETUP: &[u8] = include_bytes!("../payload/setup.exe");

fn install_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA").ok_or("No se encontró LOCALAPPDATA")?;
    Ok(PathBuf::from(base).join("ProyectAR"))
}

fn extract() -> Result<PathBuf, String> {
    let p = std::env::temp_dir().join(format!("proyectar-setup-{}.exe", std::process::id()));
    fs::write(&p, SETUP).map_err(|e| e.to_string())?;
    Ok(p)
}

fn run_silent() -> Result<(), String> {
    let setup = extract()?;
    let mut cmd = Command::new(&setup);
    cmd.arg("/S");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // /D= tiene que ir último y sin comillas (regla de NSIS).
        cmd.raw_arg(format!("/D={}", install_dir()?.display()));
    }
    let status = cmd.status().map_err(|e| e.to_string());
    let _ = fs::remove_file(&setup);
    let status = status?;
    if !status.success() {
        return Err(format!("La instalación terminó con {status}"));
    }
    Ok(())
}

#[tauri::command]
fn version() -> &'static str {
    env!("APP_VERSION")
}

#[tauri::command]
async fn install(app: tauri::AppHandle, desktop: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(run_silent)
        .await
        .map_err(|e| e.to_string())??;
    if !desktop {
        // La carpeta real del escritorio, aunque esté redirigida a OneDrive.
        if let Ok(d) = app.path().desktop_dir() {
            let _ = fs::remove_file(d.join("ProyectAR.lnk"));
        }
    }
    Ok(())
}

#[tauri::command]
fn launch(app: tauri::AppHandle) -> Result<(), String> {
    Command::new(install_dir()?.join("proyectar.exe"))
        .spawn()
        .map_err(|e| e.to_string())?;
    app.exit(0);
    Ok(())
}

fn main() {
    // Sin WebView2 no se puede dibujar esta ventana: se abre el instalador
    // común, que lo descarga solo.
    if cfg!(windows) && tauri::webview_version().is_err() {
        if let Ok(setup) = extract() {
            let _ = Command::new(setup).status();
        }
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![version, install, launch])
        .run(tauri::generate_context!())
        .expect("error al iniciar el instalador");
}
