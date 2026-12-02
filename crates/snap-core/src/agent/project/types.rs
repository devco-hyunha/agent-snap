//! 루트 AGENTS.md 읽기 결과 타입.

use crate::consts::agent::PROJECT_RULES_MAX_BYTES;
use crate::locale::agent::PROJECT_RULES_FAILED;
use crate::locale::agent::PROJECT_RULES_MISSING;
use crate::locale::agent::PROJECT_RULES_OVER_LIMIT;

/// 루트 AGENTS.md 읽기 세 결과.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectRulesRead {
    /// 원문 있음. 원문은 변형하지 않고 그대로 담음.
    Present {
        /// AGENTS.md 원문.
        text: String,
    },

    /// 파일이 없음.
    Missing,

    /// 읽기 실패(권한·인코딩).
    Failed,
}

impl ProjectRulesRead {
    /// 파일 없음과 읽기 실패를 구분하는 표시 문구. 원문 있음에는 두지 않음.
    #[must_use]
    pub const fn notice(&self) -> Option<&'static str> {
        match self {
            Self::Present { .. } => None,
            Self::Missing => Some(PROJECT_RULES_MISSING),
            Self::Failed => Some(PROJECT_RULES_FAILED),
        }
    }

    /// 루프가 보내는 AGENTS.md 원문. 빈 원문에는 원문을 두지 않음.
    /// 상한을 넘긴 원문은 잘라 넣지 않고 그대로 보냄.
    #[must_use]
    pub fn rules_text(&self) -> Option<String> {
        let Self::Present { text } = self else {
            return None;
        };
        let trimmed = text.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    /// 상한을 넘긴 원문에 붙이는 길이 표시. 상한 이하·원문 없음에는 두지 않음.
    #[must_use]
    pub fn over_limit_notice(&self) -> Option<String> {
        let Self::Present { text } = self else {
            return None;
        };
        let bytes = text.len();
        let is_over = bytes > PROJECT_RULES_MAX_BYTES;
        is_over.then(|| format!("{PROJECT_RULES_OVER_LIMIT}: {bytes}"))
    }

    /// 요청 기록과 화면 창구에 남기는 AGENTS.md 표시 한 줄.
    /// 파일 없음·읽기 실패는 그 문구를 담음. 빈 원문은 파일 없음 문구로 나눔.
    /// 상한을 넘긴 원문은 길이 표시만 담음. 원문만 있을 때는 표시가 없음.
    #[must_use]
    pub fn notice_text(&self) -> Option<String> {
        let Self::Present { text } = self else {
            return self.notice().map(str::to_owned);
        };
        if text.trim().is_empty() {
            return Some(PROJECT_RULES_MISSING.to_owned());
        }
        self.over_limit_notice()
    }
}
