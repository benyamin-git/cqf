use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Listener, Manager,
};
use tauri_plugin_notification::NotificationExt;

use crate::state::AppState;

pub struct TrayState {
    toggle: MenuItem<tauri::Wry>,
}

pub fn toggle_label(armed: bool) -> &'static str {
    if armed {
        "Stop capture"
    } else {
        "Arm capture"
    }
}

pub fn tooltip(armed: bool, count: usize) -> String {
    if armed {
        format!("CQF — capturing ({count})")
    } else {
        "CQF".to_string()
    }
}

pub fn batch_notification(succeeded: usize, failed: usize) -> Option<String> {
    if failed > 0 {
        Some(format!("{failed} failed"))
    } else if succeeded > 0 {
        Some(format!("{succeeded} download(s) finished"))
    } else {
        None
    }
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn update_tray(app: &AppHandle, armed: bool, count: usize) {
    if let Some(state) = app.try_state::<TrayState>() {
        let _ = state.toggle.set_text(toggle_label(armed));
    }
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(tooltip(armed, count)));
    }
}

pub fn notify_batch(app: &AppHandle, body: &str) {
    if let Err(error) = app
        .notification()
        .builder()
        .title("CQF")
        .body(body)
        .show()
    {
        tracing::warn!(%error, "could not show batch notification");
    }
}

pub fn setup(app: &mut tauri::App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show CQF", true, None::<&str>)?;
    let toggle = MenuItem::with_id(
        app,
        "toggle-capture",
        toggle_label(false),
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &toggle, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .tooltip("CQF")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main(app),
            "toggle-capture" => {
                let armed = app.state::<AppState>().capture.is_armed();
                if armed {
                    let _ = crate::commands::capture::capture_disarm(app.clone());
                } else {
                    let _ = crate::commands::capture::capture_arm(app.clone());
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;

    app.manage(TrayState { toggle });

    let handle = app.handle().clone();
    app.listen("capture://changed", move |event| {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(event.payload()) else {
            return;
        };
        let armed = value
            .get("armed")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        let count = value
            .get("items")
            .and_then(serde_json::Value::as_array)
            .map(|items| items.len())
            .unwrap_or(0);
        update_tray(&handle, armed, count);
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_label_follows_capture_state() {
        assert_eq!(toggle_label(false), "Arm capture");
        assert_eq!(toggle_label(true), "Stop capture");
    }

    #[test]
    fn tooltip_shows_the_live_count_while_capturing() {
        assert_eq!(tooltip(false, 4), "CQF");
        assert_eq!(tooltip(true, 4), "CQF — capturing (4)");
    }

    #[test]
    fn batch_notification_prefers_failures_and_skips_empty_batches() {
        assert_eq!(
            batch_notification(3, 0).as_deref(),
            Some("3 download(s) finished")
        );
        assert_eq!(batch_notification(3, 2).as_deref(), Some("2 failed"));
        assert_eq!(batch_notification(0, 0), None);
    }
}
