//! 표시 길이 상한 계산. 문자 경계를 지킨 상한 인덱스만 계산함.

/// 길이 상한까지의 문자열 인덱스. 문자 경계를 지킴.
/// `llm` 안의 요약·가림 파일만 씀.
pub(super) fn clamp_len(text: &str, max_len: usize) -> usize {
    if text.len() <= max_len {
        return text.len();
    }
    let mut end = 0usize;
    for (index, ch) in text.char_indices() {
        if index + ch.len_utf8() > max_len {
            break;
        }
        end = index + ch.len_utf8();
    }
    end
}
