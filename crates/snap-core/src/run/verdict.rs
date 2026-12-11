//! 검증 명령 실행 결과 타입. 필드만 담고 로직과 문구는 두지 않음.

/// 검증 명령 실행 결과 묶음.
#[derive(Debug)]
pub struct VerifyOutcome {
    /// 종료 코드 0이면 성공.
    pub success: bool,

    /// 화면에 내보낼 본문 한 덩어리.
    pub output: String,
}
