//! 영속 승인 패턴 조회·삭제 라우트 응답 타입 정의.

use serde::Serialize;

/// 영속 승인 패턴 목록 응답.
#[derive(Serialize)]
pub(super) struct ApprovalPatternsResponse {
    /// 안전 검증을 통과한 영속 승인 패턴 목록.
    pub patterns: Vec<String>,
}
