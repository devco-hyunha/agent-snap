//! 슬래시 커맨드 해석 데이터 타입. 종류·인자·판정 결과만 담음.

/// 해석된 슬래시 커맨드 하나. 종류와 남은 인자만 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlashCommand {
    /// 커맨드 종류.
    pub kind: CommandKind,

    /// 커맨드 뒤 남은 인자 원문. 앞뒤 공백을 정리한 값. 없으면 빈 문자열.
    pub argument: String,
}

/// 슬래시 커맨드 종류. 인식하는 이름마다 하나씩 둠.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    /// `/models` — 모델 목록 표시.
    Models,

    /// `/sessions` — 세션 목록 표시.
    Sessions,

    /// `/session <id>` — 세션 전환.
    Session,

    /// `/compact [지시]` — 2단 압축 실행.
    Compact,

    /// `/help` — 커맨드 목록 표시.
    Help,

    /// `/plan [on|off]` — 계획 모드 전환.
    Plan,
}

/// 입력 해석 판정. 일반 입력·커맨드·오타를 한곳에서 가름.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassifiedInput {
    /// 커맨드가 아닌 일반 사용자 입력(접두 없음).
    UserText,

    /// 해석된 커맨드.
    Command(SlashCommand),

    /// 접두는 있지만 이름을 못 찾음(오타). 쓴 이름만 담음.
    Unknown {
        /// 사용자가 쓴 커맨드 이름.
        name: String,
    },
}
