//! 스크립트 안 도구 호출 JS 브리지. `call` 함수 등록과 흐름 칸 호출 본문을 맡음.
//! 허용 목록 정본은 `allowlist`, 흐름 칸 정본은 `flow`가 맡음.

use rquickjs::Ctx;
use rquickjs::Function;
use rquickjs::Value;
use rquickjs::function::IntoJsFunc;
use rquickjs::function::ParamRequirement;
use rquickjs::function::Params;

use crate::locale::execute::EXECUTE_ENGINE_FAILED;
use crate::locale::execute::EXECUTE_TOOL_DENIED;
use crate::tools::execute::allowlist;
use crate::tools::execute::flow;
use crate::tools::execute::json;
use crate::tools::execute::types::ToolCall;
use crate::tools::failure;

/// 스크립트 안 도구 함수 하나를 등록함. 실패하면 없음.
pub(super) fn register_tool_call<'js>(ctx: &Ctx<'js>) -> Option<()> {
    let function = Function::new(ctx.clone(), BridgeCall).ok()?;
    ctx.globals()
        .set(allowlist::TOOL_CALL_FUNCTION_NAME, function)
        .ok()
}

/// 흐름 칸으로 허용 도구 호출을 부름. 흐름이 살아 있으면 호출 기록 칸에 남김.
fn dispatch<'js>(ctx: &Ctx<'js>, name: &str, arguments: &Value<'js>) -> String {
    let Some((registry, context)) = flow::read_slot() else {
        return failure(EXECUTE_ENGINE_FAILED.to_owned()).to_string();
    };
    let arguments = json::to_json(ctx, arguments).unwrap_or_default();
    let outcome =
        allowlist::call_tool(registry, context, ToolCall::new(name.to_owned(), arguments));
    let text = outcome.to_string();
    flow::record_call(name, &text);
    text
}

/// 흐름 칸을 쓰는 `call` 본문. 클로저가 빌린 값을 담지 않는 형식이라 JS 등록에 맞음.
struct BridgeCall;

impl<'js> IntoJsFunc<'js, (String, Value<'js>)> for BridgeCall {
    fn param_requirements() -> ParamRequirement {
        ParamRequirement::single().combine(ParamRequirement::optional())
    }

    fn call<'a>(&self, params: Params<'a, 'js>) -> rquickjs::Result<Value<'js>> {
        let ctx = params.ctx().clone();
        let Some(name) = params.arg(0) else {
            let text = failure(EXECUTE_TOOL_DENIED.to_owned()).to_string();
            return rquickjs::String::from_str(ctx.clone(), &text).map(Value::from);
        };
        let name = <String as rquickjs::FromJs<'js>>::from_js(&ctx, name)?;
        let arguments = params
            .arg(1)
            .unwrap_or_else(|| Value::new_null(ctx.clone()));
        let text = dispatch(&ctx, &name, &arguments);
        rquickjs::String::from_str(ctx, &text).map(Value::from)
    }
}
