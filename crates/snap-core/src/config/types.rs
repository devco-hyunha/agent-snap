//! snap 설정 타입. 검증 규칙은 검증 코드.
//! 기본값 창구는 `config::defaults`, 교정 루프 조립은 `config::monitor_loop`.

use serde::Deserialize;

use crate::agent::format::ToolCallFormat;
use crate::config::defaults::default_approval_seconds;
use crate::config::defaults::default_backoff_max;
use crate::config::defaults::default_backoff_min;
use crate::config::defaults::default_compact_threshold_percent;
use crate::config::defaults::default_compact_threshold_tokens;
use crate::config::defaults::default_connect_seconds;
use crate::config::defaults::default_context_window;
use crate::config::defaults::default_header_wait_seconds;
use crate::config::defaults::default_health_poll_seconds;
use crate::config::defaults::default_health_wait_seconds;
use crate::config::defaults::default_language;
use crate::config::defaults::default_queue_depth;
use crate::config::defaults::default_retries;
use crate::config::defaults::default_retry_after_max;
use crate::config::defaults::default_run_command_seconds;
use crate::config::defaults::default_script_timeout_seconds;
use crate::config::defaults::default_server_allow_external;
use crate::config::defaults::default_server_bind_address;
use crate::config::defaults::default_server_port;
use crate::config::defaults::default_server_rotate_token;
use crate::config::defaults::default_stream_idle_seconds;
use crate::config::defaults::default_tool_call_form;
use crate::config::defaults::default_wake_interval_seconds;
use crate::config::monitor_types::types::MonitorSettings;
use crate::config::secret_string::SecretString;

/// 최상위 설정. 생략한 목록은 빈 배열.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// 화면 문구 언어. 기본 `ko`.
    #[serde(default = "default_language")]
    pub language: String,
    /// 엔드포인트 목록. 생략하면 빈 배열.
    #[serde(default)]
    pub endpoints: Vec<EndpointConfig>,
    /// 샘플링 기본값. 모델별 값이 있으면 그쪽이 우선.
    #[serde(default)]
    pub sampling: Option<Sampling>,
    /// 시간·재시도 값. 생략하면 기본값.
    #[serde(default)]
    pub http: HttpSettings,
    /// 에이전트 동작 값. 생략하면 기본값.
    #[serde(default)]
    pub agent: AgentSettings,
    /// 웹 검색 백엔드 설정. 생략하면 없음(웹 검색을 쓸 수 없음).
    #[serde(default)]
    pub search: Option<SearchSettings>,
    /// 서버 설정. 생략하면 기본값.
    #[serde(default)]
    pub server: ServerSettings,
    /// 컨텍스트 압축 임계치. 생략하면 기본값.
    #[serde(default)]
    pub context: ContextSettings,
    /// 감시·자동 교정 설정. 생략하면 기본값.
    #[serde(default)]
    pub monitor: MonitorSettings,
}

/// 압축 임계치 설정 값. 두 값 중 더 이른 값 기준으로 미리 압축.
#[derive(Debug, Clone, Deserialize)]
pub struct ContextSettings {
    /// 창 대비 사용률 퍼센트(1~90, 상한 초과분은 90으로 클램프).
    #[serde(default = "default_compact_threshold_percent")]
    pub compact_percent: u64,
    /// 토큰 절대값 기준(1 이상 정수).
    #[serde(default = "default_compact_threshold_tokens")]
    pub compact_tokens: u64,
}

impl Default for ContextSettings {
    fn default() -> Self {
        Self {
            compact_percent: default_compact_threshold_percent(),
            compact_tokens: default_compact_threshold_tokens(),
        }
    }
}

/// 웹 검색 백엔드 설정. 주소는 전부 설정으로 받고 기본 값 없음.
/// `url`은 셀프호스트, `service_url`과 `key`가 함께 있으면 외부 서비스.
#[derive(Debug, Clone, Deserialize)]
pub struct SearchSettings {
    /// 셀프호스트 검색 주소. 생략하면 없음. Debug에 값이 나오지 않음.
    #[serde(default)]
    pub url: Option<SecretString>,

    /// 외부 검색 서비스 주소. 생략하면 없음. Debug에 값이 나오지 않음.
    #[serde(default)]
    pub service_url: Option<SecretString>,

