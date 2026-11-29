//! 도구 실행 결과 타입 자리. 세 형태와 표시만 담음. 생성 로직은 `tools/outcome.rs`.

use crate::locale::tools::TOOL_FAILURE_PREFIX;
use crate::locale::tools::TOOL_TRUNCATED_MARK;

/// 도구 실행 결과 세 형태. 성공·실패·잘림.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolOutcome {
    /// 성공 내용 한 덩어리.
    Success {
        /// 모델에 보내는 결과 본문.
        content: String,
    },

    /// 실패 한 줄. 표시할 때 `오류: 이유` 형식으로 나감.
    Failure {
        /// 이유만 담음. 표시 접두는 locale이 붙임.
        reason: String,
    },

    /// 잘림. 남은 본문과 잘린 글자 수를 함께 담음.
    Truncated {
        /// 잘린 뒤 남은 본문.
        content: String,

        /// 잘린 글자 수.
        truncated_chars: usize,
    },
}

impl std::fmt::Display for ToolOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Success { content } => f.write_str(content),
            Self::Failure { reason } => write!(f, "{TOOL_FAILURE_PREFIX}: {reason}"),
            Self::Truncated {
                content,
                truncated_chars,
            } => write!(f, "{content}\n{TOOL_TRUNCATED_MARK} {truncated_chars}"),
        }
    }
}
