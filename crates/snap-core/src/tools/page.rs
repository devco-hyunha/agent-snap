//! 읽기 페이지 상한. 줄·바이트 상한·초과 판별과 잘림 글자 수 계산.

use crate::consts::read::READ_MAX_BYTES;
use crate::consts::read::READ_MAX_LINES;
use crate::locale::file::FILE_EMPTY;
use crate::locale::file::FILE_RANGE_PAST_END;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::success;

/// 본문이 읽기 줄·바이트 상한 중 하나라도 넘는지 판별함.
pub(crate) fn exceeds_read_limits(text: &str) -> bool {
    if text.len() > READ_MAX_BYTES {
        return true;
    }
    text.split('\n').count() > READ_MAX_LINES
}

/// 텍스트에서 `offset`줄부터 `limit`줄까지 읽고 두 축 상한을 적용함.
///
/// 빈 파일·마지막 줄 이후 `offset`은 안내 문구. `limit`을 명시하면 요청 구간 밖은 잘림 안내 없이 넘김.
pub(crate) fn read_page(text: &str, offset: usize, limit: usize, limit_given: bool) -> ToolOutcome {
    if text.is_empty() {
        return success(FILE_EMPTY.to_owned());
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let start = offset - 1;
    if start >= lines.len() {
        return failure(format!("{FILE_RANGE_PAST_END}: {}", lines.len()));
    }
    let requested_end = start.saturating_add(limit).min(lines.len());
    let end = start.saturating_add(READ_MAX_LINES).min(requested_end);
    let page = lines[start..end].join("\n");
    let kept = keep_bytes(&page);
    let dropped = dropped_chars(
        &lines,
        start,
        requested_end,
        kept.chars().count(),
        limit_given,
    );
    if dropped == 0 {
        return success(kept);
    }
    ToolOutcome::Truncated {
        content: kept,
        truncated_chars: dropped,
    }
}

/// 페이지를 바이트 상한 안쪽으로만 자른 앞부분. 글자 경계를 넘지 않게 자름.
fn keep_bytes(page: &str) -> String {
    if page.len() <= READ_MAX_BYTES {
        return page.to_owned();
    }
    let mut cut = READ_MAX_BYTES;
    while !page.is_char_boundary(cut) {
        cut -= 1;
    }
    page[..cut].to_owned()
}

/// 상한으로 잘린 글자 수. `limit`을 명시하면 요청 구간에서, 생략하면 파일 전체에서 넘긴 글자만 셈.
fn dropped_chars(
    lines: &[&str],
    start: usize,
    requested_end: usize,
    kept_chars: usize,
    limit_given: bool,
) -> usize {
    let window_end = if limit_given {
        requested_end
    } else {
        lines.len()
    };
    let window_chars = lines[start..window_end].join("\n").chars().count();
    window_chars - kept_chars
}
