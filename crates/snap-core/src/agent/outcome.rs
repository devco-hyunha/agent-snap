//! 에이전트 루프 실행 결과 타입 자리. 성공·상한 도달·전송 실행·미지원 정지 필드만 담음.

use crate::agent::fallback::FallbackPoint;
use crate::agent::record::MessageRecord;
use crate::agent::support::ToolUnsupportedError;
use crate::llm::TransportError;

/// 루프가 끝난 자리. 마지막 어시스턴트 내용과 대화 기록.
#[derive(Debug, Clone, PartialEq)]
pub struct LoopAnswer {
    /// 마지막 어시스턴트 응답 내용.
    pub content: String,

    /// 왕복 전체를 쌓은 대화 기록.
    pub record: MessageRecord,

    /// 2안 전환 후보. 도구 호출 없는 텍스트 응답에서 남김(결정 25 3번).
    pub fallback: Option<FallbackPoint>,
}

/// 루프가 끝난 자리 네 형태. 최종 답·상한 도달·전송 실패·미지원 정지.
#[derive(Debug, PartialEq)]
pub enum LoopOutcome {
    /// 최종 답을 받고 정상 종료함.
    Answered(LoopAnswer),

    /// 반복 상한에 도달함. 별도 종료 표시로 남김.
    TurnLimit {
        /// 상한 도달까지 쌓은 대화 기록.
        record: MessageRecord,
    },

    /// 같은 요청을 한 번 더 보내지 않고 전송 오류로 끝남(결정 10).
    Failed {
        /// 02-6이 낸 전송 오류.
        error: TransportError,

        /// 상한 도달까지 쌓은 대화 기록.
        record: MessageRecord,
    },

    /// 서버가 도구를 지원하지 않아 루프를 멈춤. 2안 전환 후보를 함께 남김.
    Unsupported {
        /// 4x 코드로 만든 도구 미지원 오류. 전환 후보 값을 담음.
        error: ToolUnsupportedError,

        /// 감지 시점까지 쌓은 대화 기록.
        record: MessageRecord,
    },
}
