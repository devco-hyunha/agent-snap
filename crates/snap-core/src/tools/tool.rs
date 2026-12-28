//! `Tool` 트레이트. 이름·설명·스키마·실행 계약.

use serde_json::Value;

use crate::tools::context::ToolContext;
use crate::tools::result::ToolOutcome;

/// 도구 하나가 지켜야 할 계약(구현 하나당 파일 하나, 등록 목록 조회 키는 `name`).
/// `Send + Sync` 초계는 등록 목록을 워커 스레드로 넘길 때 옮기기 위한 요구. `#[async_trait]`가 `execute`를 `Send` future로 만들어 동적 호출(`Box<dyn Tool>`)을 열게 함.
#[async_trait::async_trait]
pub trait Tool: Send + Sync {
    /// 화면 표시용 도구 이름. 등록 목록 조회 키.
    fn name(&self) -> &str;

    /// 모델이 도구를 고르는 데 쓰는 한 줄 설명.
    fn description(&self) -> &str;

    /// 인자 JSON 스키마. 모델에 보내는 정의 원본.
    fn schema(&self) -> Value;

    /// 쓰기·실행을 하는 도구인지. 승인 대상 판별.
    fn executes_writes(&self) -> bool;

    /// 규칙 테이블에 의해 명시적으로 거부(`Deny`)된 도구인지. 참이면 승인 창·훅 없이 즉시 거부함.
    fn is_denied(&self) -> bool {
        false
    }

    /// 실행 직전 그림자 체크포인트를 기록할지 여부. 기본은 쓰기 도구와 같고, 복원 도구 자신은 거짓.
    fn records_checkpoint(&self) -> bool {
        self.executes_writes()
    }

    /// 인자 JSON을 받아 도구 결과를 돌림. 승인 확인은 `tools::approval`.
    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome;

    /// 트레이트 객체를 자기 자신의 구체 형식으로 되돌리는 창구.
    /// `execute`의 호출 기록처럼 등록 목록이 구체 형식을 알아야 하는 곳에서만 씀.
    fn as_any(&self) -> &dyn std::any::Any;
}
