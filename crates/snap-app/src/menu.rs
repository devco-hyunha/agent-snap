//! 네이티브 메뉴 바 구성. 화면 확대·축소·초기화·DevTools 토글 및 종료 메뉴 이벤트를 처리.

use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;

use snap_core::locale::app as locale_app;
use tauri::App;
use tauri::Manager;
use tauri::Wry;
use tauri::menu::Menu;
use tauri::menu::MenuItem;
use tauri::menu::Submenu;

use crate::server_state::AppRuntimeState;

const MENU_ZOOM_IN: &str = "view_zoom_in";
const MENU_ZOOM_OUT: &str = "view_zoom_out";
const MENU_ZOOM_RESET: &str = "view_zoom_reset";
const MENU_DEVTOOLS: &str = "view_devtools";
const MENU_QUIT: &str = "file_quit";

/// 현재 웹뷰 줌 배율(퍼센트 단위, 기본 100%, 범위 60%~200%).
static ZOOM_PERCENT: AtomicU32 = AtomicU32::new(100);

/// 네이티브 메뉴 바를 생성하고 이벤트 핸들러를 등록.
pub fn build_menu(app: &App<Wry>) -> tauri::Result<()> {
    let quit = MenuItem::with_id(
        app,
        MENU_QUIT,
        locale_app::MENU_QUIT.as_str(),
        true,
        Some("CmdOrCtrl+Q"),
    )?;
    let file_menu = Submenu::with_items(app, locale_app::MENU_FILE.as_str(), true, &[&quit])?;

    let zoom_in = MenuItem::with_id(
        app,
        MENU_ZOOM_IN,
        locale_app::MENU_ZOOM_IN.as_str(),
        true,
        Some("CmdOrCtrl+="),
    )?;
    let zoom_out = MenuItem::with_id(
        app,
        MENU_ZOOM_OUT,
        locale_app::MENU_ZOOM_OUT.as_str(),
        true,
        Some("CmdOrCtrl+-"),
    )?;
    let zoom_reset = MenuItem::with_id(
        app,
        MENU_ZOOM_RESET,
        locale_app::MENU_ZOOM_RESET.as_str(),
        true,
        Some("CmdOrCtrl+0"),
    )?;
    let devtools = MenuItem::with_id(
        app,
        MENU_DEVTOOLS,
        locale_app::MENU_DEVTOOLS.as_str(),
        true,
        Some("CmdOrCtrl+Shift+I"),
    )?;
    let view_menu = Submenu::with_items(
        app,
        locale_app::MENU_VIEW.as_str(),
        true,
        &[&zoom_in, &zoom_out, &zoom_reset, &devtools],
    )?;

    let menu = Menu::with_items(app, &[&file_menu, &view_menu])?;
    app.set_menu(menu)?;

    app.on_menu_event(|app, event| match event.id.as_ref() {
        MENU_QUIT => {
            if let Some(state) = app.try_state::<AppRuntimeState>() {
                state.shutdown_all();
            }
            app.exit(0);
        }
        MENU_ZOOM_IN => adjust_zoom(app, 10),
        MENU_ZOOM_OUT => adjust_zoom(app, -10),
        MENU_ZOOM_RESET => set_zoom_percent(app, 100),
        MENU_DEVTOOLS => toggle_devtools(app),
        _ => {}
    });
    Ok(())
}

/// 줌 배율을 증감해 메인 웹뷰에 적용.
fn adjust_zoom(app: &tauri::AppHandle<Wry>, delta: i32) {
    let current = ZOOM_PERCENT.load(Ordering::Relaxed) as i32;
    let next = (current + delta).clamp(60, 200) as u32;
    set_zoom_percent(app, next);
}

/// 지정 퍼센트(60~200)를 배율로 환산해 메인 웹뷰에 적용.
fn set_zoom_percent(app: &tauri::AppHandle<Wry>, percent: u32) {
    ZOOM_PERCENT.store(percent, Ordering::Relaxed);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_zoom(f64::from(percent) / 100.0);
    }
}

/// 디버그 빌드에서 메인 웹뷰 DevTools를 토글(릴리스에서는 안전 no-op).
#[cfg(debug_assertions)]
fn toggle_devtools(app: &tauri::AppHandle<Wry>) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_devtools_open() {
            window.close_devtools();
        } else {
            window.open_devtools();
        }
    }
}

#[cfg(not(debug_assertions))]
fn toggle_devtools(_app: &tauri::AppHandle<Wry>) {}
