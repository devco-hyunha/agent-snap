//! 승인자 트레이트. `Tool`과 분리된 확인 계약.

use crate::tools::approval::result::Approval;

/// 도구 실행 전에 확인을 받는 계약.
/// `Tool::executes_writes`가 참일 때만 확인을 부름.
///
/// `Send + Sync` 초계: `execute` 브리지의 워커 스레드가 컨텍스트째로 승인자를 쓰기 위해 필요함(결정 49).
pub trait Approver: Send + Sync {
    /// 실행 전 확인 요청을 받고 승인·거부·만료를 돌림.
    /// `action`은 사람이 읽는 동작 단위 설명.
    fn approve(&self, tool_name: &str, action: &str) -> Approval;
}
