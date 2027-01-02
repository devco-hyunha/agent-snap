//! 세션 저널 저장소 트레이트 및 JSONL 구현.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::consts::context::JOURNAL_FILE_EXT;
use crate::context::journal::types::JournalError;
use crate::context::journal::types::JournalInput;
use crate::context::journal::types::JournalRow;
use crate::session::redact_text;
use crate::session::session_dir_in;

/// 세션 저널 저장소 추상 경계.
pub trait JournalStore: Send + Sync {
    /// 이벤트 한 건을 단조 `seq`로 추가.
    fn append(&self, input: JournalInput) -> Result<JournalRow, JournalError>;
    /// 유효한 전체 저널 행을 순번 오름차순으로 조회.
    fn load_all(&self) -> Result<Vec<JournalRow>, JournalError>;
    /// 지정 `seq` 행 단건 조회.
    fn get_by_seq(&self, seq: u64) -> Result<Option<JournalRow>, JournalError> {
        Ok(self.load_all()?.into_iter().find(|row| row.seq == seq))
    }
}

/// 세션별 저널 파일 경로 조립.
#[must_use]
pub fn journal_file_in(working_dir: &Path, session_id: &str) -> PathBuf {
    session_dir_in(working_dir).join(format!("{session_id}.{JOURNAL_FILE_EXT}"))
}

/// JSONL 부속 파일 기반 세션 저널 저장소.
#[derive(Debug, Clone)]
pub struct JsonlJournalStore {
    path: PathBuf,
}

impl JsonlJournalStore {
    /// 작업 폴더와 세션 ID로 저장소 생성.
    #[must_use]
    pub fn for_session(working_dir: &Path, session_id: &str) -> Self {
        Self {
            path: journal_file_in(working_dir, session_id),
        }
    }

    /// 명시 파일 경로로 저장소 생성.
    #[must_use]
    pub fn at_path(path: PathBuf) -> Self {
        Self { path }
    }
}

impl JournalStore for JsonlJournalStore {
    fn append(&self, input: JournalInput) -> Result<JournalRow, JournalError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let next_seq = self
            .load_all()?
            .last()
            .map_or(1, |row| row.seq.saturating_add(1));
        let row = JournalRow {
            seq: next_seq,
            turn: input.turn,
            kind: input.kind,
            key: input.key,
            resolved: input.resolved,
            body: redact_text(&input.body),
        };
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{}", serde_json::to_string(&row)?)?;
        Ok(row)
    }

    fn load_all(&self) -> Result<Vec<JournalRow>, JournalError> {
        if !self.path.is_file() {
            return Ok(Vec::new());
        }
        let raw = std::fs::read_to_string(&self.path)?;
        let rows = raw
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .filter_map(|l| serde_json::from_str::<JournalRow>(l).ok())
            .collect();
        Ok(rows)
    }
}
