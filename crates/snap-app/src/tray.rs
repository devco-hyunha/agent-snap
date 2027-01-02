//! 알림 트레이 구성. Windows 좌클릭 창 토글과 Linux 호환 메뉴 최상단 창 열기·숨기기를 제공.

use snap_core::locale::app as locale_app;
use tauri::App;
use tauri::AppHandle;
use tauri::Manager;
use tauri::Wry;
use tauri::menu::Menu;
use tauri::menu::MenuItem;
use tauri::tray::MouseButton;
use tauri::tray::MouseButtonState;
use tauri::tray::TrayIconBuilder;
use tauri::tray::TrayIconEvent;

use crate::server_state::AppRuntimeState;

const TRAY_TOGGLE_ID: &str = "tray_toggle_window";
const TRAY_QUIT_ID: &str = "tray_quit";

/// 메인 창 표시 상태를 토글. 숨김이면 복원 후 포커스, 표시 중이면 숨김.
fn toggle_main_window(app: &AppHandle<Wry>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
    } else {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// 알림 트레이 아이콘과 메뉴를 생성해 앱에 등록.
pub fn build_tray(app: &App<Wry>) -> tauri::Result<()> {
    let toggle_item = MenuItem::with_id(
        app,
        TRAY_TOGGLE_ID,
        locale_app::TRAY_TOGGLE_WINDOW.as_str(),
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(
        app,
        TRAY_QUIT_ID,
        locale_app::MENU_QUIT.as_str(),
        true,
        None::<&str>,
    )?;
    let menu = Menu::with_items(app, &[&toggle_item, &quit_item])?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            TRAY_TOGGLE_ID => toggle_main_window(app),
            TRAY_QUIT_ID => {
                if let Some(state) = app.try_state::<AppRuntimeState>() {
                    state.shutdown_all();
                }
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
                toggle_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    let _ = builder.build(app)?;
    Ok(())
}
