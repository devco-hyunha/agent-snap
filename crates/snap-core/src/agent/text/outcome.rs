//! 글자 형식 복원 결과 타입. 왕복 골격은 루프 왕복 조립 파일 `agent/round.rs`가 맡음.

use crate::agent::types::RecordedToolCall;

/// 응답 글자에서 복원한 호출 결과.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextRestore {
    /// 호출을 복원함. 이름·인자 원문을 담음.
    Restored {
        /// 복원한 호출. id는 두지 않음.
        call: RecordedToolCall,
    },

    /// 호출 객체 없는 글자. 최종 답으로 봄.
    NoCall,

    /// 복원·검증에 실패함. 짧은 오류 글자만 담음.
    Rejected {
        /// 모델에 돌려주는 짧은 오류 글자.
        reason: String,
    },
}
