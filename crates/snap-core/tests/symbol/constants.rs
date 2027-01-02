//! 심볼 상수 확인 시험. 기본 최소 심각도와 정규식 특수 문자 폴백 동작을 확인.

use serde_json::json;

use snap_core::consts::symbol::SYMBOL_DEFAULT_MIN_SEVERITY;
use snap_core::locale::symbol::SYMBOL_FALLBACK_PATTERN_FAILED;
use snap_core::tools::FindRefs;
use snap_core::tools::Tool;

use crate::materials::Workspace;
use crate::materials::config;

/// 기본 최소 심각도 1(오류): 가장 강한 진단을 놓치지 않음 확인.
#[tokio::test]
async fn default_min_severity_is_the_strongest_level() {
    assert_eq!(
        SYMBOL_DEFAULT_MIN_SEVERITY, 1,
        "default min severity is the strongest level"
    );
}

/// 정규식 특수 문자만 있는 이름: 조용한 빈 결과가 아니라 실패로 표시됨.
#[tokio::test]
async fn metacharacter_name_fails_loudly_instead_of_empty_result() {
    let workspace = Workspace::new();
    let file = workspace.file("notes.md", "plain text only\n");
    let tool = FindRefs;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": file.display().to_string(), "symbol": "..."}),
        )
        .await;

    let text = outcome.to_string();
    assert!(
        text.contains(SYMBOL_FALLBACK_PATTERN_FAILED.as_str()),
        "metacharacter name reports the pattern failure: {text}"
    );
}
