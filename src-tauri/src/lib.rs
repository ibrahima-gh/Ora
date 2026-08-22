mod recorder;

use recorder::Recorder;
use tauri::Manager;

#[tauri::command]
fn start_recording(app: tauri::AppHandle, recorder: tauri::State<Recorder>) -> Result<(), String> {
    let name = format!("{}.wav", chrono_millis());
    let path = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("recordings")
        .join(name);
    recorder.start(path)
}

#[tauri::command]
fn stop_recording(recorder: tauri::State<Recorder>) -> Result<String, String> {
    recorder.stop()
}

fn chrono_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Recorder::default())
        .invoke_handler(tauri::generate_handler![start_recording, stop_recording])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
