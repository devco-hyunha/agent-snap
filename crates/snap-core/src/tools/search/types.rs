//! 목록·검색 결과 타입. 상한 값 묶음과 결과 요약 필드.

/// `grep` 결과 상한 및 옵션 값 묶음.
pub(crate) struct SearchLimits {
    /// 파일당 매치 줄 상한.
    pub max_matches: usize,

    /// 출력 줄 길이 상한.
    pub max_columns: usize,

    /// 파일당 읽는 바이트 상한.
    pub max_bytes: usize,

    /// 매치 앞뒤 문맥 줄 수(`-C`).
    pub context_lines: usize,

    /// 매치된 파일명만 출력할지 여부.
    pub files_only: bool,

    /// 파일 경로 포함 글롭 필터(선택).
    pub include_glob: Option<String>,
}

/// 검색 결과 요약. 매치 줄 수 합계와 출력 본문.
pub(crate) struct SearchReport {
    /// 매치 줄 수 합계.
    pub matched_lines: u64,

    /// 검색 출력 본문.
    pub body: String,
}
