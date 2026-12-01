//! 루프 안의 형식 상태 전이. 선언 우선·`auto`만 4x 감지·텍스트 2회 연속 확정.

use crate::agent::format::call::FormatSwitch;
use crate::agent::format::call::ToolCallFormat;

/// 루프가 왕복마다 고르는 형식 상태.
/// 선언(`openai`·`text`)은 감지 없이 선언대로 쓰고, `auto`일 때만 4x 감지와 텍스트 2회 연속을 씀.
#[derive(Debug)]
pub struct FormatState {
    /// 현재 형식.
    format: ToolCallFormat,

    /// 선언 값. `auto`일 때만 감지를 허용.
    declaration: ToolCallFormat,

    /// 직전 왕복이 도구 호출 없는 텍스트로 끝났는지. 2회 연속 판별 재료.
    prior_text: bool,

    /// 전역 전환 기록. 왕복마다 쌓은 한 줄 목록.
    switches: Vec<FormatSwitch>,
}

impl FormatState {
    /// 선언 값과 직전 텍스트 후보로 상태 만들기.
    /// `auto`는 감지 전까지 `tools` 배열 형식으로 시작함. 선언(`openai`·`text`)은 선언대로 씀.
    /// `auto` + 직전 후보는 텍스트 2회 연속이 확정된 값이라 글자 형식으로 시작하고 그 한 줄을 남김.
    pub fn new(declaration: ToolCallFormat, prior_text: bool) -> Self {
        let is_auto = declaration == ToolCallFormat::Auto;
        let is_confirmed = is_auto && prior_text;
        let format = match (is_confirmed, declaration) {
            (true, _) => ToolCallFormat::Text,
            (false, ToolCallFormat::Auto) => ToolCallFormat::Openai,
            (false, declared) => declared,
        };
        let mut state = Self {
            format,
            declaration,
            prior_text,
            switches: Vec::new(),
        };
        if is_confirmed {
            state
                .switches
                .push(FormatSwitch::ConsecutiveText { round: 0 });
        }
        state
    }

    /// 현재 형식. 요청 조립을 `tools` 배열로 할지 글자로 할지를 가르는 값.
    pub const fn format(&self) -> ToolCallFormat {
        self.format
    }

    /// 전환 기록 한 줄 목록.
    pub fn switches(&self) -> &[FormatSwitch] {
        &self.switches
    }

    /// 4x 상태 코드 감지 결과. `auto`이고 `tools` 배열 형식일 때만 글자 형식 전환 한 줄을 남김.
    pub fn on_unsupported_status(&mut self, code: u16, round: u32) {
        let is_auto = self.declaration == ToolCallFormat::Auto;
        let is_openai = self.format == ToolCallFormat::Openai;
        if !is_auto || !is_openai {
            return;
        }
        self.format = ToolCallFormat::Text;
        self.switches.push(FormatSwitch::Detect { round, code });
    }

    /// 도구 호출 없는 텍스트 응답 1회를 받음.
    /// 첫회는 후보로만 남기고, 직전 후보와 이어질 때(2회 연속)만 글자 형식 전환을 확정함.
    pub fn mark_text_candidate(&mut self, round: u32) {
        let is_auto = self.declaration == ToolCallFormat::Auto;
        let is_openai = self.format == ToolCallFormat::Openai;
        let is_second = self.prior_text;
        self.prior_text = true;
        if !is_auto || !is_openai || !is_second {
            return;
        }
        self.format = ToolCallFormat::Text;
        self.switches.push(FormatSwitch::ConsecutiveText { round });
    }

    /// 도구 호출을 받음. 텍스트 연속을 끊음.
    pub const fn mark_tool_call(&mut self) {
        self.prior_text = false;
    }
}
