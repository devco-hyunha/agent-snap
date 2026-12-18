//! 세션 로그 이벤트 기록. 감지·교정 이벤트를 세션 파일(jsonl)에 한 줄로 덧붙임.
//! 세션 저장과 다른 책임이라 교정 모듈에 두고, 이벤트 행은 `log_types.rs`가 담음.

use std::io;
use std::path::PathBuf;

use crate::consts::monitor::CORRECTION_MEASURED_MAX_CHARS;
use crate::locale::session::IO_FAILED;
use crate::locale::session::JSON_FAILED;
use crate::monitor::correct::log_types::CorrectionOutcome;
use crate::monitor::correct::log_types::SessionEventLine;
use crate::monitor::correct::log_types::category_key;
use crate::monitor::correct::log_types::mode_key;
use crate::monitor::correct::mode::CorrectionMode;
use crate::monitor::detect::DetectionHit;
use crate::session::redact::RecordRedactor;

/// 감지 이벤트 종류 식별자. 로그 값으로 쓰는 고정 문자열(사람 문구가 아님).
pub const EVENT_KIND_DETECT: &str = "detect";

/// 교정 이벤트 종류 식별자. 로그 값으로 쓰는 고정 문자열(사람 문구가 아님).
pub const EVENT_KIND_CORRECT: &str = "correct";

/// 세션 이벤트 기록기. 경로·모드·가리기를 들고 감지·교정 이벤트를 세션 파일에 덧붙임.
#[derive(Debug, Clone)]
pub struct SessionEventLog {
    /// 세션 로그 파일 경로. 04 세션 파일과 이어진 경로에 이벤트를 덧붙인다.
    path: PathBuf,

    /// 이벤트에 싣는 교정 동작 모드.
    mode: CorrectionMode,

    /// 기록에 싣는 가리기. 비밀 없는 기본 가리기로 받는다(04 관행).
    redactor: RecordRedactor,
}

impl SessionEventLog {
    /// 경로·모드·가리기로 기록기를 만듦.
    #[must_use]
    pub fn new(path: PathBuf, mode: CorrectionMode, redactor: RecordRedactor) -> Self {
        Self {
            path,
            mode,
            redactor,
        }
    }

    /// 이 기록기의 모드. 모드 확인에 씀.
    #[must_use]
    pub const fn mode(&self) -> CorrectionMode {
        self.mode
    }

    /// 감지 이벤트를 세션 로그에 한 줄로 남김.
    pub fn record_detection(&self, hit: &DetectionHit) -> Result<(), SessionLogError> {
        let line = SessionEventLine {
            kind: EVENT_KIND_DETECT.to_owned(),
            category: category_key(hit.category).to_owned(),
            rule: hit.rule.clone(),
            measured: hit.measured.as_deref().map(clip_measured),
            evidence: hit.evidence.clone(),
            mode: mode_key(self.mode).to_owned(),
            attempt: None,
            limit_exceeded: false,
        };
        self.append(&line)
    }

    /// 교정 이벤트를 세션 로그에 한 줄로 남김.
    /// 상한 초과이면 시도 회차 없이 초과 표시만 싣고, 사용자에게 알릴 문구는 오류 문구가 맡음.
    pub fn record_correction(
        &self,
        hit: &DetectionHit,
        outcome: CorrectionOutcome,
    ) -> Result<(), SessionLogError> {
        let (attempt, limit_exceeded) = match outcome {
            CorrectionOutcome::Applied(attempt) => (Some(attempt), false),
            CorrectionOutcome::LimitExceeded => (None, true),
        };
        let line = SessionEventLine {
            kind: EVENT_KIND_CORRECT.to_owned(),
            category: category_key(hit.category).to_owned(),
            rule: hit.rule.clone(),
            measured: hit.measured.as_deref().map(clip_measured),
            evidence: hit.evidence.clone(),
            mode: mode_key(self.mode).to_owned(),
            attempt,
            limit_exceeded,
        };
        self.append(&line)
    }

    /// 이벤트를 json 한 줄로 만들어 세션 파일 끝에 덧붙임. 폴더가 없으면 함께 만듦.
    fn append(&self, line: &SessionEventLine) -> Result<(), SessionLogError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string(line)?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        use std::io::Write;
        writeln!(file, "{}", self.redactor.redact(&text))?;
        Ok(())
    }
}

/// 근거 값을 상한 이내로 잘라 싣음.
fn clip_measured(value: &str) -> String {
    value.chars().take(CORRECTION_MEASURED_MAX_CHARS).collect()
}

/// 세션 로그 쓰기 실패. 값 대신 이유를 세션 문구로 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum SessionLogError {
    /// 로그 파일을 읽거나 쓰지 못함.
    #[error("{IO_FAILED}")]
    Io {
        /// 파일 동작 실패 원인.
        #[from]
        source: io::Error,
    },

    /// 로그 이벤트를 json로 바꾸지 못함.
    #[error("{JSON_FAILED}")]
    Json(#[from] serde_json::Error),
}
