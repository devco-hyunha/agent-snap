//! 심볼 이름으로 그립 폴백용 정규식 패턴 하나를 만듦.

use crate::consts::symbol::SYMBOL_REGEX_SUFFIX;

/// 심볼 이름을 정규식 예약 문자 없이 매칭되는 패턴으로 만듦.
/// 예약 문자를 포함한 이름은 실패로 표시해 조용한 빈 결과로 넘기지 않음.
pub fn symbol_pattern(symbol: &str) -> Result<String, ()> {
    let escaped: String = symbol
        .chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '_' => ch.to_string(),
            _ => String::new(),
        })
        .collect();
    if escaped.is_empty() {
        return Err(());
    }
    Ok(format!("{escaped}{SYMBOL_REGEX_SUFFIX}"))
}
