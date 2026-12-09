//! 진단 심각도 필터 동작 시험. 최소 심각도 인자가 어떤 진단을 남기는지 확인.
//!
//! 필터는 `file_diagnostics`의 순수 함수라 언어 서버 없이 직접 확인.
//! 서버 기동·거부 경로는 `diagnostics_timeout.rs`와 `boundary.rs`가 맡음.
//!
//! LSP 심각도 숫자는 1(오류)·2(경고)·3(정보)·4(힌트)라 큰 숫자가 더 약한 신호임.
//! 그래서 "최소 심각도"는 숫자 이하가 아니라 같거나 큰 값만 남기는 비교임.

use snap_core::tools::symbol::file_diagnostics::filter::filter_diagnostics;
use snap_core::tools::symbol::types::DiagnosticHit;

/// 기본 최소 심각도 1(오류): 네 단계 전부 남김.
#[test]
fn default_min_keeps_every_level() {
    let hits = vec![diagnostic(1), diagnostic(2), diagnostic(3), diagnostic(4)];

    let (kept, filtered) = filter_diagnostics(&hits, 1);

    assert_eq!(kept.len(), 4, "min 1 keeps all four levels");
    assert!(!filtered, "nothing dropped means no filter marker");
}

/// 최소 심각도를 올리면 더 약한 신호가 잘림.
#[test]
fn raising_min_severity_drops_weaker_signals() {
    let hits = vec![diagnostic(1), diagnostic(2), diagnostic(3), diagnostic(4)];

    let (kept, filtered) = filter_diagnostics(&hits, 3);

    assert_eq!(kept.len(), 2, "min 3 keeps info and hint only");
    assert_eq!(kept[0].severity, 3, "first kept hit is info");
    assert_eq!(kept[1].severity, 4, "second kept hit is hint");
    assert!(
        filtered,
        "dropping something reports that filtering happened"
    );
}

/// 최소 심각도를 가장 약한 신호까지 올리면 하나만 남음.
#[test]
fn min_at_weakest_level_keeps_only_that_signal() {
    let hits = vec![diagnostic(1), diagnostic(2), diagnostic(4)];

    let (kept, filtered) = filter_diagnostics(&hits, 4);

    assert_eq!(kept.len(), 1, "min 4 keeps the hint only");
    assert_eq!(kept[0].severity, 4, "kept hit is the hint");
    assert!(
        filtered,
        "dropping something reports that filtering happened"
    );
}

/// 최소 심각도보다 약한 신호만 있으면 남는 것 없음.
#[test]
fn min_above_every_signal_keeps_nothing() {
    let hits = vec![diagnostic(1), diagnostic(2)];

    let (kept, filtered) = filter_diagnostics(&hits, 5);

    assert!(kept.is_empty(), "min 5 leaves no hit");
    assert!(
        filtered,
        "dropping everything reports that filtering happened"
    );
}

/// 진단 없는 목록: 필터 표시 없음.
#[test]
fn empty_list_reports_no_filtering() {
    let (kept, filtered) = filter_diagnostics(&[], 1);

    assert!(kept.is_empty(), "empty list stays empty");
    assert!(!filtered, "empty list reports no filtering");
}

/// 심각도와 메시지를 담은 진단 하나. 위치는 0.
fn diagnostic(severity: u8) -> DiagnosticHit {
    DiagnosticHit {
        line: 0,
        start_column: 0,
        end_column: 1,
        severity,
        message: format!("level {severity}"),
    }
}
