//! 도구 호출 형식 값 3종. 설정 `tool_call_form`의 한 정의.
//! 이름 매핑 규칙(`PAIRS`·`from_setting`·`as_str`·`is_text`)은 `format/names`에 있음.

/// 도구 호출 형식. 설정 값과 루프 형식 상태의 한곳 정본.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolCallFormat {
    /// OpenAI `tools` 배열로 호출하는 형식. 설정 기본값.
    #[default]
    Openai,

    /// `tools` 배열 없이 응답 글자로 쓰는 형식.
    Text,

    /// 선언 없이 4x 감지로만 고름.
    Auto,
}

impl std::fmt::Display for ToolCallFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 루프가 `tools` 배열 형식에서 글자 형식으로 바뀐 자리 한 줄.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatSwitch {
    /// `auto` 감지로 4x 상태 코드에서 전환함.
    Detect {
        /// 전환한 도구 라운드 번호(0부터 시작).
        round: u32,

        /// 서버가 낸 HTTP 상태 코드.
        code: u16,
    },

    /// 도구 호출 없는 텍스트 2회 연속에서 전환을 확정함.
    ConsecutiveText {
        /// 전환한 도구 라운드 번호(0부터 시작).
        round: u32,
    },
}
