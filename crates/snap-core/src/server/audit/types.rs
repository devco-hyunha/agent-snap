//! 실시간 감사 기록 한 줄 데이터. 단계·도구 호출·상태 변화를 한 줄로 싣는 모양만 담음.

use serde::Deserialize;
use serde::Serialize;

use crate::locale::monitor::AUDIT_WRITE_FAILED;

/// 감사 기록 쓰기 실패. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    /// 감사 기록을 파일에 남기지 못함.
    #[error("{AUDIT_WRITE_FAILED}")]
    WriteFailed,
}

/// 감사 기록 한 줄. 세션 폴더 아래 감사 파일에 한 줄로 덧붙임.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditLine {
    /// 기록한 단계 번호(0부터). 도구 왕복과 상태 변화가 같은 번호로 이어진다.
    pub step: usize,

    /// 기록 종류 식별자(`tool`·`state`).
    pub kind: String,

    /// 도구 이름. 도구 호출 기록만 싣고 그 밖은 없음.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,

    /// 상태 변화 이름. 상태 변화 기록만 싣고 그 밖은 없음.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}
