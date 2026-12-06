//! 백그라운드 전환 실행. 조건 3종(예측·명시·지시)일 때만 백그라운드 등록으로 이어 붙임.
//! 자동 전환은 금지: 조건 3종 밖에서는 전환하지 않음.
//! 등록한 자식·트리 수명은 목록과 같은 잠금 한 곳이 함께 보유.
//! 등록 시 다음 점검 시각을 계산해 함께 넣고, 만료 시점에 넘겨 받은 세션만 등록함.
//! 만료 뒤에는 이미 살아 있는 자식만 그대로 두고 등록. 정지·재개 없음.

use serde_json::Value;

use crate::consts::background::BACKGROUND_KEY;
use crate::locale::run::RUN_COMMAND_BACKGROUND_MARK;
use crate::locale::run::RUN_COMMAND_EXPIRED;
use crate::locale::run::RUN_COMMAND_KILL_FAILED;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::background::BackgroundEntry;
use crate::tools::background::BackgroundRequest;
use crate::tools::background::tick::next_check_seconds;
use crate::tools::failure;
use crate::tools::spawn::Spawned;
use crate::tools::success;

/// `background` 인자 불리언. 값이 없거나 불리언이 아니면 거짓.
pub(super) fn background_flag(arguments: &Value) -> bool {
    arguments
        .get(BACKGROUND_KEY)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// 전환 판정 후 등록까지 한 곳에서 맡음.
///
/// 조건 3종 밖이면 전환하지 않고 없음. 조건 3종이면 만료 시점에 살아 있는 자식을
/// 그대로 살려 두고 등록. 등록 결과는 전환 표시 + 식별자(목록 인덱스) 한 줄.
pub(super) fn transition(
    context: &ToolContext<'_>,
    spawned: Option<Spawned>,
    has_expired: bool,
    is_cancelled: bool,
    request: &BackgroundRequest,
    command: &str,
) -> Option<ToolOutcome> {
    if is_cancelled || request.reason().is_none() {
        return None;
    }
    let spawned = spawned?;
    Some(register(context, spawned, has_expired, request, command))
}

/// 백그라운드 등록. 목록에 대기 상태·자식·트리 핸들·다음 점검 시각을 한 곳으로 모음.
/// 등록이 잠금 때문에 실패하면 트리를 끝내고 실패 결과를 만듦.
fn register(
    context: &ToolContext<'_>,
    spawned: Spawned,
    has_expired: bool,
    request: &BackgroundRequest,
    command: &str,
) -> ToolOutcome {
    let Some(reason) = request.reason() else {
        return failure(RUN_COMMAND_EXPIRED.to_owned());
    };
    let interval = context.config.agent.wake_interval_seconds;
    let registered_at = context.clock.now_seconds();
    let check_at = next_check_seconds(registered_at, interval);
    match context.background.register_with_session(
        BackgroundEntry::new(command.to_owned(), reason, check_at, 0),
        spawned,
    ) {
        Some(index) => {
            let state = if has_expired {
                RUN_COMMAND_EXPIRED
            } else {
                RUN_COMMAND_BACKGROUND_MARK
            };
            success(format!("{state}: {index}"))
        }
        None => failure(RUN_COMMAND_KILL_FAILED.to_owned()),
    }
}
