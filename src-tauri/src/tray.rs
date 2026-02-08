use crate::tray_positioner;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::{AppHandle, Manager};

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let handle = app.clone();
    let quit_handle = app.clone();

    // Track when the window was last shown to prevent immediate hiding
    let last_show_time = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(10)));
    let last_show_time_for_event = last_show_time.clone();

    app.manage(last_show_time);

    let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&quit_i])?;

    let mut builder = tauri::tray::TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |_tray, event| match event.id.as_ref() {
            "quit" => {
                quit_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(move |_tray, event| {
            handle_tray_event(&handle, event, &last_show_time_for_event);
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;

    Ok(())
}

fn handle_tray_event(
    handle: &AppHandle,
    event: tauri::tray::TrayIconEvent,
    last_show_time: &Arc<Mutex<Instant>>,
) {
    match event {
        tauri::tray::TrayIconEvent::Click {
            button: tauri::tray::MouseButton::Left,
            button_state: tauri::tray::MouseButtonState::Up,
            position,
            ..
        } => {
            if let Some(window) = handle.get_webview_window("main") {
                if window.is_visible().unwrap_or(false) {
                    let _ = window.hide();
                } else {
                    if let Ok(mut guard) = last_show_time.lock() {
                        *guard = Instant::now();
                    }

                    let _ = window.set_position(tauri::PhysicalPosition::new(-10000, -10000));
                    let _ = window.show();

                    if let Ok(outer_size) = window.outer_size() {
                        let _ = window.hide();
                        let current_scale_factor = window.scale_factor().unwrap_or(1.0);

                        let (logical_width, logical_height) =
                            if outer_size.width == 0 || outer_size.height == 0 {
                                (300.0, 450.0)
                            } else {
                                (
                                    outer_size.width as f64 / current_scale_factor,
                                    outer_size.height as f64 / current_scale_factor,
                                )
                            };

                        if let Ok(available_monitors) = window.available_monitors() {
                            let target_monitor = available_monitors.iter().find(|mon| {
                                let pos = mon.position();
                                let size = mon.size();
                                let cursor_x_i32 = position.x as i32;
                                let cursor_y_i32 = position.y as i32;
                                cursor_x_i32 >= pos.x
                                    && cursor_x_i32 < pos.x + size.width as i32
                                    && cursor_y_i32 >= pos.y
                                    && cursor_y_i32 < pos.y + size.height as i32
                            });

                            if let Some(monitor) = target_monitor {
                                let target_scale_factor = monitor.scale_factor();
                                let projected_width = (logical_width * target_scale_factor) as u32;
                                let projected_height = (logical_height * target_scale_factor) as u32;
                                let target_pos = tray_positioner::calculate_window_position(
                                    position.x,
                                    position.y,
                                    projected_width,
                                    projected_height,
                                    monitor,
                                );
                                let _ = window.set_position(target_pos);
                            }
                        }
                    }
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        }
        _ => {}
    }
}
