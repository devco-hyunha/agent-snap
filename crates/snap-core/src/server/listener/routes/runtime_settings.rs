//! 실행 중 서버가 `/settings` 저장 직후 즉시 반영하는 런타임 설정 보드.

use std::sync::RwLock;

use crate::config::types::Config;
use crate::monitor::CorrectionMode;
use crate::server::listener::routes::runtime_settings_types::RuntimeSettingsSnapshot;
use crate::server::session::body_types::SettingsResponseBody;

/// 실행 중 서버 설정 스냅샷 공유 보드.
#[derive(Debug)]
pub struct RuntimeSettingsBoard {
    inner: RwLock<RuntimeSettingsSnapshot>,
}

impl RuntimeSettingsBoard {
    /// 초기 `Config`에서 런타임 설정 보드 생성 및 전역 로케일 언어 동기화.
    #[must_use]
    pub fn from_config(config: &Config) -> Self {
        crate::locale::set_language_code(&config.language);
        let mode = if !config.monitor.enabled {
            "off"
        } else if config.monitor.mode == CorrectionMode::DetectAndCorrect {
            "correct"
        } else {
            "detect_only"
        };
        Self {
            inner: RwLock::new(RuntimeSettingsSnapshot {
                queue_depth: config.agent.queue_depth,
                language: config.language.clone(),
                enable_symbol_tools: config.agent.enable_symbol_tools,
                enable_web_tools: config.agent.enable_web_tools,
                enable_execute_tool: config.agent.enable_execute_tool,
                monitor_mode: Some(mode.to_owned()),
                prevent_sleep: config.agent.prevent_sleep,
            }),
        }
    }

    /// 현재 큐 깊이 상한 조회.
    #[must_use]
    pub fn queue_depth(&self) -> usize {
        self.inner
            .read()
            .map_or(crate::consts::agent::DEFAULT_QUEUE_DEPTH, |s| s.queue_depth)
    }

    /// `/settings` 저장 성공 시 런타임 스냅샷 전 항목 즉시 갱신.
    pub fn apply_saved(&self, saved: &SettingsResponseBody) {
        if let Ok(mut guard) = self.inner.write() {
            guard.queue_depth = saved.queue_depth;
            if let Some(ref lang) = saved.language {
                guard.language = lang.clone();
                crate::locale::set_language_code(lang);
            }
            if let Some(v) = saved.enable_symbol_tools {
                guard.enable_symbol_tools = v;
            }
            if let Some(v) = saved.enable_web_tools {
                guard.enable_web_tools = v;
            }
            if let Some(v) = saved.enable_execute_tool {
                guard.enable_execute_tool = v;
            }
            if let Some(ref mode) = saved.monitor_mode {
                guard.monitor_mode = Some(mode.clone());
            }
            if let Some(v) = saved.prevent_sleep {
                guard.prevent_sleep = v;
            }
        }
    }

    /// 기본 `Config`에 최신 런타임 설정을 덮어쓴 실효 `Config` 반환.
    #[must_use]
    pub fn effective_config(&self, base: &Config) -> Config {
        let mut cfg = base.clone();
        if let Ok(guard) = self.inner.read() {
            cfg.language = guard.language.clone();
            cfg.agent.queue_depth = guard.queue_depth;
            cfg.agent.enable_symbol_tools = guard.enable_symbol_tools;
            cfg.agent.enable_web_tools = guard.enable_web_tools;
            cfg.agent.enable_execute_tool = guard.enable_execute_tool;
            cfg.agent.prevent_sleep = guard.prevent_sleep;
            if let Some(ref mode) = guard.monitor_mode {
                match mode.as_str() {
                    "off" => cfg.monitor.enabled = false,
                    "detect_only" => {
                        cfg.monitor.enabled = true;
                        cfg.monitor.mode = CorrectionMode::DetectOnly;
                    }
                    "correct" => {
                        cfg.monitor.enabled = true;
                        cfg.monitor.mode = CorrectionMode::DetectAndCorrect;
                    }
                    _ => {}
                }
            }
        }
        cfg
    }
}
