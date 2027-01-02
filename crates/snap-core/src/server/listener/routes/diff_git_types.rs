//! 변경(Diff) 탭 Git 스테이징·Hunk 되돌리기·로컬 커밋 요청·응답 타입 정의.

use serde::Deserialize;
use serde::Serialize;

/// 파일 스테이징·언스테이징 요청.
#[derive(Deserialize)]
pub(super) struct GitPathRequest {
    /// 작업 폴더 기준 상대 경로.
    pub path: String,
}

/// Hunk 단위 되돌리기 요청.
#[derive(Deserialize)]
pub(super) struct GitRevertHunkRequest {
    /// 대상 파일 상대 경로.
    pub path: String,

    /// unified diff 패치 문자열.
    pub patch: String,
}

/// 로컬 커밋 요청.
#[derive(Deserialize)]
pub(super) struct GitCommitRequest {
    /// 비어 있지 않은 커밋 메시지.
    pub message: String,
}

/// Git 조작 결과 응답.
#[derive(Serialize)]
pub(super) struct GitActionResponse {
    /// 작업 성공 여부.
    pub ok: bool,

    /// 간략한 결과 또는 오류 요약(선택).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}
