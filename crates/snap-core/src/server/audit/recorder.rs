//! 실시간 감사 기록 남기기. 단계·도구 호출·상태 변화를 감사 파일에 한 줄로 남긴다.
//! 줄 만들기(`line`)와 파일 쓰기(`store`)를 따로 두어 이 파일은 호출 순서와 단계 세기만 맡음.

use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use crate::server::audit::line::json_of;
use crate::server::audit::store::append_audit_line;
use crate::server::audit::types::AuditLine;
use crate::session::RecordRedactor;

/// 도구 호출을 나타내는 기록 종류 식별자.
pub const AUDIT_KIND_TOOL: &str = "tool";

/// 상태 변화를 나타내는 기록 종류 식별자.
pub const AUDIT_KIND_STATE: &str = "state";

/// 턴 실행 동안 감사 기록을 남기는 자리. 단계 번호가 부를 때마다 하나씩 늘어난다.
/// 기록 실패는 표시 경로를 막지 않으므로 삼키고 다음 단계로 감(의도된 동작, 05 관행 계승).
pub struct AuditRecorder {
    /// 감사 기록을 받을 작업 폴더.
    working_dir: PathBuf,

    /// 감사 기록에 씌울 세션 ID.
    session_id: String,

    /// 기록에 싣는 가리기.
    redactor: Arc<RecordRedactor>,

    /// 다음에 쓸 단계 번호.
    next_step: AtomicUsize,
}

impl AuditRecorder {
    /// 작업 폴더·세션 ID·가리기로 감사 기록 자리를 만듦. 첫 단계는 0.
    #[must_use]
    pub fn new(working_dir: &Path, session_id: &str, redactor: Arc<RecordRedactor>) -> Self {
        Self {
            working_dir: working_dir.to_path_buf(),
            session_id: session_id.to_owned(),
            redactor,
            next_step: AtomicUsize::new(0),
        }
    }

    /// 도구 쓰기와 실행 끝을 감사 파일에 한 줄로 남김.
    pub fn record_tool(&self, name: &str) {
        self.write(AuditLine {
            step: self.next_step(),
            kind: AUDIT_KIND_TOOL.to_owned(),
            tool: Some(name.to_owned()),
            state: None,
        });
    }

    /// 상태 변화를 감사 파일에 한 줄로 남김.
    pub fn record_state(&self, state: &str) {
        self.write(AuditLine {
            step: self.next_step(),
            kind: AUDIT_KIND_STATE.to_owned(),
            tool: None,
            state: Some(state.to_owned()),
        });
    }

    /// 다음 단계 번호를 하나 늘려 받음.
    fn next_step(&self) -> usize {
        self.next_step.fetch_add(1, Ordering::SeqCst)
    }

    /// 한 줄을 json으로 만들어 감사 파일에 덧붙임. 쓰기 실패는 삼킴.
    fn write(&self, line: AuditLine) {
        let _ = append_audit_line(
            &self.working_dir,
            &self.session_id,
            &self.redactor,
            &json_of(&line),
        );
    }
}
