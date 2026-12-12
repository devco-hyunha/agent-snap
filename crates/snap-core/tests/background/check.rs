//! 점검 결과 판단 시험. 세션 재확인 결과를 종료·미종료·변화 없음 세 갈래로 확인.
//! 시험은 가짜 출력으로만 확인하고, 외부 명령·네트워크는 쓰지 않음.

use snap_core::tools::background::check::CheckVerdict;
use snap_core::tools::background::check::judge;
use snap_core::tools::background::reading::SessionReading;
use snap_core::tools::background::state::BackgroundEntry;
use snap_core::tools::background::state::BackgroundState;
use snap_core::tools::background::state::TransitionReason;

/// 대기 항목 + 미종료 + 빈 출력: 변화 없음.
#[test]
fn no_change_keeps_state_without_result() {
    let entry = BackgroundEntry::new("ping".to_owned(), TransitionReason::Explicit, 30, 0);
    let reading = SessionReading {
        exit_code: None,
        stdout: String::new(),
        stderr: String::new(),
    };

    let verdict = judge(&entry, &reading);

    assert_eq!(
        verdict.state,
        BackgroundState::Pending,
        "unchanged entry stays pending"
    );
    assert_eq!(
        verdict.reason,
        TransitionReason::Explicit,
        "unchanged entry keeps its reason"
    );
    assert!(
        verdict.result_text.is_none(),
        "no result text without change"
    );
    assert!(verdict.output.is_empty(), "no output without change");
    assert!(!verdict.should_wake, "no wake without termination");
}

/// 종료 + 출력 완결: 종료 코드·마지막 출력·표준 오류를 결과 하나로, wake 즉시 발생.
#[test]
fn terminated_with_output_wakes_once() {
    let entry = BackgroundEntry::new("ping".to_owned(), TransitionReason::Explicit, 30, 0);
    let reading = SessionReading {
        exit_code: Some(0),
        stdout: "stdout-line\n".to_owned(),
        stderr: "stderr-line".to_owned(),
    };

    let verdict = judge(&entry, &reading);

    assert_eq!(
        verdict.state,
        BackgroundState::EndedUnknown,
        "terminated entry marks ended"
    );
    assert_eq!(
        verdict.reason,
        TransitionReason::Rechecked,
        "termination reason is the recheck"
    );
    let result = verdict.result_text.as_deref().unwrap_or_default();
    assert!(
        result.contains("ping"),
        "result carries the command: {result}"
    );
    assert!(
        result.contains('0'),
        "result carries the exit code: {result}"
    );
    assert!(
        result.contains("stdout-line"),
        "result carries the last stdout: {result}"
    );
    assert!(
        result.contains("stderr-line"),
        "result carries stderr in the same result: {result}"
    );
    assert_eq!(
        verdict.output, "stdout-line\nstderr-line",
        "result carries stdout and stderr together"
    );
    assert!(verdict.should_wake, "termination wakes immediately");
}

/// 미종료 + 출력 증가: 실행 중으로 되살리고 증가분만 넘김, wake는 안 발생.
#[test]
fn running_with_more_output_revives_without_wake() {
    let entry = BackgroundEntry::new("sleep".to_owned(), TransitionReason::Explicit, 30, 0);
    let reading = SessionReading {
        exit_code: None,
        stdout: "grown-line".to_owned(),
        stderr: String::new(),
    };

    let verdict = judge(&entry, &reading);

    assert_eq!(
        verdict.state,
        BackgroundState::Running,
        "grown output revives the entry to running"
    );
    assert_eq!(
        verdict.reason,
        TransitionReason::Rechecked,
        "revival reason is the recheck"
    );
    assert!(
        verdict.result_text.is_none(),
        "running growth does not carry a result text"
    );
    assert_eq!(
        verdict.output, "grown-line",
        "running growth carries the new output only"
    );
    assert!(
        !verdict.should_wake,
        "running growth never wakes on its own"
    );
}

/// 판단 결과는 복제·비교 가능. 목록 갱신 재료로 그대로 씀.
#[test]
fn verdict_is_a_comparable_value() {
    let entry = BackgroundEntry::new(
        "echo".to_owned(),
        TransitionReason::DeadlinePredicted,
        30,
        0,
    );
    let reading = SessionReading {
        exit_code: None,
        stdout: String::new(),
        stderr: String::new(),
    };

    let verdict = judge(&entry, &reading);

    assert_eq!(
        verdict,
        CheckVerdict {
            state: BackgroundState::Pending,
            reason: TransitionReason::DeadlinePredicted,
            result_text: None,
            output: String::new(),
            should_wake: false,
        },
        "unchanged judgment copies cleanly"
    );
}
