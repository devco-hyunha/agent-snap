//! 업로드 요청 전송. 주소를 열어 파일 본문을 보내고 상태를 확인함.
//! 시간 상한은 웹 읽기와 같은 값(120초)을 쓴다.

use std::time::Duration;

use reqwest::Client;
use reqwest::Method;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::consts::web::WEB_UPLOAD_TIMEOUT_SECONDS;
use crate::locale::web::WEB_UPLOAD_DONE;
use crate::locale::web::WEB_UPLOAD_FAILED;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::success;

/// 요청 전체 시간 한도.
fn request_wait() -> Duration {
    Duration::from_secs_f64(WEB_UPLOAD_TIMEOUT_SECONDS)
}

/// 파일 본문 바이트를 주소에 보내고 성공 결과를 만듦.
/// 실패·취소·시간 초과는 거부 결과를 냄.
pub(super) async fn send(
    url: &str,
    body: Vec<u8>,
    cancel: &CancellationToken,
) -> Result<ToolOutcome, ToolOutcome> {
    let client = Client::new();
    let sent = tokio::select! {
        () = cancel.cancelled() => return Err(failure(WEB_UPLOAD_FAILED.to_owned())),
        sent = timeout(request_wait(), client.request(Method::POST, url).body(body).send()) => sent,
    };
    let response = match sent {
        Ok(Ok(response)) => response,
        Ok(Err(_)) | Err(_) => return Err(failure(WEB_UPLOAD_FAILED.to_owned())),
    };
    if response.status().is_success() {
        Ok(success(WEB_UPLOAD_DONE.to_owned()))
    } else {
        Err(failure(WEB_UPLOAD_FAILED.to_owned()))
    }
}
