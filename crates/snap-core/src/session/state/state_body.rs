//! 임시 상태 문서 본문 조립. 실제 상태만 담고 파일과 다른 값은 담지 않음.

use crate::session::state::state_types::SessionState;

/// 상태 한 건을 마크다운 본문으로 만듦.
#[must_use]
pub fn state_markdown(state: &SessionState) -> String {
    let mut lines = vec![
        "# 작업 상태".to_owned(),
        String::new(),
        format!("- 모델: {}", state.model_name),
        format!("- 맥락 한도: {}", state.context_window),
    ];
    if !state.summary.is_empty() {
        lines.push(String::new());
        lines.push("## 요약".to_owned());
        lines.push(state.summary.clone());
    }
    if !state.constraints.is_empty() {
        lines.push(String::new());
        lines.push("## 제약".to_owned());
        for text in &state.constraints {
            lines.push(format!("- {text}"));
        }
    }
    lines.join("\n")
}
