//! `ask_user` 도구. 확인 규칙이 걸린 지점의 질문을 만들어 묻고, 배치에서는 기록하고 대기.
//! 쓰기·실행 도구가 아니므로 계획 모드에서도 통과함(읽기·검색 성질).

use serde_json::Value;
use serde_json::json;

use crate::consts::ask_user::ASK_USER_TOOL_NAME;
use crate::consts::ask_user::QUESTION_KEY;
use crate::locale::ask_user::ASK_USER_BATCH_WAIT;
use crate::locale::ask_user::ASK_USER_SCHEMA_QUESTION;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::success;
use crate::tools::support::texts::missing_argument_failure;

/// `ask_user` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct AskUser;

#[async_trait::async_trait]
impl Tool for AskUser {
    fn name(&self) -> &str {
        ASK_USER_TOOL_NAME
    }

    fn description(&self) -> &str {
        "확인 규칙이 걸린 동작을 사용자에게 물어봄. 배치에서는 질문을 기록하고 대기함"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "question": {"type": "string", "description": ASK_USER_SCHEMA_QUESTION},
            },
            "required": ["question"],
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(question) = read_question(arguments) else {
            return missing_argument_failure(QUESTION_KEY);
        };
        // 배치(비대화형) 판정: 비동기 승인자가 없으면 질문 기록 후 대기. 임의 진행 없음.
        let Some(approver) = context.async_approver else {
            context.record_question(question.clone());
            return failure(ASK_USER_BATCH_WAIT.to_owned());
        };
        // 대화형: 승인 보드(question 카드)에 등록해 사용자 회신을 기다림.
        match approver.ask_question(&question).await {
            Some(reply) => success(reply),
            None => failure(ASK_USER_BATCH_WAIT.to_owned()),
        }
    }
}

/// 질문 문구 인자 읽기. 없거나 빈 값이면 없음.
fn read_question(arguments: &Value) -> Option<String> {
    arguments
        .get(QUESTION_KEY)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|question| !question.is_empty())
        .map(str::to_owned)
}