    /// 외부 검색 서비스 키. 서비스 주소와 함께 있을 때만 씀.
    /// Debug에 값이 나오지 않음.
    #[serde(default)]
    pub key: Option<SecretString>,
}

/// 엔드포인트 하나. 키 칸은 자격 파일에만 둠.
#[derive(Debug, Clone, Deserialize)]
pub struct EndpointConfig {
    /// 엔드포인트 이름.
    pub name: String,
    /// 엔드포인트 주소. Debug에 값이 나오지 않음.
    pub base_url: SecretString,
    /// 서버 형식 구분 값.
    pub kind: String,
    /// 이 엔드포인트 아래 모델 목록. 생략하면 빈 배열.
    #[serde(default)]
    pub models: Vec<ModelConfig>,
}

/// 모델 하나. 서버에 보낼 `id`는 이름과 별도.
#[derive(Debug, Clone, Deserialize)]
pub struct ModelConfig {
    /// 모델 이름.
    pub name: String,
    /// 서버에 보낼 모델 식별 값.
    pub id: String,
    /// 맥락 토큰 한도. 생략하면 기본값.
    #[serde(default = "default_context_window")]
    pub context_window: u64,
    /// 모델별 샘플링 값. 없으면 최상위 기본값.
    #[serde(default)]
    pub sampling: Option<Sampling>,
    /// 생각 강도 값.
    #[serde(default)]
    pub reasoning: Option<String>,
    /// 도구 호출 형식. 생략하면 기본값 `openai`.
    #[serde(default = "default_tool_call_form")]
    pub tool_call_form: ToolCallFormat,
    /// 모델별 도구 라운드 상한(생략 시 기본 상수).
    #[serde(default)]
    pub max_tool_rounds: Option<u32>,
    /// Prompt Caching 요청 필드 활성화 여부(엔드포인트별 보수적 매핑).
    #[serde(default)]
    pub prompt_caching: Option<bool>,
    /// 입력 토큰 100만 개당 비용(선택, 미설정 시 로컬 무료 모델로 간주).
    #[serde(default)]
    pub input_cost_per_1m: Option<f64>,
    /// 출력 토큰 100만 개당 비용(선택).
    #[serde(default)]
    pub output_cost_per_1m: Option<f64>,
    /// 캐시 적중 입력 토큰 100만 개당 비용(선택).
    #[serde(default)]
    pub cached_input_cost_per_1m: Option<f64>,
    /// 공통 옵션에 없는 값. 본문 합치기는 요청 조립 코드.
    #[serde(default)]
    pub extra: Option<serde_json::Map<String, serde_json::Value>>,
}

/// 샘플링 값. 없는 항목은 두지 않아 서버 기본을 따름.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Sampling {
    /// 온도.
    #[serde(default)]
    pub temperature: Option<f64>,
    /// 상위 확률 합계.
    #[serde(default)]
    pub top_p: Option<f64>,
    /// 생성 최대 토큰 수.
    #[serde(default)]
    pub max_tokens: Option<u64>,
}

/// 시간·재시도 값. 키 9종만 인정.
#[derive(Debug, Clone, Deserialize)]
pub struct HttpSettings {
    /// 재시도 횟수.
    #[serde(default = "default_retries")]
    pub retries: u64,
    /// 재시도 대기 최소 초.
    #[serde(default = "default_backoff_min")]
    pub backoff_min: f64,
    /// 재시도 대기 최대 초.
    #[serde(default = "default_backoff_max")]
    pub backoff_max: f64,
    /// 서버가 권유한 재시도 대기 최대 초.
    #[serde(default = "default_retry_after_max")]
    pub retry_after_max: f64,
    /// 연결 시도 최대 초.
    #[serde(default = "default_connect_seconds")]
    pub connect_seconds: f64,
    /// 응답 헤더 대기 최대 초.
    #[serde(default = "default_header_wait_seconds")]
    pub header_wait_seconds: f64,
    /// 응답 스트림 대기 최대 초.
    #[serde(default = "default_stream_idle_seconds")]
    pub stream_idle_seconds: f64,
    /// 헬스 대기 최대 초. 루프 시작 전 `/health` 200 대기.
    #[serde(default = "default_health_wait_seconds")]
    pub health_wait_seconds: f64,
    /// 헬스 폴링 간격 초.
    #[serde(default = "default_health_poll_seconds")]
    pub health_poll_seconds: f64,
}

