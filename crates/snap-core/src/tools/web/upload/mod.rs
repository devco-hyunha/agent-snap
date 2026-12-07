//! 웹 쓰기 업로드 동작 선언과 재수출. 도구 파일은 이 재수출로만 부름.
mod boundary;
mod bridge;
mod send;

use crate::locale::web::WEB_UPLOAD_FAILED;
use crate::tools::ToolOutcome;
use crate::tools::failure;

/// 업로드 실패 결과 한곳 정본. 런타임 만들기 실패도 이 결과를 씀.
pub(super) fn failed() -> ToolOutcome {
    failure(WEB_UPLOAD_FAILED.to_owned())
}

pub(super) use boundary::guarded_upload_path;
pub(super) use bridge::blocking_upload;
