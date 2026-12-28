//! 디렉터리 목록 읽기. 대상 경로의 직계 항목만 읽고 이름순으로 정렬함.
//! 트리는 한 단계씩 나누어 읽으므로 재귀 호출을 하지 않음.

use std::fs::read_dir;
use std::path::Path;

use crate::server::files::types::FileEntryView;
use crate::tools::guard::is_blocked_file;

/// 디렉터리 직계 항목 목록을 읽음. 폴더 먼저, 같은 종류끼리는 이름순.
/// `.git`과 차단 비밀 파일은 목록에서 제외함.
pub fn list_entries(dir: &Path) -> Vec<FileEntryView> {
    let Ok(reader) = read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<FileEntryView> = reader
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name();
            let is_git = name
                .to_str()
                .is_some_and(|s| s.eq_ignore_ascii_case(".git"));
            !is_git && !is_blocked_file(Path::new(&name))
        })
        .map(|entry| FileEntryView {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_dir: entry.path().is_dir(),
        })
        .collect();
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    entries
}
