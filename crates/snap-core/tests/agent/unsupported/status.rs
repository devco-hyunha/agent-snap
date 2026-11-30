//! 4x 상태 코드 판별 책임 시험. 미지원 표 걸림과 이유 있는 오류 문구만 확인.

use snap_core::agent::FallbackPoint;
use snap_core::agent::fallback_point_of;
use snap_core::agent::is_tool_unsupported_status;
use snap_core::agent::tool_unsupported_of;
use snap_core::consts::agent::TOOL_UNSUPPORTED_STATUS_CODES;
use snap_core::llm::RedactedSummary;
use snap_core::llm::TransportError;
use snap_core::locale::agent::TOOL_UNSUPPORTED;

/// 감지 표의 첫 코드. 표가 비어 있지 않음을 확인하는 데 씀.
const FIRST_TABLE_CODE: u16 = TOOL_UNSUPPORTED_STATUS_CODES[0];

/// 표 밖 코드. 재시도 후보 코드와 2xx를 함께 둠.
const TABLE_OUTSIDE_CODES: [u16; 8] = [200, 401, 403, 408, 429, 500, 502, 504];

/// 가린 본문 요약으로 상태 오류를 만든 것.
fn status_error(code: u16) -> TransportError {
    TransportError::status(code, RedactedSummary::new(String::new()), None)
}

#[test]
fn table_codes_all_detect_unsupported() {
    for code in TOOL_UNSUPPORTED_STATUS_CODES {
        assert!(
            is_tool_unsupported_status(code),
            "table code {code} detects tool unsupported"
        );
    }
}

#[test]
fn codes_outside_table_are_not_detected() {
    for code in TABLE_OUTSIDE_CODES {
        assert!(
            !is_tool_unsupported_status(code),
            "code {code} stays outside the detection table"
        );
    }
}

#[test]
fn detected_code_becomes_fallback_point() {
    let code = FIRST_TABLE_CODE;
    assert_eq!(
        fallback_point_of(code),
        Some(FallbackPoint::ToolUnsupported { code }),
        "table code moves to the fallback point"
    );
    assert_eq!(
        fallback_point_of(429),
        None,
        "code outside the table leaves no fallback point"
    );
}

#[test]
fn status_error_becomes_reasoned_error() {
    let code = FIRST_TABLE_CODE;
    let Some(error) = tool_unsupported_of(&status_error(code)) else {
        return;
    };
    assert_eq!(error.code, code, "reasoned error carries the code");
    assert_eq!(
        error.to_string(),
        format!("{TOOL_UNSUPPORTED}: {code}"),
        "reasoned error reads as the stop reason with the code"
    );
    assert_eq!(
        error.fallback,
        FallbackPoint::ToolUnsupported { code },
        "reasoned error carries the fallback point of the same code"
    );
}

#[test]
fn status_error_outside_table_has_no_reasoned_error() {
    assert!(
        tool_unsupported_of(&status_error(429)).is_none(),
        "code outside the table is not a tool unsupported error"
    );
    assert!(
        tool_unsupported_of(&status_error(500)).is_none(),
        "5xx is not a tool unsupported error"
    );
}

#[test]
fn non_status_error_has_no_reasoned_error() {
    let error = TransportError::header_wait(1.0);
    assert!(
        tool_unsupported_of(&error).is_none(),
        "transport failure without a status code is not tool unsupported"
    );
}
