//! 대화형 루프 연결부 데이터 타입. 턴 지표 한 행, 상태 행만 담고 로직은 두지 않음.

use crate::agent::chat::CommandQueue;
use crate::agent::chat::TurnMetrics;
use crate::agent::chat::instruction::InstructionConnectState;

/// 대화형 루프 한 줄 입력의 판정 결과.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputVerdict {
    /// 루프에 넘길 일반 텍스트 입력(접두 없음, 비어 있지 않음).
    UserText,

    /// 슬래시 커맨드 판정으로 넘길 입력(접두 있음).
    Slash,

    /// 종료 커맨드 입력(`/exit`·`/quit`·빈 줄).
    End,
}

/// 대화형 루프 한 턴의 지표 행. 턴이 끝날 때마다 생성.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnMetric {
    /// 이번 턴에 쓴 모델 이름. 표시용 이름 그대로.
    pub model_name: String,

    /// 이번 턴 생성 토큰 수(`usage.completion_tokens`). 서버가 안 보냈으면 없음.
    pub tokens_predicted: Option<u64>,

    /// 이번 턴 종료 결과 종류.
    pub outcome: TurnOutcomeKind,
}

/// 턴 종료 결과 종류. 값 대신 종류만 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnOutcomeKind {
    /// 최종 답을 받고 정상 종료.
    Answered,

    /// 반복 상한 도달.
    TurnLimit,

    /// 전송 오류로 종료.
    Failed,

    /// 도구 미지원으로 종료.
    Unsupported,

    /// 사용자 취소(Ctrl+C)로 종료.
    Cancelled,
}

/// 대화형 루프 한 세션의 진행 상태. 큐·지표·지시 스냅샷만 들고 다님(로직 없음).
#[derive(Debug, Clone, Default)]
pub struct LoopState {
    /// 응답 중 대기한 커맨드 큐(`queue` 정본).
    pub queue: CommandQueue,

    /// 턴 지표 기록부(`interactive_metrics` 정본).
    pub metrics: TurnMetrics,

    /// 요청 경계 지시 갱신 상태(`instruction/connect` 정본).
    pub instructions: InstructionConnectState,

    /// 지금 턴이 응답 중인지(응답 중 입력 판정 재료).
    pub busy: bool,
}

impl LoopState {
    /// 빈 상태. 큐·지표·지시 스냅샷이 모두 비어 있음.
    pub fn new() -> Self {
        Self::default()
    }
}
