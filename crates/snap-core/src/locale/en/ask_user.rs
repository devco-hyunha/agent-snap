//! 영어 `ask_user` 도구 문구. 스키마 설명과 질문·대기 결과를 한곳에 모음.

/// `ask_user` 스키마의 `question` 설명.
pub const ASK_USER_SCHEMA_QUESTION: &str = "Question text to ask the user";

/// 확인이 필요한 동작을 묻는 질문 접두 문구. 도구 이름·동작 설명을 뒤에 붙임.
pub const ASK_USER_QUESTION_ACTION: &str = "Confirmation question";

/// 배치(비대화형) 대기 문구. 질문을 기록하고 임의로 진행하지 않음을 밝힘.
pub const ASK_USER_BATCH_WAIT: &str = "Batch mode: the question was recorded and is on hold";
