//! Tauri setup 단계. 설정을 읽고 Axum 서버를 점화한 뒤 코어 런타임에
//! 서비스를 띄우고 주소를 상태에 올림. 점화 재료는 `ignite`, 보관은 `server_state`.

use std::sync::Arc;

use tauri::App;
use tauri::Manager;
use tauri::Wry;

use crate::ignite;
use crate::server_state::AxumServer;
use crate::setup_error::SetupError;

/// Tauri setup 단계. 설정 읽기, Axum 점화, 서비스 구동, 상태 등록을 순서로 맡음.
pub fn ignite_server(app: &mut App<Wry>) -> Result<(), SetupError> {
    let config_dir = snap_core::config::config_dir();
    let config = snap_core::config::read_config(&config_dir)
        .map_err(|error| SetupError::Config(error.to_string()))?;
    let config = Arc::new(config);
    let project = std::path::PathBuf::from(".");
    // 점화는 코어 런타임에서 진행(리스너 소스 소유권 규칙).
    let ignited = tauri::async_runtime::block_on(ignite::ignite(&ignite::IgniteInput {
        config: Arc::clone(&config),
        config_dir: &config_dir,
        project: &project,
    }))
    .map_err(|error| SetupError::Ignite(error.to_string()))?;
    // 서비스는 코어 런타임에 띄움. `live`는 구동까지 들고 있어야 라우트가 씀.
    let live = Arc::clone(&ignited.live);
    tauri::async_runtime::spawn(async move {
        use std::future::IntoFuture;
        let _live = live;
        ignited.service.into_future().await;
    });
    app.manage(AxumServer {
        addr: ignited.addr,
        https: ignited.https,
        live: ignited.live,
        token: ignited.token,
    });
    Ok(())
}

/// 점화 주소를 조회하는 명령. 프론트가 서버 주소를 확인하는 창구. 스킴까지 붙인 주소로 돌려줌.
#[tauri::command]
pub fn server_addr(state: tauri::State<'_, AxumServer>) -> String {
    let scheme = if state.https { "https" } else { "http" };
    format!("{scheme}://{}", state.addr)
}

/// 점화 토큰을 조회하는 명령. 프론트가 인증 헤더에 실을 값을 메모리로만 받음.
#[tauri::command]
pub fn server_token(state: tauri::State<'_, AxumServer>) -> String {
    state.token.expose().to_owned()
}
