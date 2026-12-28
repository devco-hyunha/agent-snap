//! 변경 수집. git으로 워킹 트리 변경을 목록화하고, 이전·이후 내용을 similar로 줄 단위 비교한다.

use std::path::Path;

use similar::DiffOp;
use similar::TextDiff;

use crate::server::diff::git_source::changed_paths;
use crate::server::diff::git_source::head_content;
use crate::server::diff::git_source::working_content;
use crate::server::diff::hunk::group_hunks;
use crate::server::diff::types::DiffFileView;
use crate::server::diff::types::DiffLineKind;
use crate::server::diff::types::DiffLineView;

/// 워킹 트리에서 바뀐 파일별 diff를 모음. git이 없거나 저장소가 아니면 빈 목록.
#[must_use]
pub fn collect_diffs(project_dir: &Path) -> Vec<DiffFileView> {
    changed_paths(project_dir)
        .iter()
        .map(|path| {
            file_diff(
                path,
                &head_content(project_dir, path),
                &working_content(project_dir, path),
            )
        })
        .filter(|file| !file.hunks.is_empty())
        .collect()
}

/// 파일 하나의 이전·이후 diff를 similar로 계산하고 hunk로 묶음.
#[must_use]
pub fn file_diff(path: &str, old: &str, new: &str) -> DiffFileView {
    let diff = TextDiff::from_lines(old, new);
    let lines = diff_lines(&diff);
    DiffFileView {
        path: path.to_owned(),
        hunks: group_hunks(&lines),
    }
}

/// 계산 결과를 줄 번호가 붙은 줄 목록으로 펴냄.
fn diff_lines(diff: &TextDiff<'_, '_, str>) -> Vec<DiffLineView> {
    let mut lines = Vec::new();
    for op in diff.ops() {
        match op {
            DiffOp::Equal {
                old_index,
                new_index,
                len,
            } => {
                for offset in 0..*len {
                    lines.push(make_line(
                        DiffLineKind::Context,
                        Some(old_index + offset + 1),
                        Some(new_index + offset + 1),
                        text_of(diff.old_slice(old_index + offset)),
                    ));
                }
            }
            DiffOp::Delete {
                old_index, old_len, ..
            } => {
                for offset in 0..*old_len {
                    lines.push(make_line(
                        DiffLineKind::Deleted,
                        Some(old_index + offset + 1),
                        None,
                        text_of(diff.old_slice(old_index + offset)),
                    ));
                }
            }
            DiffOp::Insert {
                new_index, new_len, ..
            } => {
                for offset in 0..*new_len {
                    lines.push(make_line(
                        DiffLineKind::Added,
                        None,
                        Some(new_index + offset + 1),
                        text_of(diff.new_slice(new_index + offset)),
                    ));
                }
            }
            DiffOp::Replace {
                old_index,
                old_len,
                new_index,
                new_len,
            } => {
                for offset in 0..*old_len {
                    lines.push(make_line(
                        DiffLineKind::Deleted,
                        Some(old_index + offset + 1),
                        None,
                        text_of(diff.old_slice(old_index + offset)),
                    ));
                }
                for offset in 0..*new_len {
                    lines.push(make_line(
                        DiffLineKind::Added,
                        None,
                        Some(new_index + offset + 1),
                        text_of(diff.new_slice(new_index + offset)),
                    ));
                }
            }
        }
    }
    lines
}

/// 줄 번호와 종류, 본문을 담은 한 줄을 만듦.
fn make_line(
    kind: DiffLineKind,
    old_number: Option<usize>,
    new_number: Option<usize>,
    text: String,
) -> DiffLineView {
    DiffLineView {
        kind,
        old_number,
        new_number,
        text,
    }
}

/// 슬라이스를 줄 본문으로 바꿈. 끝 줄바꿈만 벗긴다.
fn text_of(slice: Option<&str>) -> String {
    slice.unwrap_or("").trim_end_matches('\n').to_owned()
}
