//! 승인자 트레이트 선언 자리. `Tool` 트레이트와 분리된 확인 계약.

use crate::tools::approval::result::Approval;

/// 도구 실행 전에 확인을 받는 계약. 03-1은 선언만 두고 기본 구현은 03-6에서 만듦.
///
/// 승인 대상 판별은 `Tool::executes_writes`로 하고, 그 결과가 참일 때만 확인을 부름.
pub trait Approver {
    /// 실행 전 확인 요청을 받고 승인·거부·만료를 돌려줌.
    ///
    /// `action`은 사람이 읽는 동작 단위 설명. 도구 이름과 동작 설명만 넘김.
    fn approve(&self, tool_name: &str, action: &str) -> Approval;
}
