//! 실시간 세션 스트림 이벤트 계약. 세션 이벤트 종류, 이벤트 이름, 커서 필드 이름만 담음.
//! 보관 정책(한도·커서 계산)은 `live_board`가 맡고 여기서는 두지 않음.

use crate::consts::server::LIVE_EVENT_AFTER_FIELD;
use crate::consts::server::LIVE_EVENT_APPROVAL_DECISION;
use crate::consts::server::LIVE_EVENT_APPROVAL_REQUEST;
use crate::consts::server::LIVE_EVENT_ASSISTANT_TEXT;
use crate::consts::server::LIVE_EVENT_COMPACT_NOTICE;
use crate::consts::server::LIVE_EVENT_MESSAGE_QUEUED;
use crate::consts::server::LIVE_EVENT_MESSAGE_REJECTED;
use crate::consts::server::LIVE_EVENT_MONITOR_DETECTED;
use crate::consts::server::LIVE_EVENT_REASONING_TEXT;
use crate::consts::server::LIVE_EVENT_SESSION_END;
use crate::consts::server::LIVE_EVENT_TOOL_CALL;
use crate::consts::server::LIVE_EVENT_TOOL_RESULT;
use crate::consts::server::LIVE_EVENT_TURN_INTERRUPTED;
use crate::consts::server::LIVE_EVENT_USER_MESSAGE;

/// 실시간 세션 스트림에서 보낼 이벤트 하나.
#[derive(Debug, Clone, PartialEq)]
pub enum LiveEvent {
    /// 사용자가 보낸 프롬프트 메시지. 낙관적 UI 치환용 `client_id`를 선택으로 담음.
    UserMessage {
        /// 가리기 처리된 사용자 프롬프트 본문.
        text: String,

        /// 클라이언트 낙관적 행 대조용 식별자.
        client_id: Option<String>,

        /// 수락된 첨부 개수.
        attachment_count: usize,
    },

    /// 어시스턴트 생각(추론) 델타 조각.
    ReasoningText {
        /// 새로 붙은 추론 글자.
        text: String,
    },

    /// 어시스턴트 응답 델타 조각.
    AssistantText {
        /// 새로 붙은 본문 글자.
        text: String,
    },

    /// 도구를 쓰려 함(실행 전).
    ToolCall {
        /// 도구 이름.
        name: String,
    },

    /// 도구 실행이 끝남.
    ToolResult {
        /// 도구 이름.
        name: String,
    },

    /// 도구 실행 전 상세 이벤트(`call_id`·대상 포함).
    ToolCallDetailed {
        /// 도구 호출 식별자.
        call_id: String,

        /// 도구 이름.
        name: String,

        /// 작업 대상(파일 경로·명령 등).
        target: String,
    },

    /// 도구 실행 후 상세 이벤트(`call_id`·대상·오류·소요 시간·결과·diff 포함).
    ToolResultDetailed {
        /// 도구 호출 식별자.
        call_id: String,

        /// 도구 이름.
        name: String,

        /// 작업 대상.
        target: String,

        /// 오류 종료 여부.
        is_error: bool,

        /// 소요 시간(밀리초).
        duration_ms: u64,

        /// 결과 요약.
        result: String,

        /// 인라인 diff(선택).
        diff: Option<String>,
    },

    /// 확인 요청이 대기 목록에 올라감.
    ApprovalRequest {
        /// 대기 목록에서 받은 열쇠.
        key: String,

        /// 확인 요청 동작 단위 설명.
        description: String,
    },

    /// 승인 요청에 결정이 확정됨. 재연결 시 카드 상태를 복원하는 데 씀.
    ApprovalDecision {
        /// 결정된 대기 건의 열쇠.
        key: String,

        /// 확정된 승인 결과.
        approved: bool,
    },

    /// interrupt로 실행이 멈춤. 세션 종료가 아님.
    TurnInterrupted,

    /// 중간 지시가 큐에 쌓임. 다음 턴에 앞부터 전달됨.
    MessageQueued,

    /// 중간 지시가 큐 한도로 거부됨. 큐 밖에서는 실행을 막지 않음.
    MessageRejected {
        /// 거부 이유 문구. 클라이언트가 그대로 보여 줌.
        reason: String,
    },

    /// 감시가 감지 하나를 알림. 감사 기록과 같은 시점이고 표시 경로를 막지 않음.
    MonitorDetected {
        /// 감지 범주 식별자(열거형 이름 소문자 표기).
        category: String,

        /// 판정 규칙 식별자.
        rule: String,
    },

    /// 컨텍스트 압축 실행 및 알림 발행.
    CompactNotice {
        /// 실제 LLM 요약 적용 여부.
        summary_applied: bool,

        /// 압축 전 턴 수.
        before_turns: usize,

        /// 압축 후 턴 수.
        after_turns: usize,

        /// 사용자 표시용 압축 알림 문구 목록.
        notices: Vec<String>,
    },

    /// 세션(턴)이 끝남.
    SessionEnd,
}

/// 실시간 세션 스트림 이벤트 이름. 클라이언트 계약 그대로.
#[must_use]
pub const fn name_of(event: &LiveEvent) -> &'static str {
    match event {
        LiveEvent::UserMessage { .. } => LIVE_EVENT_USER_MESSAGE,
        LiveEvent::ReasoningText { .. } => LIVE_EVENT_REASONING_TEXT,
        LiveEvent::AssistantText { .. } => LIVE_EVENT_ASSISTANT_TEXT,
        LiveEvent::ToolCall { .. } | LiveEvent::ToolCallDetailed { .. } => LIVE_EVENT_TOOL_CALL,
        LiveEvent::ToolResult { .. } | LiveEvent::ToolResultDetailed { .. } => {
            LIVE_EVENT_TOOL_RESULT
        }
        LiveEvent::ApprovalRequest { .. } => LIVE_EVENT_APPROVAL_REQUEST,
        LiveEvent::ApprovalDecision { .. } => LIVE_EVENT_APPROVAL_DECISION,
        LiveEvent::TurnInterrupted => LIVE_EVENT_TURN_INTERRUPTED,
        LiveEvent::MessageQueued => LIVE_EVENT_MESSAGE_QUEUED,
        LiveEvent::MessageRejected { .. } => LIVE_EVENT_MESSAGE_REJECTED,
        LiveEvent::MonitorDetected { .. } => LIVE_EVENT_MONITOR_DETECTED,
        LiveEvent::CompactNotice { .. } => LIVE_EVENT_COMPACT_NOTICE,
        LiveEvent::SessionEnd => LIVE_EVENT_SESSION_END,
    }
}

/// 이벤트 세션 커서 필드 이름.
pub const AFTER_FIELD: &str = LIVE_EVENT_AFTER_FIELD;
