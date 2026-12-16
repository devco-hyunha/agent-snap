//! 문자 체계 판정 표. 스캔과 감시체가 함께 쓰는 대상 언어 체계 기준 한 곳.

/// 대상 언어(한국어) 체계 문자인지 확인. 한글 문면과 패치움·자모를 함께 본다.
#[must_use]
pub(super) fn is_target_script(ch: char) -> bool {
    matches!(ch,
        '\u{1100}'..='\u{11FF}'
        | '\u{3130}'..='\u{318F}'
        | '\u{A960}'..='\u{A97F}'
        | '\u{D7B0}'..='\u{D7FF}'
        | '\u{AC00}'..='\u{D7A3}'
    )
}

/// 비율 기준 문자인지 확인. 대문자는 고유명사 자리, 숫자·구두점은 제외한다.
#[must_use]
pub(super) fn is_measured(ch: char) -> bool {
    !ch.is_whitespace() && ch.is_alphabetic() && !ch.is_uppercase()
}
