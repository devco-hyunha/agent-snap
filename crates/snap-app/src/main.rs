//! snap 데스크톱 앱 진입점. 단일 인스턴스·공식 플러그인·트레이·메뉴·종료 정리를 연결.

use std::path::PathBuf;

use snap_core::locale::app::APP_BUILD_FAILED;
use tauri::Emitter;
use tauri::Manager;
use tauri::RunEvent;

/// 기존 창을 최상단으로 복원하고 새 `--workspace` 인자가 있으면 프론트에 전달.
fn focus_and_forward_workspace(app: &tauri::AppHandle, argv: &[String], cwd: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    if snap_app::cli_args::parse_workspace_arg(argv).is_some() {
        let resolved = snap_app::cli_args::resolve_workspace_from(argv, &PathBuf::from(cwd));
        let _ = app.emit("snap://open-workspace", resolved.display().to_string());
    }
}

fn main() {
    let app = tauri::Builder::default()
        // 단일 인스턴스 플러그인은 반드시 첫 번째로 등록.
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            focus_and_forward_workspace(app, &argv, &cwd);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            snap_app::commands::server_addr,
            snap_app::commands::server_token,
            snap_app::commands::startup_status,
            snap_app::commands::retry_startup,
            snap_app::commands::save_text_file
        ])
        .setup(|app| {
            snap_app::setup::init_runtime(app);
            let _ = snap_app::tray::build_tray(app);
            let _ = snap_app::menu::build_menu(app);
            Ok(())
        })
        .build(tauri::generate_context!());
    let Ok(app) = app else {
        eprintln!("{APP_BUILD_FAILED}");
        std::process::exit(1);
    };
    app.run(|handle, event| {
        if matches!(event, RunEvent::ExitRequested { .. } | RunEvent::Exit)
            && let Some(state) = handle.try_state::<snap_app::server_state::AppRuntimeState>()
        {
            state.shutdown_all();
        }
    });
}
