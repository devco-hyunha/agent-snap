//! 감시·자동 교정 설정 타입. 모드 어댑터는 `monitor_types/mode`가 맡음.

use serde::Deserialize;

use crate::config::defaults::default_monitor_correction_max_attempts;
use crate::config::defaults::default_monitor_enabled;
use crate::config::defaults::default_rule_on;
use crate::config::defaults::default_strategy_continuation;
use crate::config::defaults::default_strategy_regenerate;
use crate::config::defaults::default_strategy_repetition_critique;
use crate::config::monitor_types::mode::mode_from_name;
use crate::monitor::CorrectionMode;

/// 감시·자동 교정 설정. 키 5종과 감시별 켜기 4종, 범주별 전략 4종만 인정.
#[derive(Debug, Clone, Deserialize)]
pub struct MonitorSettings {
    /// 감시 켬/끔. 꺼져 있으면 감시 자체가 돌지 않음. 기본 켜짐.
    #[serde(default = "default_monitor_enabled")]
    pub enabled: bool,
    /// 교정 동작 모드. 기본 감지만.
    #[serde(default, deserialize_with = "mode_from_name")]
    pub mode: CorrectionMode,
    /// 교정 재시도 상한. 1 이상 정수. 기본 상수 상한.
    #[serde(default = "default_monitor_correction_max_attempts")]
    pub correction_max_attempts: u32,
    /// 감시기별 켬/끔. 생략하면 전부 켜짐.
    #[serde(default)]
    pub rules: MonitorRuleSettings,
    /// 범주별 교정 전략. 생략하면 기본 전략(범주별 정본).
    #[serde(default)]
    pub strategy: MonitorStrategySettings,
}

impl Default for MonitorSettings {
    fn default() -> Self {
        Self {
            enabled: default_monitor_enabled(),
            mode: CorrectionMode::default(),
            correction_max_attempts: default_monitor_correction_max_attempts(),
            rules: MonitorRuleSettings::default(),
            strategy: MonitorStrategySettings::default(),
        }
    }
}

impl MonitorSettings {
    /// 감시가 실제로 도는지 확인. 켬이 켜져 있고 모드가 감시를 켜는 모드일 때 참.
    #[must_use]
    pub const fn monitoring_active(&self) -> bool {
        self.enabled && self.mode.monitors()
    }
}

/// 감시기별 켬/끔 값. 키 4종만 인정. 없는 키는 전부 켜짐으로 취급.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct MonitorRuleSettings {
    /// 언어 혼합 감시. 기본 켜짐.
    #[serde(default = "default_rule_on")]
    pub language_mix: bool,
    /// 언어 이탈 감시. 기본 켜짐.
    #[serde(default = "default_rule_on")]
    pub language_drift: bool,
    /// 글자 반복 감시. 기본 켜짐.
    #[serde(default = "default_rule_on")]
    pub repetition: bool,
    /// 도구 호출 반복 감시. 기본 켜짐.
    #[serde(default = "default_rule_on")]
    pub tool_repeat: bool,
}

impl Default for MonitorRuleSettings {
    fn default() -> Self {
        Self {
            language_mix: default_rule_on(),
            language_drift: default_rule_on(),
            repetition: default_rule_on(),
            tool_repeat: default_rule_on(),
        }
    }
}

/// 범주별 교정 전략 설정. 각 범주마다 전략 이름(4종 중 하나)을 고름.
/// 생략하면 기본 전략(`category_strategy` 정본)을 씀.
#[derive(Debug, Clone, Deserialize)]
pub struct MonitorStrategySettings {
    /// 언어 혼합 범주 전략. 기본 이어 쓰기.
    #[serde(default = "default_strategy_continuation")]
    pub language_mix: String,
    /// 언어 이탈 범주 전략. 기본 이어 쓰기.
    #[serde(default = "default_strategy_continuation")]
    pub language_drift: String,
    /// 글자 반복 범주 전략. 기본 재생성.
    #[serde(default = "default_strategy_regenerate")]
    pub repetition: String,
    /// 도구 호출 반복 범주 전략. 기본 반복 지적.
    #[serde(default = "default_strategy_repetition_critique")]
    pub tool_repeat: String,
}

impl Default for MonitorStrategySettings {
    fn default() -> Self {
        Self {
            language_mix: default_strategy_continuation(),
            language_drift: default_strategy_continuation(),
            repetition: default_strategy_regenerate(),
            tool_repeat: default_strategy_repetition_critique(),
        }
    }
}