impl Default for HttpSettings {
    fn default() -> Self {
        Self {
            retries: default_retries(),
            backoff_min: default_backoff_min(),
            backoff_max: default_backoff_max(),
            retry_after_max: default_retry_after_max(),
            connect_seconds: default_connect_seconds(),
            header_wait_seconds: default_header_wait_seconds(),
            stream_idle_seconds: default_stream_idle_seconds(),
            health_wait_seconds: default_health_wait_seconds(),
            health_poll_seconds: default_health_poll_seconds(),
        }
    }
}

/// 에이전트 동작 값. 기한 5종과 선택 도구 그룹 플래그 3종을 담음.
#[derive(Debug, Clone, Deserialize)]
pub struct AgentSettings {
    /// `run_command` 실행 기한 초.
    #[serde(default = "default_run_command_seconds")]
    pub run_command_deadline: u64,
    /// 승인 응답 기한 초.
    #[serde(default = "default_approval_seconds")]
    pub approval_deadline: u64,
    /// `execute` 스크립트 시간 상한 초.
    #[serde(default = "default_script_timeout_seconds")]
    pub script_timeout_seconds: u64,
    /// 백그라운드 주기 점검 간격 초.
    #[serde(default = "default_wake_interval_seconds")]
    pub wake_interval_seconds: u64,
    /// 중간 지시 큐 깊이 상한. 이 수를 넘기면 새 지시를 거부함.
    #[serde(default = "default_queue_depth")]
    pub queue_depth: usize,
    /// 웹 도구 3종(`web_fetch`·`web_search`·`web_write`) 등록 여부. 기본 꺼짐.
    #[serde(default)]
    pub enable_web_tools: bool,
    /// 심볼 도구 7종 등록 여부. 기본 꺼짐.
    #[serde(default)]
    pub enable_symbol_tools: bool,
    /// `execute` 스크립트 도구 등록 여부. 기본 꺼짐.
    #[serde(default)]
    pub enable_execute_tool: bool,
    /// 장시간 턴 실행 중 OS 절전 방지 옵트인. 기본 꺼짐.
    #[serde(default)]
    pub prevent_sleep: bool,
    /// 세션/턴 추정 비용 예산 상한(선택, 단가 미설정 로컬 모델에는 미적용).
    #[serde(default)]
    pub max_cost: Option<f64>,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self {
            run_command_deadline: default_run_command_seconds(),
            approval_deadline: default_approval_seconds(),
            script_timeout_seconds: default_script_timeout_seconds(),
            wake_interval_seconds: default_wake_interval_seconds(),
            queue_depth: default_queue_depth(),
            enable_web_tools: false,
            enable_symbol_tools: false,
            enable_execute_tool: false,
            prevent_sleep: false,
            max_cost: None,
        }
    }
}

/// 서버 설정 값. 키 5종만 인정.
#[derive(Debug, Clone, Deserialize)]
pub struct ServerSettings {
    /// 서버가 받아들을 수신 주소. 기본 로컬 루프백.
    #[serde(default = "default_server_bind_address")]
    pub bind_address: String,
    /// 서버가 받아들을 포트. 기본값 상수.
    #[serde(default = "default_server_port")]
    pub port: u16,
    /// 외부 인터페이스 바인딩 켜기. 기본 꺼짐.
    #[serde(default = "default_server_allow_external")]
    pub allow_external: bool,
    /// 시작마다 토큰 재발급 켜기. 기본 꺼짐=고정 토큰.
    #[serde(default = "default_server_rotate_token")]
    pub rotate_token: bool,
    /// 로컬 CA·인증서를 둘 폴더 경로. 생략하면 설정 폴더 아래 `tls/`.
    #[serde(default)]
    pub tls_dir: Option<String>,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            bind_address: default_server_bind_address(),
            port: default_server_port(),
            allow_external: default_server_allow_external(),
            rotate_token: default_server_rotate_token(),
            tls_dir: None,
        }
    }
}
