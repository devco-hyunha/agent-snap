//! 에이전트 루프 실행 결과 타입.

use crate::agent::fallback::FallbackPoint;
use crate::agent::format::FormatSwitch;
use crate::agent::record::MessageRecord;
use crate::agent::support::ToolUnsupportedError;
use crate::llm::TransportError;

/// 정상 종료 때 마지막 응답과 대화 기록.
#[derive(Debug, Clone, PartialEq)]
pub struct LoopAnswer {
    /// 마지막 어시스턴트 응답 내용.
    pub content: String,

    /// 왕복 전체를 쌓은 대화 기록.
    pub record: MessageRecord,

    /// 도구 호출 없는 텍스트에서 남긴 전환 후보.
    pub fallback: Option<FallbackPoint>,

    /// 왕복에서 쌓은 전환 기록 한 줄 목록.
    pub switches: Vec<FormatSwitch>,

    /// 마지막 응답의 종료 이유(`finish_reason`). 서버가 보내지 않으면 없음.
    pub finish_reason: Option<String>,

    /// 마지막 응답의 생성 토큰 수(`usage.completion_tokens`). 서버가 보내지 않으면 없음.
    pub tokens_predicted: Option<u64>,

    /// 마지막 응답의 캐시 적중 입력 토큰 수(`usage.prompt_tokens_details.cached_tokens`·`timings.cache_n`).
    pub cached_tokens: Option<u64>,
}

/// 루프 종료 네 형태.
#[derive(Debug, PartialEq)]
pub enum LoopOutcome {
    /// 최종 답을 받고 정상 종료함.
    Answered(LoopAnswer),

    /// 반복 상한 도달.
    TurnLimit {
        /// 상한 도달까지 쌓은 대화 기록.
        record: MessageRecord,

        /// 상한까지 쌓은 전환 기록 한 줄 목록.
        switches: Vec<FormatSwitch>,
    },

    /// 재시도 없이 전송 오류로 종료.
    Failed {
        /// 재시도 래퍼가 낸 전송 오류.
        error: TransportError,

        /// 실패 시점까지 쌓은 대화 기록.
        record: MessageRecord,

        /// 실패 시점까지 쌓은 전환 기록 한 줄 목록.
        switches: Vec<FormatSwitch>,
    },

    /// 도구 미지원으로 루프 정지.
    Unsupported {
        /// 도구 미지원 오류와 전환 후보.
        error: ToolUnsupportedError,

        /// 감지 시점까지 쌓은 대화 기록.
        record: MessageRecord,

        /// 감지 시점까지 쌓은 전환 기록 한 줄 목록.
        switches: Vec<FormatSwitch>,
    },
}
