//! 상태 라인 표시 조립 시험. 사용률 %(분모 `context_window`), 임계 경고, 값 없으면 숨김, 턴 단위 갱신.

use snap_core::agent::chat::StatusLineInput;
use snap_core::agent::chat::status_line_of;
use snap_core::agent::chat::used_percent_of;
use snap_core::locale::chat::CHAT_STATUS_LINE;
use snap_core::locale::chat::CHAT_STATUS_LINE_THRESHOLD_WARNING;

/// 재료 한 건을 만들어 넘김.
fn input(model: Option<&str>, window: u64, used: u64, warning: bool) -> StatusLineInput {
    StatusLineInput {
        model_name: model.map(str::to_owned),
        context_window: window,
        used_tokens: used,
        threshold_reached: warning,
    }
}

#[test]
fn the_line_shows_model_percent_and_window_denominator() {
    // 사용률 분모는 `context_window`.
    let line = status_line_of(&input(Some("local-model"), 1000, 250, false));

    assert!(!line.hidden, "values are present, the line shows");
    assert_eq!(line.used_percent, 25, "usage is window-relative");
    assert!(
        line.text.contains("local-model"),
        "the model name is shown: {}",
        line.text
    );
    assert!(
        line.text.contains("25"),
        "the percent is shown: {}",
        line.text
    );
    assert!(
        line.text.contains("1000"),
        "the window is the denominator: {}",
        line.text
    );
}

#[test]
fn the_threshold_warning_is_appended_when_reached() {
    // 임계 도달 시 경고 표시.
    let line = status_line_of(&input(Some("local-model"), 1000, 800, true));

    assert!(line.warning, "the warning flag is set");
    assert!(
        line.text
            .contains(CHAT_STATUS_LINE_THRESHOLD_WARNING.as_str()),
        "the warning text is the locale key: {}",
        line.text
    );
}

#[test]
fn no_warning_when_below_the_threshold() {
    // 임계 아래면 경고가 없다.
    let line = status_line_of(&input(Some("local-model"), 1000, 100, false));

    assert!(!line.warning, "no warning below the threshold");
    assert!(
        !line
            .text
            .contains(CHAT_STATUS_LINE_THRESHOLD_WARNING.as_str()),
        "no warning text: {}",
        line.text
    );
}

#[test]
fn a_missing_model_hides_the_line() {
    // 값 없으면 숨김: 모델 이름이 없으면 보여주지 않음.
    let line = status_line_of(&input(None, 1000, 500, true));

    assert!(line.hidden, "a missing model hides the line");
    assert!(line.text.is_empty(), "no text is produced");
    assert!(!line.warning, "a hidden line carries no warning");
}

#[test]
fn a_zero_window_hides_the_line() {
    // 값 없으면 숨김: 창 한도가 0이면 분모가 없어 보여주지 않음.
    let line = status_line_of(&input(Some("local-model"), 0, 500, false));

    assert!(line.hidden, "a zero window hides the line");
    assert_eq!(line.used_percent, 0, "no percent is computed");
}

#[test]
fn the_line_is_rebuilt_for_every_call() {
    // 턴 단위 갱신: 같은 창이라도 넘어온 값대로 다시 계산됨(이전 값 잔존 없음).
    let first = status_line_of(&input(Some("model-a"), 1000, 100, false));
    let second = status_line_of(&input(Some("model-b"), 1000, 900, true));

    assert_eq!(first.used_percent, 10, "first turn value");
    assert_eq!(
        second.used_percent, 90,
        "second turn value replaces the first"
    );
    assert!(
        !second.text.contains("model-a"),
        "the previous model name is not kept"
    );
    assert_eq!(
        second.used_percent, 90,
        "the percent follows the newest input"
    );
}

#[test]
fn the_percent_guard_divides_only_with_a_window() {
    // 창이 0이면 나눗셈을 하지 않고 0.
    assert_eq!(used_percent_of(500, 0), 0, "no division by zero");
    assert_eq!(used_percent_of(500, 1000), 50, "normal percent");
}

#[test]
fn the_line_uses_the_locale_format() {
    // 문구는 로케일 키 형식에서 슬롯만 채움(즉석 문자열 없음).
    let line = status_line_of(&input(Some("local-model"), 1000, 300, false));

    assert!(
        line.text
            .starts_with(&CHAT_STATUS_LINE[..CHAT_STATUS_LINE.find("{}").unwrap_or(0)]),
        "the locale format leads the line: {}",
        line.text
    );
}
