use tauri::PhysicalPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskbarEdge {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub bounds_x: i32,
    pub bounds_y: i32,
    pub bounds_width: u32,
    pub bounds_height: u32,

    pub work_x: i32,
    pub work_y: i32,
    pub work_width: u32,
    pub work_height: u32,
}

impl MonitorInfo {
    pub fn detect_taskbar_edge(&self) -> TaskbarEdge {
        let work_right = self.work_x + self.work_width as i32;
        let bounds_right = self.bounds_x + self.bounds_width as i32;
        let work_bottom = self.work_y + self.work_height as i32;
        let bounds_bottom = self.bounds_y + self.bounds_height as i32;

        // Check horizontal differences first
        if self.work_x > self.bounds_x {
            // Work area starts further right -> taskbar is on the left
            return TaskbarEdge::Left;
        }

        if work_right < bounds_right {
            // Work area ends earlier -> taskbar is on the right
            return TaskbarEdge::Right;
        }

        // Check vertical differences
        if self.work_y > self.bounds_y {
            // Work area starts lower, taskbar is on top
            return TaskbarEdge::Top;
        }

        if work_bottom < bounds_bottom {
            // Work area ends higher, taskbar is on bottom
            return TaskbarEdge::Bottom;
        }

        // Default to bottom if we can't detect
        TaskbarEdge::Bottom
    }
}

pub fn calculate_window_position(
    cursor_x: f64,
    cursor_y: f64,
    window_width: u32,
    window_height: u32,
    monitor: &tauri::window::Monitor,
) -> PhysicalPosition<i32> {
    let monitor_pos = monitor.position();
    let monitor_size = monitor.size();

    // Get work area size (on Windows it excludes the taskbar)
    let work_size = monitor.work_area().size;
    let work_pos = monitor.work_area().position;

    let monitor_info = MonitorInfo {
        bounds_x: monitor_pos.x,
        bounds_y: monitor_pos.y,
        bounds_width: monitor_size.width,
        bounds_height: monitor_size.height,
        work_x: work_pos.x,
        work_y: work_pos.y,
        work_width: work_size.width,
        work_height: work_size.height,
    };

    let taskbar_edge = monitor_info.detect_taskbar_edge();

    let mut x = cursor_x - (window_width as f64 / 2.0);

    let mut y = match taskbar_edge {
        TaskbarEdge::Bottom => {
            cursor_y - window_height as f64 - 10.0
        }
        TaskbarEdge::Top => {
            cursor_y + 10.0
        }
        TaskbarEdge::Left | TaskbarEdge::Right => {
            cursor_y + 10.0
        }
    };

    let work_right = work_pos.x as f64 + work_size.width as f64;
    let work_bottom = work_pos.y as f64 + work_size.height as f64;

    if x + window_width as f64 > work_right {
        x = work_right - window_width as f64;
    }
    if x < work_pos.x as f64 {
        x = work_pos.x as f64;
    }

    if y + window_height as f64 > work_bottom {
        y = cursor_y - window_height as f64 - 10.0;

        if y + window_height as f64 > work_bottom {
            y = work_bottom - window_height as f64;
        }
    }
    if y < work_pos.y as f64 {
        y = work_pos.y as f64;
    }

    PhysicalPosition::new(x as i32, y as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_taskbar_bottom() {
        let monitor = MonitorInfo {
            bounds_x: 0,
            bounds_y: 0,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: 0,
            work_y: 0,
            work_width: 1920,
            work_height: 1040, // 40px taskbar at bottom
        };

        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Bottom);
    }

    #[test]
    fn test_detect_taskbar_top() {
        let monitor = MonitorInfo {
            bounds_x: 0,
            bounds_y: 0,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: 0,
            work_y: 40, // 40px taskbar at top
            work_width: 1920,
            work_height: 1040,
        };

        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Top);
    }

    #[test]
    fn test_detect_taskbar_left() {
        let monitor = MonitorInfo {
            bounds_x: 0,
            bounds_y: 0,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: 40, // 40px taskbar on left
            work_y: 0,
            work_width: 1880,
            work_height: 1080,
        };

        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Left);
    }

    #[test]
    fn test_detect_taskbar_right() {
        let monitor = MonitorInfo {
            bounds_x: 0,
            bounds_y: 0,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: 0,
            work_y: 0,
            work_width: 1880, // 40px taskbar on right
            work_height: 1080,
        };

        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Right);
    }

    #[test]
    fn test_detect_taskbar_default_when_no_difference() {
        let monitor = MonitorInfo {
            bounds_x: 0,
            bounds_y: 0,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: 0,
            work_y: 0,
            work_width: 1920,
            work_height: 1080,
        };

        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Bottom);
    }

    #[test]
    fn test_window_positioning_taskbar_priority() {
        // When both left and bottom have differences, left should take priority
        let monitor = MonitorInfo {
            bounds_x: 0,
            bounds_y: 0,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: 40, // Left taskbar
            work_y: 0,
            work_width: 1880,
            work_height: 1040, // Also bottom difference
        };

        // Left should be detected first due to check order
        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Left);
    }

    #[test]
    fn test_window_positioning_with_large_taskbar() {
        let monitor = MonitorInfo {
            bounds_x: 0,
            bounds_y: 0,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: 0,
            work_y: 0,
            work_width: 1920,
            work_height: 900, // 180px taskbar (large)
        };

        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Bottom);
    }

    #[test]
    fn test_window_positioning_with_secondary_monitor_offset() {
        // Secondary monitor with negative coordinates
        let monitor = MonitorInfo {
            bounds_x: -1920,
            bounds_y: 0,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: -1920,
            work_y: 0,
            work_width: 1920,
            work_height: 1040,
        };

        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Bottom);
    }

    #[test]
    fn test_window_positioning_vertical_stacked_monitors() {
        // Monitor stacked vertically (above primary)
        let monitor = MonitorInfo {
            bounds_x: 0,
            bounds_y: -1080,
            bounds_width: 1920,
            bounds_height: 1080,
            work_x: 0,
            work_y: -1080,
            work_width: 1920,
            work_height: 1040,
        };

        assert_eq!(monitor.detect_taskbar_edge(), TaskbarEdge::Bottom);
    }
}
