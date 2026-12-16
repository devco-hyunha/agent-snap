//! 글자 반복 정규화. 본문 글자와 원문 위치를 한 칸씩 맞추는 표만 만듦.

/// 본문 하나를 정규화한 글자 표. 글자마다 원문 위치를 하나씩 짝지음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GlyphTable {
    /// 비교에 쓰는 글자(소문자). 순서대로 들어감.
    glyphs: Vec<char>,

    /// 글자별 원문 문자 위치. `glyphs`와 길이가 같음.
    positions: Vec<usize>,
}

impl GlyphTable {
    /// 글자 수.
    pub(crate) fn len(&self) -> usize {
        self.glyphs.len()
    }

    /// 자리 글자(소문자).
    #[must_use]
    pub(crate) fn glyph_at(&self, index: usize) -> char {
        self.glyphs[index]
    }

    /// 자리 글자의 원문 위치.
    #[must_use]
    pub(crate) fn pos_of(&self, index: usize) -> usize {
        self.positions[index]
    }

    /// 구간을 글자 묶음으로 돌려줌. 단위 문자 채우는 데 씀.
    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        self.glyphs[from..to].iter().collect()
    }
}

/// 본문을 소문자 글자 표로 바꿈. 글자 하나가 행 하나라 위치 계산이 어긋나지 않음.
#[must_use]
pub(crate) fn table_of(text: &str) -> GlyphTable {
    let mut glyphs = Vec::new();
    let mut positions = Vec::new();
    for (pos, ch) in text.chars().enumerate() {
        glyphs.push(ch.to_lowercase().next().unwrap_or(ch));
        positions.push(pos);
    }
    GlyphTable { glyphs, positions }
}
