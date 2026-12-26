//! Tauri 코어 프로세스가 들고 있는 Axum 점화 결과 보관 자리.
//! setup 단계에서 점화한 주소를 앱 수명까지 유지함.

use std::sync::Arc;

use snap_core::config::SecretString;
use snap_core::server::stream::LiveBoard;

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
}
