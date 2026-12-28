//! `chat` 서브명령 인자 파싱. 선택 모델 이름·이어 갈 세션 ID·자동 승인 플래그를 뽑고 변형 없이 보존.

use snap_core::consts::interactive::CHAT_SUBCOMMAND;

/// `chat` 뒤 인자 파싱 결과. 선택 모델 이름·세션 ID·자동 승인 여부를 담음.
pub struct ChatArgs {
    /// `--model` 뒤 모델 이름 원문. 없으면 없음.
    pub model: Option<String>,

    /// `--resume` 뒤 이어 갈 세션 ID 원문. 없으면 새 세션 생성.
    pub resume: Option<String>,

    /// `--auto-approve` 플래그 여부. 기본 거짓.
    pub auto_approve: bool,
}

/// 모델 이름 플래그. 원문 보존은 파싱이 아니라 값 전달이 맡음.
pub const MODEL_FLAG: &str = "--model";

/// 세션 이어 가기 플래그. 지정한 세션 ID로 이전 대화를 불러옴.
pub const RESUME_FLAG: &str = "--resume";

/// 자동 승인 플래그 이름. 값 없는 참/거짓 플래그.
pub const AUTO_APPROVE_FLAG: &str = "--auto-approve";

/// `chat` 서브명령과 선택 `--model`·`--resume`·`--auto-approve`를 뽑음. 형식이 맞지 않으면 없음.
pub fn parse_chat_args(args: &[String]) -> Option<ChatArgs> {
    let mut rest = args.iter();
    if rest.next()?.as_str() != CHAT_SUBCOMMAND {
        return None;
    }
    let mut model: Option<String> = None;
    let mut resume: Option<String> = None;
    let mut auto_approve = false;
    let mut index = rest.peekable();
    while let Some(item) = index.next() {
        if item == MODEL_FLAG {
            model = Some(index.next()?.clone());
            continue;
        }
        if item == RESUME_FLAG {
            resume = Some(index.next()?.clone());
            continue;
        }
        if item == AUTO_APPROVE_FLAG {
            auto_approve = true;
            continue;
        }
        // 나머지 인자는 거부(여분 인자 없음).
        return None;
    }
    Some(ChatArgs {
        model,
        resume,
        auto_approve,
    })
}
