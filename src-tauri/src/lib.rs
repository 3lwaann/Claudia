mod chat;
mod clips;
mod ocr;
mod phone;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// Shows the widget, or hides it when it is already in front.
fn toggle(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) {
            let _ = w.hide();
        } else {
            let _ = w.show();
            let _ = w.set_focus();
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state != ShortcutState::Pressed {
                        return;
                    }
                    if shortcut.key == Code::KeyO {
                        // Ctrl+Alt+O: straight to Scan text.
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                        let _ = app.emit("open-panel", "ocr");
                    } else {
                        toggle(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            ocr::ocr_image,
            chat::claude_installed,
            chat::claude_chat,
            chat::gemini_cli_installed,
            chat::agy_installed,
            chat::agy_chat,
            chat::gemini_cli_chat,
            chat::open_claude_code,
            chat::gemini_has_key,
            chat::gemini_set_key,
            chat::gemini_clear_key,
            chat::gemini_chat,
            clips::clips_view,
            clips::clips_set_watching,
            clips::clips_clear,
            phone::phone_status,
            phone::phone_start,
            phone::phone_stop,
            phone::phone_reset
        ])
        .setup(|app| {
            clips::start();
            // Start with Windows, hidden in the tray.
            let _ = app.autolaunch().enable();
            let _ = app
                .global_shortcut()
                .register(Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::Space));
            let _ = app
                .global_shortcut()
                .register(Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyO));

            let open = MenuItem::with_id(app, "open", "Open Claudia", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Claudia")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => toggle(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        toggle(tray.app_handle());
                    }
                })
                .build(app)?;

            // Opened by hand (not by Windows at start-up): show the widget.
            if !std::env::args().any(|a| a == "--hidden") {
                toggle(app.handle());
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Claudia");
}
