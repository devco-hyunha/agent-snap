//! /compact 실행 연결 조립. 재주입 판정→입력 가리기→파이프라인 호출→전송 맥락 교체 순서.
//! 압축 단계 정본은 형제 파일(`pipeline`·`prune`·`summary`)이고 여기서는 호출 순서만 맡음(교체 조립은 `replace`).

use crate::agent::MessageRecord;
use crate::agent::chat::compact::attempts::AttemptState;
use crate::agent::chat::compact::constraints::ConstraintRegistry;
use crate::agent::chat::compact::limits::PruneLimits;
use crate::agent::chat::compact::pipeline::compact_pipeline;
use crate::agent::chat::compact::prune::prune_old_tool_outputs;
use crate::agent::chat::compact::replace::replaced_messages;
use crate::agent::chat::compact::types::CompactFailure;
use crate::agent::chat::compact::types::CompactOutcome;
use crate::agent::instruction_index::reinject::ReinjectCheck;
use crate::agent::instruction_index::reinject::needs_reinjection;
use crate::agent::types::RecordedMessage;
use crate::session::RecordRedactor;

/// 압축 실패 이유. 실행 창구가 실패를 표시할 때 쓰는 이유 종류만 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactConnectFailure {
    /// 줄일 대화가 없음.
    NothingToDo,

    /// 요약 상한 초과, 백오프 대기 중.
    Backoff,

    /// 요약 응답이 템플릿에 맞지 않음.
    SummaryInvalid,

    /// 요약 후에도 한도를 넘음.
    StillOver,
}

/// 파이프라인 실패 이유를 연결 창구 실패 종류로 옮김.
#[must_use]
pub const fn connect_failure_of(failure: &CompactFailure) -> CompactConnectFailure {
    match failure {
        CompactFailure::NothingToDo => CompactConnectFailure::NothingToDo,
        CompactFailure::Backoff => CompactConnectFailure::Backoff,
        CompactFailure::SummaryInvalid => CompactConnectFailure::SummaryInvalid,
        CompactFailure::StillOver { .. } => CompactConnectFailure::StillOver,
    }
}

/// 압축 실행 결과. 성공 결과나 실패 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactConnectOutcome {
    /// 1단에서 잘라낸 도구 결과 수.
    pub pruned: usize,

    /// 압축 결과(제약 재부착 목록 포함).
    pub outcome: CompactOutcome,

    /// 지금 요청에 지시 텍스트가 없어 압축 후 재주입했는지.
    pub reinjected: bool,
}

/// /compact 실행 연결. 재주입 판정을 먼저 하고, 입력 사본을 가려 파이프라인에 넘긴 뒤
/// 성공하면 `MessageRecord::replace`로 전송 맥락만 바꿈(원본 세션 기록은 세션 파일이 정본).
pub fn run_compact(
    record: &mut MessageRecord,
    context_window: u64,
    state: &mut AttemptState,
    registry: &mut ConstraintRegistry,
    redactor: &RecordRedactor,
    instructions: Option<&str>,
    summarize: &dyn Fn(&[RecordedMessage]) -> String,
) -> Result<CompactConnectOutcome, CompactConnectFailure> {
    // 재주입 판정은 파이프라인 호출 전에 평가. 지시 파일·스킬 본문은 요약 대상에서 빼고 압축 후 재주입.
    let reinject_check = ReinjectCheck {
        instructions_present: instructions.is_some(),
    };
    let reinjected = needs_reinjection(&reinject_check);
    // 압축 입력 1차 가리기: 원본을 건드리지 않는 사본에 1차 가리기를 지나게 한 뒤 파이프라인에 넘김.
    let guarded: Vec<RecordedMessage> = record
        .messages()
        .iter()
        .map(|message| {
            RecordedMessage::new(
                message.role,
                &redactor.redact(&message.content),
                &message.tool_calls,
            )
        })
        .collect();
    // 지시 출처는 한 곳: 같은 `instructions`를 파이프라인에도 넘겨 내부 판정과 외부 판정이 같은 값을 쓰게 함.
    match compact_pipeline(
        &guarded,
        context_window,
        state,
        registry,
        instructions,
        summarize,
    ) {
        Ok(outcome) => {
            let pruned = prune_old_tool_outputs(&guarded, &PruneLimits::default()).messages;
            record.replace(replaced_messages(
                &pruned,
                &outcome,
                reinjected,
                instructions,
            ));
            Ok(CompactConnectOutcome {
                pruned: outcome.pruned,
                outcome,
                reinjected,
            })
        }
        Err(failure) => Err(connect_failure_of(&failure)),
    }
}
