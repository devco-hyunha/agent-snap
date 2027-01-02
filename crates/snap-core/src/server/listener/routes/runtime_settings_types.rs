//! 런타임 설정 스냅샷 데이터 타입(로직 분리).

/// 런타임 갱신 가능한 서버 설정 스냅샷.
#[derive(Debug, Clone)]
pub struct RuntimeSettingsSnapshot {
    /// 중간 지시 큐 깊이 상한.
    pub queue_depth: usize,
    /// 표시 언어(`ko` / `en`).
    pub language: String,
    /// 심볼 도구 7종 활성화 여부.
    pub enable_symbol_tools: bool,
    /// 웹 도구 3종 활성화 여부.
    pub enable_web_tools: bool,
    /// `execute` 도구 활성화 여부.
    pub enable_execute_tool: bool,
    /// 감시 모드(`off` / `detect_only` / `correct`).
    pub monitor_mode: Option<String>,
    /// 장시간 작업 슬립 방지 옵트인(기본 꺼짐).
    pub prevent_sleep: bool,
}
