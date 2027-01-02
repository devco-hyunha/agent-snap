//! 세션 저널 레코드 및 오류 타입 정의.

use std::io;

use serde::Deserialize;
use serde::Serialize;

use crate::locale::session::IO_FAILED;
use crate::locale::session::JSON_FAILED;

/// 저널 이벤트 분류.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JournalKind {
    /// 사용자 요청 문장.
    Prompt,

    /// 확정된 의사결정·승인 결과.
    Decision,

    /// 파일 수정·생성 기록.
    Edit,

    /// 도구 실행 오류 기록.
    ToolError,

    /// 색인·참조 출처 기록.
    Index,
}

/// 저널에 기록된 단일 행.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalRow {
    /// 1부터 단조 증가하는 행 순번.
    pub seq: u64,

    /// 기록 시점 턴 번호.
    pub turn: u32,

    /// 이벤트 종류.
    pub kind: JournalKind,

    /// 오류 해소 판별 키 또는 수정 파일 경로.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// 같은 키의 이후 성공으로 해소됐는지 여부.
    #[serde(default)]
    pub resolved: bool,

    /// 비밀 가림이 적용된 원문 본문.
    pub body: String,
}

/// 저널에 추가할 입력 묶음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalInput {
    /// 기록 시점 턴 번호.
    pub turn: u32,

    /// 이벤트 종류.
    pub kind: JournalKind,

    /// 오류 해소 키 또는 파일 경로(선택).
    pub key: Option<String>,

    /// 해소 이벤트 여부.
    pub resolved: bool,

    /// 원문 본문(저장 시 가림 적용).
    pub body: String,
}

/// 저널 저장·조회 실패 이유.
#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    /// 파일 입출력 실패.
    #[error("{IO_FAILED}")]
    Io(#[from] io::Error),

    /// JSON 직렬화 실패.
    #[error("{JSON_FAILED}")]
    Json(#[from] serde_json::Error),
}
