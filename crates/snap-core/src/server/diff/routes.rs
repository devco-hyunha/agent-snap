//! diff·코멘트 라우트. 토큰 인증 뒤 워킹 트리 diff를 돌려주고 인라인 코멘트를 등록·조회함.

use std::path::Path;

use crate::consts::server::COMMENTS_BODY_FAILED_STATUS;
use crate::consts::server::DIFF_AUTH_STATUS;
use crate::locale::server::DIFF_COMMENT_QUEUE_PREFIX;
use crate::server::diff::board::CommentBoard;
use crate::server::diff::collect::collect_diffs;
use crate::server::diff::types::CommentRequest;
use crate::server::diff::types::CommentView;
use crate::server::diff::types::CommentsResponseBody;
use crate::server::diff::types::DiffResponseBody;
pub use crate::server::diff::types::DiffRouteBody;
pub use crate::server::diff::types::DiffRouteOutcome;
use crate::server::session::guard::check_token;
use crate::server::session::queue_board::QueueBoard;
use crate::server::session::types::RouterContext;

/// diff 조회 라우트. 토큰 인증 뒤 워킹 트리 변경을 파일별 diff로 돌려줌.
pub fn diff_route(
    context: &RouterContext,
    header_value: Option<&str>,
    project_dir: &Path,
) -> DiffRouteOutcome {
    if check_token(header_value, &context.token).is_err() {
        return DiffRouteOutcome {
            status: DIFF_AUTH_STATUS,
            body: None,
        };
    }
    DiffRouteOutcome {
        status: 200,
        body: Some(DiffRouteBody::Diff(DiffResponseBody {
            files: collect_diffs(project_dir),
        })),
    }
}

/// 코멘트 조회 라우트. 토큰 인증 뒤 지정한 세션의 코멘트를 돌려줌.
pub fn comments_route(
    context: &RouterContext,
    header_value: Option<&str>,
    board: &CommentBoard,
    session_id: &str,
) -> DiffRouteOutcome {
    if check_token(header_value, &context.token).is_err() {
        return DiffRouteOutcome {
            status: DIFF_AUTH_STATUS,
            body: None,
        };
    }
    DiffRouteOutcome {
        status: 200,
        body: Some(DiffRouteBody::Comments(CommentsResponseBody {
            comments: board.list_of(session_id),
        })),
    }
}

/// 코멘트 등록 라우트. 토큰 인증과 본문 검사 뒤 보관소에 쌓고 세션 큐에 주입한 뒤
/// 응답 상태 코드를 돌려줌. 큐 주입은 최대 노력이며 큐가 가득 차도 등록은 성공으로 답함.
pub fn comments_post_route(
    context: &RouterContext,
    header_value: Option<&str>,
    board: &CommentBoard,
    queues: &QueueBoard,
    queue_depth: usize,
    body: &str,
) -> u16 {
    if check_token(header_value, &context.token).is_err() {
        return DIFF_AUTH_STATUS;
    }
    let Ok(request) = serde_json::from_str::<CommentRequest>(body) else {
        return COMMENTS_BODY_FAILED_STATUS;
    };
    if request.session_id.trim().is_empty()
        || request.file.trim().is_empty()
        || request.text.trim().is_empty()
    {
        return COMMENTS_BODY_FAILED_STATUS;
    }
    // 큐 주입 메시지는 이동 전에 만들어 둠. 큐 주입은 최대 노력이므로 실패해도 등록은 성공.
    let message = format!(
        "{DIFF_COMMENT_QUEUE_PREFIX} {}:{}: {}",
        request.file, request.line, request.text
    );
    let session_id = request.session_id;
    board.add(CommentView {
        session_id: session_id.clone(),
        file: request.file,
        line: request.line,
        text: request.text,
    });
    let _ = queues.push(&session_id, &message, queue_depth);
    200
}
