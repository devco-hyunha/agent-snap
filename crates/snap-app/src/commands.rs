//! Tauri 프론트 IPC 명령 5종(`server_addr`·`server_token`·`startup_status`·`retry_startup`·`save_text_file`).

use snap_core::locale::app::STATE_LOCK_ERROR;

use crate::server_state::AppRuntimeState;
use crate::server_state::StartupStatus;
use crate::setup::try_ignite_server;

/// 점화 주소를 조회하는 명령. 점화 실패 시 빈 문자열 반환.
#[tauri::command]
pub fn server_addr(state: tauri::State<'_, AppRuntimeState>) -> String {
    let Ok(guard) = state.server.read() else {
        return String::new();
    };
    let Some(ref srv) = *guard else {
        return String::new();
    };
    let scheme = if srv.https { "https" } else { "http" };
    format!("{scheme}://{}", srv.addr)
}

/// 점화 토큰을 조회하는 명령. 점화 실패 시 빈 문자열 반환.
#[tauri::command]
pub fn server_token(state: tauri::State<'_, AppRuntimeState>) -> String {
    let Ok(guard) = state.server.read() else {
        return String::new();
    };
    guard
        .as_ref()
        .map(|srv| srv.token.expose().to_owned())
        .unwrap_or_default()
}

/// 현재 기동 상태(성공 여부·오류 원인·설정 폴더·HTTPS 여부)를 조회하는 명령.
#[tauri::command]
pub fn startup_status(state: tauri::State<'_, AppRuntimeState>) -> StartupStatus {
    state
        .status
        .read()
        .map(|g| g.clone())
        .unwrap_or_else(|_| StartupStatus {
            ok: false,
            error: STATE_LOCK_ERROR.as_str().to_owned(),
            config_dir: String::new(),
            https: false,
        })
}

/// 기동 실패 상태에서 설정을 다시 읽고 내장 서버 점화를 재시도하는 명령.
#[tauri::command]
pub fn retry_startup(state: tauri::State<'_, AppRuntimeState>) -> StartupStatus {
    let config_dir = snap_core::config::config_dir();
    let config_dir_str = config_dir.display().to_string();
    let next = match try_ignite_server(&config_dir) {
        Ok(server) => {
            let https = server.https;
            if let Ok(mut guard) = state.server.write() {
                if let Some(prev) = guard.take() {
                    prev.shutdown.cancel();
                }
                *guard = Some(server);
            }
            StartupStatus {
                ok: true,
                error: String::new(),
                config_dir: config_dir_str,
                https,
            }
        }
        Err(error) => StartupStatus {
            ok: false,
            error: error.to_string(),
            config_dir: config_dir_str,
            https: false,
        },
    };
    if let Ok(mut st) = state.status.write() {
        *st = next.clone();
    }
    next
}

/// 네이티브 저장 다이얼로그로 사용자가 고른 경로에 텍스트 파일 저장.
#[tauri::command]
pub fn save_text_file(path: String, content: String) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("empty_path".to_owned());
    }
    std::fs::write(trimmed, content).map_err(|error| error.to_string())
}
