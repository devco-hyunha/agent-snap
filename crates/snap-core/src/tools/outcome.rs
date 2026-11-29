//! 도구 결과 생성 로직 자리. 성공·실패·잘림 결과 만들기만 담음.

use crate::tools::result::ToolOutcome;

/// 본문을 `max_chars` 글자 수까지로 줄여 결과로 만듦.
///
/// 한도 이하이면 성공 결과를 그대로 돌려줌. 글자 단위 잘림이라 한글·이모지도 경계를 넘지 않음.
pub fn truncate_outcome(content: &str, max_chars: usize) -> ToolOutcome {
    if content.chars().count() <= max_chars {
        return ToolOutcome::Success {
            content: content.to_owned(),
        };
    }
    let keep: String = content.chars().take(max_chars).collect();
    let truncated_chars = content.chars().count() - max_chars;
    ToolOutcome::Truncated {
        content: keep,
        truncated_chars,
    }
}

/// 성공 결과 만들기 창구.
pub fn success(content: String) -> ToolOutcome {
    ToolOutcome::Success { content }
}

/// 실패 결과 만들기 창구. 이유 한 줄만 받아 `오류: 이유` 형태로 감쌈.
pub fn failure(reason: String) -> ToolOutcome {
    ToolOutcome::Failure { reason }
}
