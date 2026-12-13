//! 1단계 스캔. 작업 폴더에서 지시 파일만 찾아 경로·메타데이터 행을 모음.
//! 본문은 읽지 않음(3단계 점진 공개의 첫 단계, 본문 온디맨드는 `body`).

use std::path::Path;

use ignore::WalkBuilder;

use crate::agent::instruction_index::types::IndexEntry;
use crate::consts::instruction_index::scan::SCAN_EXTENSIONS;
use crate::consts::instruction_index::scan::SCAN_FILE_NAMES;

/// 작업 폴더 아래 지시 파일을 스캔해 경로·메타데이터 행을 모음.
/// 숨김 폴더(`.git`·`.snap` 등)는 거르고, 지시 파일 후보(정해진 확장자·이름)만 남김.
/// 메타데이터를 못 읽은 파일은 건너뛴다(감지·보존은 요청 경계 쪽 책임).
#[must_use]
pub fn scan_instructions(working_dir: &Path) -> Vec<IndexEntry> {
    let mut builder = WalkBuilder::new(working_dir);
    builder.hidden(true);
    builder
        .build()
        .flatten()
        .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()))
        .filter_map(entry_of)
        .collect()
}

/// 한 항목이 지시 파일 후보이면 메타데이터 행으로 만들고, 아니면 없음.
fn entry_of(entry: ignore::DirEntry) -> Option<IndexEntry> {
    let path = entry.path();
    if !is_instruction_candidate(path) {
        return None;
    }
    let meta = std::fs::metadata(path).ok()?;
    Some(IndexEntry {
        path: path.to_path_buf(),
        bytes: meta.len(),
        modified: meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH),
    })
}

/// 지시 파일 후보인지. 정해진 확장자 또는 정해진 이름(확장자 포함 비교)일 때 참.
fn is_instruction_candidate(path: &Path) -> bool {
    let has_extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| SCAN_EXTENSIONS.contains(&ext));
    if has_extension {
        return true;
    }
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            SCAN_FILE_NAMES
                .iter()
                .any(|base| name.eq_ignore_ascii_case(&format!("{base}.md")))
        })
}
