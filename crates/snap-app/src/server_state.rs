//! Tauri 코어 프로세스가 들고 있는 Axum 점화 결과와 기동 상태 보관 자리.
//! 점화 실패 시에도 무음 종료 대신 오류 안내 상태를 보관하고, 앱 종료 시 서버·자식을 정리함.

use std::sync::Arc;
use std::sync::RwLock;

use serde::Serialize;
use snap_core::config::SecretString;
use snap_core::server::stream::LiveBoard;
use tokio_util::sync::CancellationToken;

/// 코어 프로세스 상태에 올리는 Axum 점화 결과.
pub struct AxumServer {
    /// 실제 수신 주소(포트 포함). 프론트 연결 확인에 씀.
    pub addr: String,
    /// HTTPS 여부.
    pub https: bool,
    /// 실시간 이벤트 자리. 구동까지 수명 유지.
    pub live: Arc<LiveBoard>,
    /// 요청 인증 토큰. Debug에 값이 안 나오게 래퍼로 보관.
    pub token: SecretString,
    /// 내장 서버와 PTY 정리용 종료 토큰.
    pub shutdown: CancellationToken,
}

/// 프론트엔드에 전달하는 기동 상태 요약(비밀 값 미포함).
#[derive(Clone, Serialize)]
pub struct StartupStatus {
    /// 서버 점화 성공 여부.
    pub ok: bool,
    /// 실패 시 원인 요약(성공이면 빈 문자열).
    pub error: String,
    /// 사용자 설정 폴더 경로(온보딩 안내용).
    pub config_dir: String,
    /// HTTPS로 구동 중인지 여부(로컬 CA 안내용).
    pub https: bool,
}

/// 앱 전역 기동 상태 보관소. 점화 성공·실패 전환과 종료 정리를 담당.
pub struct AppRuntimeState {
    /// 현재 구동 중인 내장 Axum 서버(실패 시 없음).
    pub server: RwLock<Option<AxumServer>>,
    /// 프론트 조회용 최신 기동 상태.
    pub status: RwLock<StartupStatus>,
}

impl AppRuntimeState {
    /// 내장 Axum graceful shutdown 신호 발행 및 상주 LSP 자식 일괄 회수.
    pub fn shutdown_all(&self) {
        if let Ok(guard) = self.server.read()
            && let Some(ref srv) = *guard
        {
            srv.shutdown.cancel();
        }
        snap_core::tools::symbol::shutdown_all_lsp_sessions();
    }
}
