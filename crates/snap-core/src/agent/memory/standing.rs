//! 상시 층 한 줄. 계획에 영향 주는 제약만 한 줄로 싣음.
//! 긴 본문·사실은 저장하지 않음.

/// 상시 층 한 줄 조립. 제약 행 목록을 한 줄로 붙임. 빈 목록이면 없음.
#[must_use]
pub fn standing_line(constraints: &[String]) -> Option<String> {
    let trimmed: Vec<&str> = constraints
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .collect();
    (!trimmed.is_empty()).then(|| trimmed.join(" / "))
}
