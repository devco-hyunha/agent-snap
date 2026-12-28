//! `run` 서브명령 인자 파싱. 과제 원문과 선택 모델 이름·검증 명령·자동 승인 플래그만 뽑고 변형 없이 보존.

/// `run` 뒤 인자 파싱 결과. 과제 원문과 선택 모델 이름·검증 명령 원문·자동 승인 여부만 담음.
pub struct RunArgs {
    /// 사용자 과제 원문. 변형 없이 보존.
    pub task: String,

    /// `--model` 뒤 모델 이름 원문. 없으면 없음.
    pub model: Option<String>,

    /// `--verify` 뒤 명령 원문. 없으면 없음.
    pub verify: Option<String>,

    /// `--auto-approve` 플래그 여부. 기본 거짓.
    pub auto_approve: bool,

    /// `--plan` 플래그 여부. 참이면 계획 모드로 실행함.
    pub plan: bool,
}

/// 모델 이름 플래그. 원문 보존은 파싱이 아니라 값 전달이 맡음.
pub const MODEL_FLAG: &str = "--model";

/// 검증 명령 플래그 이름. 원문 보존은 파싱이 아니라 값 전달이 맡음.
pub const VERIFY_FLAG: &str = "--verify";

/// 자동 승인 플래그 이름. 값 없는 참/거짓 플래그.
pub const AUTO_APPROVE_FLAG: &str = "--auto-approve";

/// 계획 모드 플래그 이름. 값 없는 참/거짓 플래그.
pub const PLAN_FLAG: &str = "--plan";

/// `run` 서브명령과 과제 원문, 선택 `--model`·`--verify`·`--auto-approve`·`--plan`을 뽑음. 형식이 맞지 않으면 없음.
pub fn parse_run_args(args: &[String]) -> Option<RunArgs> {
    let mut rest = args.iter();
    if rest.next()?.as_str() != "run" {
        return None;
    }
    let mut task: Option<String> = None;
    let mut model: Option<String> = None;
    let mut verify: Option<String> = None;
    let mut auto_approve = false;
    let mut plan = false;
    let mut index = rest.peekable();
    while let Some(item) = index.next() {
        if item == MODEL_FLAG {
            // `--model` 뒤 값이 없으면 형식 불일치.
            model = Some(index.next()?.clone());
            continue;
        }
        if item == VERIFY_FLAG {
            // `--verify` 뒤 값이 없으면 형식 불일치.
            verify = Some(index.next()?.clone());
            continue;
        }
        if item == AUTO_APPROVE_FLAG {
            auto_approve = true;
            continue;
        }
        if item == PLAN_FLAG {
            plan = true;
            continue;
        }
        // 과제 원문은 첫 번째 남은 인자 하나. 뒤 인자는 이미 플래그 값으로 썼으므로 거부.
        if task.is_some() || item.starts_with('-') {
            return None;
        }
        task = Some(item.clone());
    }
    Some(RunArgs {
        task: task?,
        model,
        verify,
        auto_approve,
        plan,
    })
}
