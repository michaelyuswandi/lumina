use crate::capture::{
    self, CapturePermissionStatus, CaptureTarget,
};

#[tauri::command]
pub fn list_capture_targets() -> Result<Vec<CaptureTarget>, String> {
    capture::list_targets()
}

#[tauri::command]
pub fn get_capture_permission() -> CapturePermissionStatus {
    capture::permission_status()
}

#[tauri::command]
pub fn request_capture_permission() -> bool {
    capture::request_permission()
}

#[tauri::command]
pub fn open_capture_settings() -> Result<(), String> {
    capture::open_settings()
}
