//! 입력 바이트의 첫 글자 BOM을 보고 인코딩을 가리는 판정 표 정본.

/// 첫 글자 바이트로 가린 인코딩. 판정 표가 정본.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// UTF-8. BOM 없는 입력은 전부 여기로 옴(기존 동작).
    Utf8,
    /// UTF-8 + BOM.
    Utf8Bom,
    /// UTF-16 리틀 엔디안.
    Utf16Le,
    /// UTF-16 빅 엔디안.
    Utf16Be,
}

impl Encoding {
    /// 변환을 시도할 본문 바이트. 인코딩 표식을 뗀 뒤.
    pub fn body_bytes(self, bytes: &[u8]) -> &[u8] {
        match self {
            Self::Utf8 => bytes,
            Self::Utf8Bom => &bytes[3..],
            Self::Utf16Le | Self::Utf16Be => &bytes[2..],
        }
    }

    /// 오류 문구에 붙이는 인코딩 이름.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf8Bom => "UTF-8 BOM",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
        }
    }
}

/// 첫 글자 바이트를 보고 인코딩을 가림. 정본 판정 표.
/// 표 밖(BOM 없음)은 UTF-8 가정. 깨진 바이트는 변환 단계에서 실패로 드러남.
#[must_use]
pub fn detect_encoding(bytes: &[u8]) -> Encoding {
    match bytes {
        [0xEF, 0xBB, 0xBF, ..] => Encoding::Utf8Bom,
        [0xFF, 0xFE, ..] => Encoding::Utf16Le,
        [0xFE, 0xFF, ..] => Encoding::Utf16Be,
        _ => Encoding::Utf8,
    }
}
