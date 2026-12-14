//! 상태 라인 표시 조립(04-4 T3). 모델 이름+사용률 %(분모 `context_window`)+임계 경고.
//! 값이 없으면 숨김, 턴 단위 갱신(호출 시점마다 새로 계산). 문구는 전부 로케일 키.

use crate::agent::chat::notice::fill;
use crate::agent::chat::status_line_types::StatusLine;
use crate::agent::chat::status_line_types::StatusLineInput;
use crate::locale::chat::CHAT_STATUS_LINE;
use crate::locale::chat::CHAT_STATUS_LINE_THRESHOLD_WARNING;

/// 상태 라인 한 줄을 조립함. 모델 이름이나 창 한도가 없으면 숨김.
#[must_use]
pub fn status_line_of(input: &StatusLineInput) -> StatusLine {
    let Some(model_name) = input.model_name.as_ref() else {
        return hidden_line();
    };
    if input.context_window == 0 {
        return hidden_line();
    }
    let used_percent = used_percent_of(input.used_tokens, input.context_window);
    let head = fill_status_line(model_name, input, used_percent);
    // 임계 도달이면 경고 문구를 뒤에 이음.
    let text = match input.threshold_reached {
        true => format!("{head}{}", CHAT_STATUS_LINE_THRESHOLD_WARNING),
        false => head,
    };
    StatusLine {
        text,
        used_percent,
        warning: input.threshold_reached,
        hidden: false,
    }
}

/// 숨김 상태 라인. 값이 없는 칸은 보여주지 않는다.
#[must_use]
pub fn hidden_line() -> StatusLine {
    StatusLine {
        text: String::new(),
        used_percent: 0,
        warning: false,
        hidden: true,
    }
}

/// 창 대비 사용률 퍼센트(내림). 창이 0이면 0(나눗셈 없이 가드).
#[must_use]
pub const fn used_percent_of(used_tokens: u64, context_window: u64) -> u64 {
    match context_window {
        0 => 0,
        _ => used_tokens * 100 / context_window,
    }
}

/// 상태 라인 문구 형식의 슬롯을 채움. 슬롯 정본은 `notice::fill`(복제 금지).
fn fill_status_line(model_name: &str, input: &StatusLineInput, used_percent: u64) -> String {
    fill(
        CHAT_STATUS_LINE,
        &[
            model_name,
            &used_percent.to_string(),
            &input.used_tokens.to_string(),
            &input.context_window.to_string(),
        ],
    )
}
