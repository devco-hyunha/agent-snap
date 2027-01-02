//! 시스템 프롬프트 조립·외부 로더 데이터 타입.

use std::path::Path;

/// 외부 프롬프트·규칙 파일 로드 결과 묶음.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExternalPromptFiles {
    /// Build 모드 덮어쓰기 프롬프트.
    pub system_build: Option<String>,

    /// Plan 모드 덮어쓰기 프롬프트.
    pub system_plan: Option<String>,

    /// 도구 사용 안내 본문.
    pub tool_guidance: Option<String>,

    /// 감시·행동 규칙 본문.
    pub monitor_rules: Option<String>,
}

/// 런타임 시스템 프롬프트 조립 입력.
#[derive(Debug, Clone, Copy)]
pub struct RuntimePromptInput<'a> {
    /// 작업 폴더 경로.
    pub working_dir: &'a Path,

    /// 사용자 설정 폴더 경로. 없으면 프로젝트 `.snap/`과 내장 기본값만 사용.
    pub config_dir: Option<&'a Path>,

    /// Plan 모드 활성화 여부.
    pub plan_mode: bool,
}
