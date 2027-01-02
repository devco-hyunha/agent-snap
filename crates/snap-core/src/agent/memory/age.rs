//! 나이 표기. 파일 수정 시각을 초 단위로 받아 행에 붙이는 나이 표시를 만듦.
//! 나이 계산과 행 조립만 맡고 문구 조각은 전부 locale 키에 있어 숫자만 채움.

use crate::locale::memory::MEMORY_LINE_AGE;
use crate::locale::memory::MEMORY_STANDING_AGE;
use crate::locale::memory::MEMORY_STANDING_MARK;

/// 유닉스 초 기준 경과 나이 문자열. 경과 초가 0이면 방금.
#[must_use]
pub fn age_mark(now_seconds: u64, modified_seconds: u64) -> String {
    let elapsed = now_seconds.saturating_sub(modified_seconds);
    MEMORY_STANDING_AGE
        .replace("{0}", MEMORY_STANDING_MARK.as_str())
        .replace("{1}", &elapsed.to_string())
}

/// 색인 행에 나이 표시를 붙인 행. 수정 시각(유닉스 초)과 지금 시각(유닉스 초)을 받음.
#[must_use]
pub fn indexed_line_with_age(line: &str, now_seconds: u64, modified_seconds: u64) -> String {
    let elapsed = now_seconds.saturating_sub(modified_seconds);
    format!(
        "{line} ({})",
        MEMORY_LINE_AGE.replace("{}", &elapsed.to_string())
    )
}
