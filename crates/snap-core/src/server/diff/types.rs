//! 변경사항 diff 데이터 타입. 응답 본문과 코멘트의 모양만 담고 로직은 두지 않음.

use serde::Deserialize;
use serde::Serialize;

/// diff 한 줄의 종류. 문맥 줄과 삭제 줄, 추가 줄만 둔다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffLineKind {
    /// 바뀌지 않은 문맥 줄.
    Context,

    /// 예전에서 삭제된 줄.
    Deleted,

    /// 예전에서 추가된 줄.
    Added,
}

/// diff 한 줄. 본문의 이전·이후 줄 번호와 함께 싣는다.
#[derive(Debug, Clone, Serialize)]
pub struct DiffLineView {
    /// 줄 종류.
    pub kind: DiffLineKind,

    /// 이전 쪽 줄 번호. 대응 줄이 없으면 없음.
    pub old_number: Option<usize>,

    /// 이후 쪽 줄 번호. 대응 줄이 없으면 없음.
    pub new_number: Option<usize>,

    /// 줄 본문.
    pub text: String,
}

/// hunk 하나분 diff 줄 묶음.
#[derive(Debug, Clone, Serialize)]
pub struct DiffHunkView {
    /// hunk 머리. `@@ -a,b +c,d @@` 서식.
    pub header: String,

    /// hunk에 든 줄들.
    pub lines: Vec<DiffLineView>,
}

/// 파일 하나의 diff. hunk 묶음이다.
#[derive(Debug, Clone, Serialize)]
pub struct DiffFileView {
    /// 프로젝트 기준 상대 파일 경로.
    pub path: String,

    /// 파일의 hunk들.
    pub hunks: Vec<DiffHunkView>,
}

/// diff 조회 응답 본문.
#[derive(Debug, Clone, Serialize)]
pub struct DiffResponseBody {
    /// 파일별 diff.
    pub files: Vec<DiffFileView>,
}

/// 코멘트 조회 요청 쿼리. 세션 ID를 쿼리로 받음.
#[derive(Debug, Deserialize)]
pub struct SessionQuery {
    /// 조회할 세션 ID.
    pub session_id: String,
}

/// 인라인 코멘트 등록 요청.
#[derive(Debug, Deserialize)]
pub struct CommentRequest {
    /// 대상 세션 ID.
    pub session_id: String,

    /// 대상 파일 경로.
    pub file: String,

    /// 이후 쪽 줄 번호.
    pub line: u32,

    /// 코멘트 본문.
    pub text: String,
}

/// 등록 된 인라인 코멘트 한 건.
#[derive(Debug, Clone, Serialize)]
pub struct CommentView {
    /// 소속 세션 ID.
    pub session_id: String,

    /// 대상 파일 경로.
    pub file: String,

    /// 이후 쪽 줄 번호.
    pub line: u32,

    /// 코멘트 본문.
    pub text: String,
}

/// 코멘트 조회 응답 본문.
#[derive(Debug, Clone, Serialize)]
pub struct CommentsResponseBody {
    /// 세션의 코멘트들.
    pub comments: Vec<CommentView>,
}
