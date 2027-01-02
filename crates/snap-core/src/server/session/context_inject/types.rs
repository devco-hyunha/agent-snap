//! 다종 `@` 컨텍스트 서버 주입 항목 타입 정의.

use serde::Deserialize;
use serde::Serialize;

/// `TurnRequestBody`에서 받는 다종 `@` 컨텍스트 항목 7종.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContextItem {
    /// 작업 폴더 내 디렉터리 트리 요약(`@folder`).
    Folder {
        /// 작업 폴더 기준 상대 경로.
        path: String,
    },

    /// 현재 git 변경사항 발췌(`@diff`).
    Diff {
        /// 특정 경로로 좁힐 때 지정(선택).
        #[serde(default)]
        path: Option<String>,
    },

    /// 코드 심볼 정의 발췌(`@symbol`).
    Symbol {
        /// 검색할 심볼 이름.
        query: String,
        /// 대상 파일 상대 경로(선택).
        #[serde(default)]
        path: Option<String>,
    },

    /// 터미널 출력 스냅샷 발췌(`@terminal`).
    Terminal {
        /// 클라이언트가 전달한 터미널 출력 텍스트(선택).
        #[serde(default)]
        snapshot: Option<String>,
        /// 꼬리 줄 수 제한(선택).
        #[serde(default)]
        tail_lines: Option<usize>,
    },

    /// 사용자 직접 명시 URL 본문 발췌(`@url`, 1회 허용 및 SSRF 차단 적용).
    Url {
        /// 가져올 `http`/`https` 주소.
        url: String,
    },

    /// 프로젝트 규칙 파일 발췌(`@rules`).
    Rules {
        /// 특정 규칙 파일 경로(선택, 생략 시 `AGENTS.md`).
        #[serde(default)]
        path: Option<String>,
    },

    /// 과거 세션 최근 턴 발췌(`@session`, 지정 프로젝트 폴더 범위 검증 적용).
    Session {
        /// 참조할 세션 ID.
        session_id: String,
        /// 다른 프로젝트 폴더 경로(선택).
        #[serde(default)]
        project: Option<String>,
    },
}
