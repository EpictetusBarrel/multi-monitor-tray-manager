mod commands;
mod monitor_utils;
mod tray;
mod tray_positioner;
mod cli_handler;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{Manager, WindowEvent};
use tauri_plugin_log::{Target, TargetKind};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Manual CLI handling to avoid initializing Tauri runtime for simple commands
    // This prevents "Failed to unregister class Chrome_WidgetWin_0" errors
    let args: Vec<String> = std::env::args().collect();
    
    let action = cli_handler::parse_args(&args);
    if action != cli_handler::CliAction::None {
        match cli_handler::execute_action(action) {
            Ok(output) => println!("{}", output),
            Err(e) => eprintln!("{}", e),
        }
        std::process::exit(0);
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_prevent_default::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_cli::init())
        .setup(|app| {
            #[cfg(desktop)]
            {
                tray::create_tray(app.handle())?;
            }

            Ok(())
        })
                .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir { file_name: None }),
                    Target::new(TargetKind::Webview),
                ])
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            commands::get_monitors,
            commands::set_primary_monitor,
            commands::quit_app
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(focused) = event {
                if !focused {
                    // When the window loses focus, hide it after a brief delay
                    // The delay prevents hiding if the window was just shown
                    if let Some(last_show_time) =
                        window.app_handle().try_state::<Arc<Mutex<Instant>>>()
                    {
                        if let Ok(guard) = last_show_time.lock() {
                            let elapsed = guard.elapsed();
                            if elapsed > Duration::from_millis(300) {
                                let _ = window.hide();
                            }
                        }
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
