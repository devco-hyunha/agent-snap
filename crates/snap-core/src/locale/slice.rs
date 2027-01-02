//! 한국어·영어 문자열 슬라이스 쌍을 런타임 언어에 따라 반환하는 로케일 슬라이스 키.

use std::ops::Deref;

use crate::locale::language::Language;
use crate::locale::language::current_language;

/// 한국어·영어 정적 문자열 슬라이스 쌍 보관 키.
#[derive(Debug)]
pub struct LocaleSlice {
    ko: &'static [&'static str],
    en: &'static [&'static str],
}

impl LocaleSlice {
    /// 한국어·영어 정적 문자열 슬라이스 쌍으로 생성.
    #[must_use]
    pub const fn new(ko: &'static [&'static str], en: &'static [&'static str]) -> Self {
        Self { ko, en }
    }

    /// 현재 활성 언어의 문자열 슬라이스를 반환.
    #[must_use]
    pub fn as_slice(&self) -> &'static [&'static str] {
        match current_language() {
            Language::Ko => self.ko,
            Language::En => self.en,
        }
    }
}

impl Deref for LocaleSlice {
    type Target = [&'static str];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}
