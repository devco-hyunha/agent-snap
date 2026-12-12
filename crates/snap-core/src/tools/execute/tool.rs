//! `execute` 도구. JavaScript 스크립트로 읽기 전용 도구를 조합해 호출함.
//!
//! 1차는 읽기 전용 4종만 허용하므로 쓰기를 하지 않는 도구.
//! 스크립트가 도구를 부를 때 쓰는 읽기 전용 등록 목록을 도구 안에 담아 받음.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::SCRIPT_KEY;
use crate::locale::execute::EXECUTE_EMPTY_SCRIPT;
use crate::locale::execute::EXECUTE_SCHEMA_SCRIPT;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::ToolRegistry;
use crate::tools::execute::call_log::CallLog;
use crate::tools::execute::engine;
use crate::tools::execute::limits::ScriptLimits;
use crate::tools::failure;
use crate::tools::success;

/// `execute` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
///
/// 스크립트 안 도구 함수가 부르는 읽기 전용 등록 목록을 함께 담음.
pub struct ExecuteScript {
    /// 스크립트가 호출할 읽기 전용 등록 목록.
    registry: ToolRegistry,

    /// 스크립트 안 도구 호출 기록. 요청 기록에 남기는 줄을 여기서 만듦.
    log: CallLog,
}

impl ExecuteScript {
    /// 읽기 전용 등록 목록으로 도구를 만듦. 호출 기록은 빈 상태로 시작.
    pub const fn new(registry: ToolRegistry) -> Self {
        Self {
            registry,
            log: CallLog::new(),
        }
    }

    /// 이 도구가 쌓은 호출 기록 줄을 읽음. `[execute][i/total]` 형식.
    pub fn call_lines(&self) -> Vec<String> {
        self.log.take_lines()
    }

    /// 실행 한도를 설정값과 상수에서 채움. 0·음수는 설정 검증이 이미 거부함.
    fn limits(&self, context: &ToolContext<'_>) -> ScriptLimits {
        ScriptLimits::from_timeout(context.config.agent.script_timeout_seconds)
    }
}

#[async_trait::async_trait]
impl Tool for ExecuteScript {
    fn name(&self) -> &str {
        "execute"
    }

    fn description(&self) -> &str {
        "JavaScript로 읽기 전용 도구를 조합해 호출함. 컨텍스트에는 스크립트 최종 값 한 줄만 올림"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "script": {"type": "string", "description": EXECUTE_SCHEMA_SCRIPT},
            },
            "required": ["script"],
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(source) = arguments
            .get(SCRIPT_KEY)
            .and_then(Value::as_str)
            .map(str::trim)
        else {
            return failure(EXECUTE_EMPTY_SCRIPT.to_owned());
        };
        if source.is_empty() {
            return failure(EXECUTE_EMPTY_SCRIPT.to_owned());
        }
        self.log.clear();
        let limits = self.limits(context);
        let (outcome, calls) = engine::run_script(&self.registry, context, limits, source);
        self.log.append(&calls);
        match outcome {
            engine::ScriptOutcome::Done { summary } => success(summary),
            engine::ScriptOutcome::Stopped { reason } => failure(reason),
        }
    }
}
