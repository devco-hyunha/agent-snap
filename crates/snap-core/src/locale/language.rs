//! 전역 런타임 표시 언어(`AtomicU8`) 상태 관리.

use std::sync::atomic::AtomicU8;
use std::sync::atomic::Ordering;

/// 지원하는 런타임 표시 언어.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Language {
    /// 한국어(기본값).
    Ko = 0,
    /// 영어.
    En = 1,
}

static ACTIVE_LANGUAGE: AtomicU8 = AtomicU8::new(Language::Ko as u8);

/// 현재 활성 런타임 언어를 조회.
#[must_use]
pub fn current_language() -> Language {
    match ACTIVE_LANGUAGE.load(Ordering::Relaxed) {
        1 => Language::En,
        _ => Language::Ko,
    }
}

/// 런타임 활성 언어를 변경.
pub fn set_language(lang: Language) {
    ACTIVE_LANGUAGE.store(lang as u8, Ordering::Relaxed);
}

/// 문자열 코드(`"ko"`·`"en"`)로 런타임 활성 언어를 변경.
pub fn set_language_code(code: &str) {
    match code.trim().to_ascii_lowercase().as_str() {
        "en" => set_language(Language::En),
        _ => set_language(Language::Ko),
    }
}
