use crate::monitor_utils::{self, DisplayInfo};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn get_monitors() -> Result<Vec<DisplayInfo>, String> {
    monitor_utils::enumerate_displays()
}

#[tauri::command]
pub fn set_primary_monitor(id: String, app: AppHandle) -> Result<(), String> {
    let result = monitor_utils::set_primary_native(&id);

    if result.is_ok() {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
    }

    result
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_monitors_returns_result() {
        // This test verifies the function signature and error handling
        // Actual display enumeration requires Windows display hardware
        let result = get_monitors();

        // The result should be either Ok with displays or Err with error message
        match result {
            Ok(_displays) => {
                // If successful, should return a vector (may be empty in test env)
                // No assertion needed - just verify it returns Ok
            }
            Err(e) => {
                // If failed, should return a descriptive error message
                assert!(!e.is_empty());
            }
        }
    }

    #[test]
    fn test_set_primary_monitor_with_invalid_id() {
        // Create a mock Tauri runtime is complex, so we test the underlying function
        let result = monitor_utils::set_primary_native("INVALID_DISPLAY_ID_12345");
        
        // Should return an error for non-existent display
        assert!(result.is_err());
        if let Err(e) = result {
            assert!(e.contains("not found") || e.contains("Failed"));
        }
    }

    #[test]
    fn test_set_primary_monitor_empty_id() {
        let result = monitor_utils::set_primary_native("");
        
        // Should return an error for empty ID
        assert!(result.is_err());
    }
}
