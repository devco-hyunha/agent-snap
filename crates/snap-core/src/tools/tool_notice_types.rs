//! 도구 실행 상세 알림 데이터 타입.

use std::sync::Arc;

/// 도구 실행 상세 알림 한 건. `call_id`·대상·오류 여부·소요 시간·결과 요약·diff를 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolNoticeDetail {
    /// 도구 호출 식별자.
    pub call_id: String,

    /// 도구 이름.
    pub name: String,

    /// 작업 대상(파일 경로·명령 등).
    pub target: String,

    /// 오류 종료 여부.
    pub is_error: bool,

    /// 실행 소요 시간(밀리초).
    pub duration_ms: u64,

    /// 짧은 결과 요약.
    pub result: String,

    /// 쓰기·편집 도구 수정 diff(선택).
    pub diff: Option<String>,
}

/// 도구 실행 상세 알림 구독자.
pub type ToolDetailHook = Arc<dyn Fn(&ToolNoticeDetail) + Send + Sync>;
