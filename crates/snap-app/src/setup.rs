//! Tauri setup 단계. 설정 읽기·내장 Axum 점화·초기 상태 등록만 담당(IPC 명령은 `commands`).

use std::sync::Arc;
use std::sync::RwLock;

use tauri::App;
use tauri::Manager;
use tauri::Wry;

use crate::ignite;
use crate::server_state::AppRuntimeState;
use crate::server_state::AxumServer;
use crate::server_state::StartupStatus;
use crate::setup_error::SetupError;

/// 초기 점화 시도. 실패해도 앱을 종료하지 않고 오류 상태를 등록해 온보딩 화면을 표시.
pub fn init_runtime(app: &mut App<Wry>) {
    let config_dir = snap_core::config::config_dir();
    let config_dir_str = config_dir.display().to_string();
    match try_ignite_server(&config_dir) {
        Ok(server) => {
            let status = StartupStatus {
                ok: true,
                error: String::new(),
                config_dir: config_dir_str,
                https: server.https,
            };
            app.manage(AppRuntimeState {
                server: RwLock::new(Some(server)),
                status: RwLock::new(status),
            });
        }
        Err(error) => {
            let status = StartupStatus {
                ok: false,
                error: error.to_string(),
                config_dir: config_dir_str,
                https: false,
            };
            app.manage(AppRuntimeState {
                server: RwLock::new(None),
                status: RwLock::new(status),
            });
        }
    }
}

/// 설정 읽기와 내장 Axum 점화를 수행하고 코어 런타임에 서비스를 구동.
pub(crate) fn try_ignite_server(config_dir: &std::path::Path) -> Result<AxumServer, SetupError> {
    let config = snap_core::config::read_config(config_dir)
        .map_err(|error| SetupError::Config(error.to_string()))?;
    snap_core::locale::set_language_code(&config.language);
    let config = Arc::new(config);
    let project = crate::cli_args::resolve_initial_workspace();
    let ignited = tauri::async_runtime::block_on(ignite::ignite(&ignite::IgniteInput {
        config: Arc::clone(&config),
        config_dir,
        project: &project,
    }))
    .map_err(|error| SetupError::Ignite(error.to_string()))?;
    let live = Arc::clone(&ignited.live);
    let shutdown = ignited.shutdown.clone();
    let service_shutdown = shutdown.clone();
    tauri::async_runtime::spawn(async move {
        let _live = live;
        ignited.service.serve_until_shutdown(service_shutdown).await;
    });
    Ok(AxumServer {
        addr: ignited.addr,
        https: ignited.https,
        live: ignited.live,
        token: ignited.token,
        shutdown,
    })
}
