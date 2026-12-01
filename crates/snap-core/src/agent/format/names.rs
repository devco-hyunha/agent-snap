//! 형식 이름 매핑. 설정 값 문자열과 형식을 잇는 규칙.
//! `PAIRS`가 허용값·이름 매핑 정본. 타입 정의는 `call`에 남음.

use crate::agent::format::call::ToolCallFormat;

impl ToolCallFormat {
    /// 설정 값과 형식을 잇는 짝. 허용값·이름 매핑 정본.
    pub const PAIRS: [(Self, &'static str); 3] = [
        (Self::Openai, "openai"),
        (Self::Text, "text"),
        (Self::Auto, "auto"),
    ];

    /// 설정 값 문자열을 형식으로 옮김. 목록 밖은 없음.
    pub fn from_setting(value: &str) -> Option<Self> {
        Self::PAIRS
            .iter()
            .find(|(_, name)| *name == value)
            .map(|(format, _)| *format)
    }

    /// 설정 파일과 오류 문구가 쓰는 이름.
    pub fn as_str(self) -> &'static str {
        Self::PAIRS
            .iter()
            .find(|(format, _)| *format == self)
            .map(|(_, name)| *name)
            .unwrap_or(Self::PAIRS[0].1)
    }

    /// 글자 형식인지.
    pub const fn is_text(self) -> bool {
        matches!(self, Self::Text)
    }
}
