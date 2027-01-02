//! BM25 + MMR 원문 회수 데이터 타입 정의.

use std::collections::HashMap;
use std::collections::HashSet;

use crate::context::journal::JournalRow;

/// 토큰화된 저널 문서 한 건.
#[derive(Debug, Clone)]
pub struct TokenizedDoc<'a> {
    /// 원본 저널 행 참조.
    pub row: &'a JournalRow,

    /// 문서 토큰 빈도표.
    pub tf: HashMap<String, usize>,

    /// 고유 토큰 집합(MMR 중복 계산용).
    pub unique: HashSet<String>,

    /// 문서 전체 토큰 길이.
    pub len: usize,
}

/// 회수 결과 한 건.
#[derive(Debug, Clone)]
pub struct RecallHit {
    /// 원본 저널 행.
    pub row: JournalRow,

    /// BM25 점수.
    pub score: f64,
}
