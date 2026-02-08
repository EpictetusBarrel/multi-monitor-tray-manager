use log::{error, info, warn};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayInfo {
    pub id: String,
    pub name: String,
    pub is_primary: bool,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Enumerate all active displays connected to the system
pub fn enumerate_displays() -> Result<Vec<DisplayInfo>, String> {
    info!("Enumerating displays");
    let display_set = displayz::query_displays().map_err(|e| {
        error!("Failed to query displays: {}", e);
        format!("Failed to query displays: {}", e)
    })?;

    let mut result = Vec::new();
    for display in display_set.displays() {
        // Get settings if available
        if let Some(settings_cell) = display.settings() {
            let settings = settings_cell.borrow();

            result.push(DisplayInfo {
                id: display.name().to_string(),
                name: display.string().to_string(),
                is_primary: display.is_primary(),
                x: settings.position.0.x,
                y: settings.position.0.y,
                width: settings.resolution.width,
                height: settings.resolution.height,
            });
        }
    }

    if result.is_empty() {
        warn!("No active displays found");
        return Err("No active displays found".to_string());
    }

    info!("Found {} displays", result.len());
    Ok(result)
}

/// Set a display as primary
pub fn set_primary_native(display_id: &str) -> Result<(), String> {
    info!("Setting primary monitor to: {}", display_id);
    let display_set = displayz::query_displays().map_err(|e| {
        error!("Failed to query displays: {}", e);
        format!("Failed to query displays: {}", e)
    })?;

    for display in display_set.displays() {
        if display.name() == display_id {
            // Set as primary
            display.set_primary().map_err(|e| {
                error!("Failed to set primary: {}", e);
                format!("Failed to set primary: {}", e)
            })?;

            // Apply the changes to Windows
            display_set.apply().map_err(|e| {
                error!("Failed to apply changes: {}", e);
                format!("Failed to apply changes: {}", e)
            })?;

            info!("Successfully set primary monitor");
            return Ok(());
        }
    }

    error!("Display '{}' not found", display_id);
    Err(format!("Display '{}' not found", display_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_info_serialization() {
        let display = DisplayInfo {
            id: "DISPLAY1".to_string(),
            name: "Generic PnP Monitor".to_string(),
            is_primary: true,
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };

        let json = serde_json::to_string(&display).unwrap();
        assert!(json.contains("DISPLAY1"));
        assert!(json.contains("Generic PnP Monitor"));
        assert!(json.contains("1920"));
        assert!(json.contains("1080"));
    }

    #[test]
    fn test_display_info_deserialization() {
        let json = r#"{
            "id": "DISPLAY2",
            "name": "Test Monitor",
            "is_primary": false,
            "x": 1920,
            "y": 0,
            "width": 2560,
            "height": 1440
        }"#;

        let display: DisplayInfo = serde_json::from_str(json).unwrap();
        assert_eq!(display.id, "DISPLAY2");
        assert_eq!(display.name, "Test Monitor");
        assert!(!display.is_primary);
        assert_eq!(display.x, 1920);
        assert_eq!(display.y, 0);
        assert_eq!(display.width, 2560);
        assert_eq!(display.height, 1440);
    }

    #[test]
    fn test_display_info_clone() {
        let display = DisplayInfo {
            id: "DISPLAY1".to_string(),
            name: "Monitor 1".to_string(),
            is_primary: true,
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };

        let cloned = display.clone();
        assert_eq!(display.id, cloned.id);
        assert_eq!(display.name, cloned.name);
        assert_eq!(display.is_primary, cloned.is_primary);
        assert_eq!(display.x, cloned.x);
        assert_eq!(display.y, cloned.y);
        assert_eq!(display.width, cloned.width);
        assert_eq!(display.height, cloned.height);
    }
}

