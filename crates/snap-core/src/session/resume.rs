//! 세션 이어 가기. 세션 파일을 읽고 마지막 턴까지 다시 조립.
//! 조립 실패(잘린 줄)는 그 줄을 건너뛰고 이유를 밝힘.

use std::path::Path;

use crate::locale::session::LINE_SKIPPED_REASONS;
use crate::locale::session::READ_FAILED;
use crate::session::record::StoredTurn;
use crate::session::store::session_file_in;

/// 이어 가기 결과. 조립된 턴 목록과 건너뛴 줄의 이유 목록.
#[derive(Debug, Clone, PartialEq)]
pub struct ResumeResult {
    /// 마지막 턴까지 조립된 턴 목록. 파일 순서 그대로.
    pub turns: Vec<StoredTurn>,

    /// 건너뛴 줄의 이유 목록. 줄 순서 그대로.
    pub skipped_reasons: Vec<String>,
}

/// 세션 파일을 읽어 턴 목록으로 조립. 파일이 없으면 빈 목록.
pub fn resume_session(working_dir: &Path, session_id: &str) -> Result<ResumeResult, ResumeError> {
    let path = session_file_in(working_dir, session_id);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ResumeResult::default());
        }
        Err(_) => return Err(ResumeError::ReadFailed),
    };
    let mut turns = Vec::new();
    let mut skipped_reasons = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<StoredTurn>(line) {
            Ok(turn) => turns.push(turn),
            Err(_) => skipped_reasons.push(LINE_SKIPPED_REASONS.to_owned()),
        }
    }
    Ok(ResumeResult {
        turns,
        skipped_reasons,
    })
}

/// 세션 읽기 실패. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum ResumeError {
    /// 세션 파일을 읽지 못함.
    #[error("{READ_FAILED}")]
    ReadFailed,
}

/// 빈 이어 가기 결과. 파일 없음도 이 값으로 돌려줌.
impl Default for ResumeResult {
    /// 빈 목록. 건너뛴 줄 없음.
    fn default() -> Self {
        Self {
            turns: Vec::new(),
            skipped_reasons: Vec::new(),
        }
    }
}
