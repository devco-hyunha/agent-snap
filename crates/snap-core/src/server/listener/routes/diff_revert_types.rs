//! 변경사항 단일 파일 되돌리기 요청·응답 타입 정의.

use serde::Deserialize;
use serde::Serialize;

/// 되돌리기 요청 본문.
#[derive(Deserialize)]
pub(super) struct RevertRequest {
    /// 작업 폴더 기준 상대 파일 경로.
    pub path: String,
}

/// 되돌리기 응답 본문.
#[derive(Serialize)]
pub(super) struct RevertResponse {
    /// 되돌리기 성공 여부.
    pub reverted: bool,
    /// 복원한 상대 파일 경로.
    pub path: String,
}
