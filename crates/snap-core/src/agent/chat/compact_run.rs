//! `/compact` 실행 조립. 압축 연결 창구와 압축 결과→알림 문구 조립을 한곳에 모음.
//! 압축 단계 로직은 04-2 `compact`·`compact_connect`가 정본이고 여기서는 부르는 순서만 맡음.

use crate::agent::MessageRecord;
use crate::agent::chat::compact::attempts::AttemptState;
use crate::agent::chat::compact::constraints::ConstraintRegistry;
use crate::agent::chat::compact_connect::CompactConnectFailure;
use crate::agent::chat::compact_connect::CompactConnectOutcome;
use crate::agent::chat::compact_connect::run_compact;
use crate::agent::chat::compact_notice::compact_failure_notices;
use crate::agent::chat::compact_notice::compact_notices;
use crate::agent::types::RecordedMessage;
use crate::session::RecordRedactor;

/// `/compact` 실행에 필요한 창구 재료. 기록·창·상태·레지스트리·가리기·지시·요약 클로저를 한 번에 담음.
/// 대화형 루프가 없어 호출부(실행 창구·시험)가 재료를 채워 넘긴다.
pub struct CompactRequest<'a> {
    /// 압축할 기록. 성공하면 전송 맥락이 이 기록으로 교체됨.
    pub record: &'a mut MessageRecord,

    /// 지금 쓸 창 한도(결정 20).
    pub context_window: u64,

    /// 요약 반복 제어 상태(결정 71: 상한 3회+백오프).
    pub state: &'a mut AttemptState,

    /// 제약 레지스트리. 요약에서 분리해 따로 보존함.
    pub registry: &'a mut ConstraintRegistry,

    /// 압축 입력 1차 가리기(결정 30).
    pub redactor: &'a RecordRedactor,

    /// 지금 요청에 싣힌 지시 텍스트. 없으면 압축 후 재주입.
    pub instructions: Option<&'a str>,

    /// 요약 생성 클로저(모델 호출은 호출부가 결정).
    pub summarize: &'a dyn Fn(&[RecordedMessage]) -> String,
}

/// `/compact` 실행 결과. 성공한 압축이나 실패 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompactRun {
    /// 압축에 성공함.
    Done(CompactConnectOutcome),

    /// 압축에 실패함.
    Failed(CompactConnectFailure),
}

/// `/compact` 실행. 압축 연결 창구를 부르고 성공·실패를 결과로 돌려줌.
/// 재주입 판정·입력 가리기·전송 맥락 교체는 `run_compact`가 맡음(여기서 재구현 없음).
pub fn run_compact_command(request: &mut CompactRequest<'_>) -> CompactRun {
    match run_compact(
        request.record,
        request.context_window,
        request.state,
        request.registry,
        request.redactor,
        request.instructions,
        request.summarize,
    ) {
        Ok(outcome) => CompactRun::Done(outcome),
        Err(failure) => CompactRun::Failed(failure),
    }
}

/// `/compact` 실행 결과를 사용자에게 보여 줄 알림 문구 목록. 문구는 전부 로케일 키만 씀.
#[must_use]
pub fn compact_result_notices(run: &CompactRun) -> Vec<String> {
    match run {
        CompactRun::Done(outcome) => compact_notices(outcome),
        CompactRun::Failed(failure) => compact_failure_notices(failure),
    }
}
