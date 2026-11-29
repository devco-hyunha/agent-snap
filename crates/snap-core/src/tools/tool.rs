//! `Tool` 트레이트 선언 자리. 이름·설명·인자 스키마·실행을 한 트레이트에 담음.

use serde_json::Value;

use crate::tools::context::ToolContext;
use crate::tools::result::ToolOutcome;

/// 도구 하나가 지켜야 할 계약. 도구 구현 하나당 파일 하나 규칙을 따른다.
///
/// 등록 목록이 찾는 키는 `name`이 돌려주는 이름.
pub trait Tool {
    /// 화면 표시용 도구 이름. 등록 목록 조회 키.
    fn name(&self) -> &str;

    /// 모델이 도구를 고르는 데 쓰는 한 줄 설명.
    fn description(&self) -> &str;

    /// 인자 JSON 스키마. 모델에 보내는 도구 인자 정의 원본.
    fn schema(&self) -> Value;

    /// 쓰기·실행을 하는 도구인지 표시. 승인 대상 판별에 씀.
    fn executes_writes(&self) -> bool;

    /// 인자 JSON을 받아 도구 결과를 돌려줌. 실행 전 승인 확인은 03-2 루프 몫.
    fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome;
}
