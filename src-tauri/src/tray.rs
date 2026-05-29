use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, Emitter, Manager,
};

pub fn setup_tray(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    let new_note = MenuItemBuilder::with_id("new_note", "新建便签").build(app)?;
    let show_all = MenuItemBuilder::with_id("show_all", "显示所有便签").build(app)?;
    let hide_all = MenuItemBuilder::with_id("hide_all", "隐藏所有便签").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "退出秒贴").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[&new_note, &show_all, &hide_all])
        .separator()
        .item(&quit)
        .build()?;

    TrayIconBuilder::with_id("main-tray")
        .icon(app.default_window_icon().cloned().unwrap())
        .tooltip("秒贴 - 桌面便签")
        .menu(&menu)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "new_note" => {
                let _ = app.emit("create-note", ());
            }
            "show_all" => {
                for window in app.webview_windows().values() {
                    let _ = window.show();
                    let _ = window.unminimize();
                }
            }
            "hide_all" => {
                for window in app.webview_windows().values() {
                    let _ = window.minimize();
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let any_visible = app
                    .webview_windows()
                    .values()
                    .any(|w| w.is_visible().unwrap_or(false));
                for window in app.webview_windows().values() {
                    if any_visible {
                        let _ = window.minimize();
                    } else {
                        let _ = window.show();
                        let _ = window.unminimize();
                    }
                }
            }
        })
        .build(app)?;

    Ok(())
}
