//! 파일 조회 데이터 타입. 요청 쿼리와 응답 본문의 모양만 담고 로직은 두지 않음.

use serde::Deserialize;
use serde::Serialize;

/// 파일 조회 요청 쿼리. 프로젝트 폴더 아래 상대 경로와 재귀 여부를 받음.
#[derive(Debug, Deserialize)]
pub struct FilesQuery {
    /// 조회할 상대 경로. 비어 있으면 프로젝트 루트.
    #[serde(default)]
    pub path: String,

    /// 프로젝트 하위 폴더까지 파일 경로를 재귀 수집할지 여부.
    #[serde(default)]
    pub recursive: bool,
}

/// 파일 목록 한 항목. 이름과 폴더 여부만 싣음.
#[derive(Debug, Clone, Serialize)]
pub struct FileEntryView {
    /// 항목 이름.
    pub name: String,

    /// 폴더 여부.
    pub is_dir: bool,
}

/// 파일 조회 응답 본문. 폴더면 항목 목록, 파일이면 내용을 싣음.
#[derive(Debug, Clone, Serialize)]
pub struct FilesResponseBody {
    /// 조회한 상대 경로.
    pub path: String,

    /// 폴더일 때의 항목 목록. 파일이면 비어 있음.
    pub entries: Vec<FileEntryView>,

    /// 파일일 때의 내용. 상한을 넘으면 잘라낸 뒤 싣음.
    pub content: Option<String>,

    /// 내용이 상한을 넘겨 잘라냈는지.
    pub truncated: bool,
}

/// 파일 라우트 처리 결과. 상태 코드와 응답 본문만 담음.
pub struct FilesRouteOutcome {
    /// 응답 상태 코드.
    pub status: u16,

    /// 응답 본문. 거부이면 없음.
    pub body: Option<FilesResponseBody>,
}
