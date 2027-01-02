//! 알림 문구 요구: 압축 알림이 로케일 키에서 나오는지와 슬롯 채움 확인.
//! 실행 창구 호출 확인은 `window` 파일이 맡음.

use snap_core::agent::MessageRecord;
use snap_core::agent::RecordedToolCall;
use snap_core::agent::chat::CompactConnectFailure;
use snap_core::agent::chat::CompactRun;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact_failure_notices;
use snap_core::agent::chat::compact_failure_reason;
use snap_core::agent::chat::compact_notices;
use snap_core::agent::chat::fill;
use snap_core::agent::chat::run_compact_command;
use snap_core::locale::chat::CHAT_COMPACT_FAILED;
use snap_core::locale::chat::CHAT_COMPACT_PRUNED;
use snap_core::locale::compact::COMPACT_BACKOFF;
use snap_core::locale::compact::COMPACT_NOTHING_TO_DO;
use snap_core::locale::compact::COMPACT_REFUSED;
use snap_core::locale::compact::COMPACT_RULES_REINJECTED;
use snap_core::locale::compact::COMPACT_SUMMARIZED;
use snap_core::locale::compact::COMPACT_TEMPLATE_MISSING;
use snap_core::session::RecordRedactor;

use super::materials::summarizing_request;

/// 대화에 도구 결과를 붙임. 호출 신원과 함께 도구 결과 역할을 씀.
fn push_tool(record: &mut MessageRecord, id: &str, body: &str) {
    let call = RecordedToolCall::new(Some(id.to_owned()), "bash", "{}");
    record.push_tool_result(&call, body);
}

#[test]
fn success_notices_use_locale_keys() {
    // 압축 이벤트 알림: 잘라내기·요약·재주입 문구가 로케일 키에서 나오는지.
    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    push_tool(&mut record, "call-0", &"나".repeat(3000));
    push_tool(&mut record, "call-1", &"다".repeat(3000));
    record.push_text_tool_result(&"라".repeat(2000));
    push_tool(&mut record, "call-2", &"마".repeat(3000));
    push_tool(&mut record, "call-3", &"바".repeat(3000));
    record.push_text_tool_result("뒤 대화");
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();

    let run = run_compact_command(&mut summarizing_request(
        &mut record,
        &mut state,
        &mut registry,
        &redactor,
    ));

    let outcome = match run {
        CompactRun::Done(outcome) => outcome,
        other => panic!("expected a compacted run, got {other:?}"),
    };

    let notices = compact_notices(&outcome);

    assert!(
        notices.iter().any(|text| text.contains("잘라냈습니다")),
        "the pruning notice is the locale text"
    );
    assert!(
        notices.contains(&COMPACT_SUMMARIZED.to_owned()),
        "the summary notice is the locale text itself"
    );
    assert!(
        notices.contains(&COMPACT_RULES_REINJECTED.to_owned()),
        "the reinjection notice is the locale text itself"
    );
}

#[test]
fn failure_notices_map_every_reason_to_a_locale_key() {
    // 실패 이유 4종이 각각 로케일 키 문구로 이어지는지(즉석 문자열 없음).
    let cases = [
        (CompactConnectFailure::NothingToDo, COMPACT_NOTHING_TO_DO),
        (CompactConnectFailure::Backoff, COMPACT_BACKOFF),
        (
            CompactConnectFailure::SummaryInvalid,
            COMPACT_TEMPLATE_MISSING,
        ),
        (CompactConnectFailure::StillOver, COMPACT_REFUSED),
    ];

    for (failure, reason) in cases {
        assert_eq!(
            compact_failure_reason(&failure),
            reason,
            "each failure reason has its own locale key"
        );

        let notices = compact_failure_notices(&failure);

        assert_eq!(notices.len(), 1, "one notice per failure");
        assert!(
            notices[0].contains(reason.as_str()),
            "the reason text comes from the locale key"
        );
        assert!(
            notices[0].starts_with(
                &CHAT_COMPACT_FAILED[..CHAT_COMPACT_FAILED
                    .find("{}")
                    .unwrap_or(CHAT_COMPACT_FAILED.len())]
            ),
            "the failure notice fills the reason into the locale format"
        );
    }
}

#[test]
fn the_pruned_count_fills_the_locale_format() {
    // 잘라내기 수치는 로케일 형식의 슬롯만 채움.
    let outcome = snap_core::agent::chat::CompactConnectOutcome {
        pruned: 3,
        outcome: snap_core::agent::chat::compact::types::CompactOutcome {
            pruned: 3,
            summary: String::new(),
            constraints: Vec::new(),
            rules_reinjected: false,
        },
        reinjected: false,
    };

    let notices = compact_notices(&outcome);

    assert_eq!(
        notices,
        vec![fill(CHAT_COMPACT_PRUNED.as_str(), &["3"])],
        "one line only, the count is filled into the locale format"
    );
}
