//! 파일 쓰기·CRUD·전역 검색 요청·응답 타입 정의.

use serde::Deserialize;
use serde::Serialize;

/// 파일 내용 저장 요청.
#[derive(Debug, Deserialize)]
pub struct FileWriteRequest {
    /// 작업 폴더 기준 상대 경로.
    pub path: String,

    /// 저장할 UTF-8 파일 본문.
    pub content: String,

    /// 외부 변경 충돌 감지용 기대 수정 시각(UNIX 밀리초, 선택).
    #[serde(default)]
    pub expected_mtime_ms: Option<u64>,
}

/// 파일 저장 결과 응답.
#[derive(Debug, Serialize)]
pub struct FileWriteResponse {
    /// 저장된 상대 경로.
    pub path: String,

    /// 저장 후 파일 수정 시각(UNIX 밀리초).
    pub mtime_ms: u64,
}

/// 파일 또는 폴더 생성 요청.
#[derive(Debug, Deserialize)]
pub struct FileCreateRequest {
    /// 생성할 상대 경로.
    pub path: String,

    /// 디렉터리 생성 여부(`true`면 폴더, `false`면 빈 파일).
    #[serde(default)]
    pub is_dir: bool,
}

/// 파일·폴더 이름 변경 요청.
#[derive(Debug, Deserialize)]
pub struct FileRenameRequest {
    /// 기존 상대 경로.
    pub from: String,

    /// 새 상대 경로.
    pub to: String,
}

/// 전역 텍스트 검색 결과 한 건.
#[derive(Debug, Serialize)]
pub struct FileSearchMatch {
    /// 작업 폴더 기준 상대 경로.
    pub path: String,

    /// 1-based 줄 번호.
    pub line: usize,

    /// 매치된 줄 발췌 문자열.
    pub text: String,
}

/// 전역 텍스트 검색 응답.
#[derive(Debug, Serialize)]
pub struct FileSearchResponse {
    /// 검색 매치 목록.
    pub matches: Vec<FileSearchMatch>,

    /// 상한 도달로 잘렸는지 여부.
    pub truncated: bool,
}

/// 파일 삭제 경로 쿼리 파라미터.
#[derive(Debug, Deserialize)]
pub struct FilePathQuery {
    /// 삭제할 상대 경로.
    pub path: String,
}

/// 전역 검색 쿼리 파라미터.
#[derive(Debug, Deserialize)]
pub struct FileSearchQuery {
    /// 검색어.
    pub q: String,

    /// 대소문자 구분 여부.
    #[serde(default)]
    pub case_sensitive: bool,
}

/// 파일 쓰기·CRUD 오류 구분.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileOpError {
    /// 경계 이탈 또는 차단 대상(`.env`·`.git` 등).
    Forbidden,

    /// 대상 파일이 없음.
    NotFound,

    /// `expected_mtime_ms` 불일치 충돌.
    Conflict,

    /// 기타 입출력 실패.
    IoFailed,
}
