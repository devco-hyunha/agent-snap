//! 업로드 실행 브리지. 도구 실행은 동기 계약이라 보내기를 워커 스레드로 넘긴다.
//!
//! 루프는 비동기 컨텍스트에서 도구를 부를 수 있고, 런타임 안에서는 `block_on`을 쓸 수 없다.
//! 그래서 새 스레드에서 런타임 하나를 만들어 보내기를 돌리고 결과를 기다린다.

use std::sync::mpsc;

use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::web::upload::send;

/// 업로드를 워커 스레드로 넘기는 요청 묶음. 주소·본문·취소 신호를 함께 실음.
struct UploadJob {
    url: String,
    body: Vec<u8>,
    cancel: tokio_util::sync::CancellationToken,
}

/// 새 스레드 런타임 하나로 업로드 보내기를 돌리고 결과를 돌려줌.
/// 스레드 시작 실패·결과 회수는 업로드 실패 결과로 받는다.
pub fn blocking_upload(context: &ToolContext<'_>, url: &str, body: Vec<u8>) -> ToolOutcome {
    let job = UploadJob {
        url: url.to_owned(),
        body,
        cancel: context.cancel.clone(),
    };
    let (sender, receiver) = mpsc::channel();
    let Ok(_handle) = std::thread::Builder::new().spawn(move || run_job(job, sender)) else {
        return super::failed();
    };
    receiver.recv().unwrap_or_else(|_| super::failed())
}

/// 워커 스레드 안쪽 동작. 런타임 하나를 만들어 보내기를 돌리고 결과를 되돌림.
fn run_job(job: UploadJob, sender: mpsc::Sender<ToolOutcome>) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        let _ = sender.send(super::failed());
        return;
    };
    let outcome = runtime
        .block_on(send::send(&job.url, job.body, &job.cancel))
        .unwrap_or_else(|outcome| outcome);
    let _ = sender.send(outcome);
}
