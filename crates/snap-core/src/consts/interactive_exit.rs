//! 대화형 루프 종료 상수. 빈 입력과 종료 커맨드 이름만 둠(문구는 `locale/`이 정본).

/// 빈 입력으로 대화를 끝내는 커맨드 이름. 접두 없이 쓰는 이름만 둠.
pub const EXIT_COMMAND: &str = "exit";

/// 빈 입력으로 대화를 끝내는 커맨드 이름(축약).
pub const QUIT_COMMAND: &str = "quit";

/// 종료 커맨드 접두 문자. 슬래시 커맨드와 같은 접두를 씀.
pub const EXIT_COMMAND_PREFIX: char = '/';
