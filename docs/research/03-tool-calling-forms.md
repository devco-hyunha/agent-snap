# 에이전트별 도구 호출 형식 비교·검토

- 인덱스: [docs/RESEARCH.md](../RESEARCH.md) 03 절
- 역할: 조사 상세. 규범 정본이 아니다.
- 확인 방법: 2026-11-08에 공식 문서를 직접 열었다. 열지 못한 것은 적지 않았다. Prospero 호출 형식은 이 문서에서 직접 확인하지 못했고, [03-agent-loop-tools.md](03-agent-loop-tools.md)의 Prospero 절이 OpenAI Chat Completions·Anthropic Messages 제공자만 쓴다고 기록한다.
- 결정 대응: 호출 형식 3갈래 조합과 2안 전환 설계는 [결정 25](../decisions/D25-tool-call-form-combo.md), 엔진 선택은 [결정 26](../decisions/D26-execute-bridge-engine.md).

## 1. 에이전트별 호출 형식 (확인한 것만)

| 에이전트 | 호출 형식 | 근거 |
|---|---|---|
| snap 03 (설계) | OpenAI `tools` 배열 + `tool_calls` + `role:"tool"` 정본. 미지원 모델은 오류 | [OpenAI 함수 호출](https://developers.openai.com/api/docs/guides/function-calling), [03-agent-loop-tools.md OpenAI 절](03-agent-loop-tools.md) |
| Claude Code | Anthropic Messages API의 네이티브 함수 호출(`tool_use` 블록) | skills 문서의 invoked/load 동작, sub-agents 문서 |
| OpenCode | 네이티브 함수 호출 기본. GPT 계열에는 `patch`도구 노출(나머지 모델은 `edit`·`write`). Code Mode `execute`(JavaScript로 도구 조합)는 별도 경로 | [OpenCode tools](https://opencode.ai/docs/tools/) "OpenCode exposes `patch` for supported GPT models; other models receive `edit` and `write`" |
| Codex CLI | Responses API 쪽 자기 하네스. 파일 편집은 `apply_patch` 텍스트 형식, 셸은 승인 정책과 결합 | [approvals-security](https://learn.chatgpt.com/docs/agent-approvals-security) (샌드박스·승인 정책 중심 서술) |
| Cursor | 모델별로 하네스를 맞춰 포장하는 자기 전용 계층. "tuning instructions and tools specifically for every frontier model" | [Cursor agent tools](https://cursor.com/docs/agent/tools) |
| Gemini CLI | `functionCall`·`functionResponse` (Gemini 네이티브 API) | gemini-cli subagents 문서 |
| Prospero | 제공자는 OpenAI Chat Completions·Anthropic Messages. 호출 형식 세부(텍스트 프로토콜 여부)는 2026-11-08에 README 원문·`docs/usage.md` 원문을 열어 확인했으나 호출 형식 설명이 없어 미확정으로 남음 | [03-agent-loop-tools.md Prospero 절](03-agent-loop-tools.md) |

## 2. 형식의 갈래

1. 네이티브 함수 호출 (API가 자리를 정해줌)
   - OpenAI `tools`/`tool_calls`, Anthropic `tool_use`, Gemini `functionCall`.
   - 장점: 파서가 이미 있어 모델이 JSON을 섞어 쓰지 않는다. 결과 전달 자리가 정해져 있다.
   - 약점: 로컬 소형 모델은 채팅 템플릿이 필요하고(llama.cpp `--jinja`), 미지원 서버는 4xx로 떨어진다.

2. 텍스트 프로토콜 (프롬프트에 스키마를 적고 JSON·태그를 쓰게 함)
   - llama.cpp가 템플릿을 모르면 Generic으로 빠져 토큰이 늘고 효율이 떨어지는 것이 이 층의 위험이다.
   - Codex `apply_patch`·OpenCode `patch`처럼 편집을 JSON이 아니라 자체 텍스트 문법으로 부르는 것도 이 층에 가깝다.
   - 장점: API가 자리를 몰라도 된다. 로컬 모델 범위가 넓다.
   - 약점: 파서 책임이 에이전트로 온다(arXiv 2609.07370의 JSON 복구·저온이 필요한 이유). 결과 전달 규격이 에이전트마다 제각각이다.

3. 코드 모드 (도구를 부르는 대신 코드를 실행해 조합)
   - OpenCode `execute`: JavaScript로 도구들을 모아 호출하고 중간 값을 컨텍스트에 안 올린다.
   - 장점: 병렬 호출·결과 가공에서 컨텍스트가 줄어든다.
   - 약점: 런타임·권한 설계가 필요하다. snap의 경량 목표에 무겁다.

## 3. snap 적용 검토 (결정 25로 채택)

- 2026-11-08 사용자 확정으로 아래 안건은 채택되었다. 정본은 [결정 25](../decisions/D25-tool-call-form-combo.md).
- 안건 1 채택(보류→확정): 기본 경로는 1안(OpenAI `tools`/`tool_calls`)로 둔다. 단, 단독 사용이 아니다.
- 안건 2 변형 채택: 텍스트 프로토콜을 03 구현에 얹지 않는 것이 아니라, 로컬 폴백(2안)으로 03-4에 분리하고, 코드 모드 3안은 `execute` 브리지로 03-8에 둔다(읽기 전용 1차).
- 안건 3 채택: arXiv 2609.07370 규칙(인자 JSON 복구·저온)은 03-2(루프)와 03-4(폴백)에서 같이 쓴다.
- 배치 순서(2026-11-08 확정): 03-1 트레이트 → 03-2 루프(1안) → 03-3 파일 도구 → 03-4 폴백(2안) → 03-8 execute(3안) → 03-10~12 배치 골격 → 03-13 스모크(3형식 최종 검증).
- 조합 설계 근거(사용자): Cursor 단독은 로컬 호출 실패 잦음, OpenAI 단독은 로컬 약점, OpenCode는 로컬 원만·보안 부담 → 형식 3갈래를 모델 프로필로 고르는 조합.

## 4. 다섯 축 비교

쉬운 말: 도구를 부르겠다고 말하는 법을 세 갈래로 놓고, 다섯 가지를 견준다. 토큰 비용, 왕복·병렬, 파서 부담, 준수율, 지원 범위다.

정리: 자리 정해진 방식은 4개 축(토큰·왕복·파서·지원 범위)에서 앞선다. 준수율만 형식 문제가 아니라 모델 문제다. 파서는 형식이 아니라 스키마 검증·복구로 해결한다.

| 축 | ① 자리 정해진 방식 | ② 글자로 쓰는 방식 | ③ 코드 실행 방식 |
|---|---|---|---|
| 토큰 비용 | 도구 정의·스키마가 매 요청에 들고 가고, 호출은 자리 한 칸이라 글자가 줄어든다 | 스키마를 글자로 적고 답도 글자로 쓰니 두 배로 든다 | 도구 정의를 여러 개 몰아 넣고 한 번에 부른다 |
| 왕복·병렬 | 한 답에 여러 호출, 호출마다 id로 답하기 | 여러 호출은 파서가 거른 뒤 세 번으로 늘어난다 | 여러 호출을 한 번에 합칠 수 있다 |
| 파서 부담 | 서버가 파서를 준다. 에이전트는 받은 JSON만 확인한다 | 파서·복구를 에이전트가 직접 만든다 | 코드 한 줄을 확인하는 검사만 남는다 |
| 준수율 | 자리가 있어도 작으면 못 쓴다 | 형식만 바꾸면 0이 79가 아니라 모델이 정한다 | 도구를 고르고 결과를 다듬는 일은 코드가 한다 |
| 지원 범위 | OpenAI·OpenRouter·Ollama /v1·Claude·Gemini가 잘 쓴다 | 모든 서버에 된다. 로컬 소형 모델에 넓다 | 런타임·권한 설계가 있다 |

준수율 열 보충: arXiv 2609.07370의 원시 응답 감사에서 1,000개 중 순수 JSON은 5개(모두 Qwen2.5-1.5B 표본)였다. 1안을 쓰는 큰 모델도 응답은 자리에 맞춰 쓰지만, 소형 모델은 표 2처럼 복원 파서에 기대야 한다. 준수율은 형식 선택이 아니라 모델 크기·디코딩 설정의 문제이고, 표 2의 파서 권고(스키마 검증·최소 권한·확인)가 형식과 별개로 필요하다.

## 5. 리서치 근거

쉬운 말: 큰 모델은 자리가 정해져 있으면 잘 따른다. 작은 모델은 글자 규칙을 지켜야 따라간다. llama.cpp처럼 서버가 형식을 못 맞추면 글자 규칙이 길어진다.

- 준수율 수치
  - Qwen2.5-1.5B 탐욕 75%, 표본 79%, Qwen2.5-0.5B 탐욕 72%→표본 32%, Phi-1.5 0%, TinyLlama·Pythia ≤7%.
  - 근거: arXiv 2609.07370 표 2, [03-agent-loop-tools.md](03-agent-loop-tools.md) '작은 모델 신뢰성' 절.
- 원시 응답 감사
  - 1,000개 중 순수 JSON 5개. 파서 기준 순서(펜 제거 → 중괄호 추출 → 파싱 → 이름·필수 인자 대조). 근거: arXiv 2609.07370 표 2.
- llama.cpp 함수 호출 함정
  - `--jinja`와 채팅 템플릿 필요, Generic 처리 시 토큰 증가. 근거: [llama.cpp 함수 호출](https://github.com/ggml-org/llama.cpp/blob/master/docs/function-calling.md), [03-agent-loop-tools.md OpenAI 절](03-agent-loop-tools.md).
- 코드 편집 형식
  - 줄 번호 diff 회피. 근거: arXiv 2604.27296 요약.

## 6. 한계

- 준수율 수치는 2B 미만 소형 모델 표본이다. 큰 모델의 도구 호출 준수율은 같은 논문으로 측정하지 않았다.
- Prospero의 호출 형식 세부(텍스트 프로토콜 여부)는 원문을 열어 확인하지 못해 미확정으로 남긴다.

## 7. 2026-11-10 추가 조사 (2안 설계 보정 근거)

- 업계 관례: OpenCode·LiteLLM·Vercel AI SDK가 전부 사전 선언형(카탈로그·캐퍼빌리티 표·조회 함수)을 기본으로 쓰고, 4xx 후 "tools 제거 재시도"는 공개된 문서가 없으며 형식 고정 재시도(`requireAssistantAfterTool`)만 확인.
- llama.cpp·vLLM·mlx-lm 실무 함정: 상태 코드와 `type`이 서버마다 불일치, `tool_call_id` 재투입 400(llama.cpp 이슈 #26359, mlx-lm 이슈 #1375), 과도한 KV 양자화(`-ctk q4_0`)의 도구 호출 성능 저하.
- 에러 본문에 `code`(400)와 `type`(`invalid_request_error`)을 담는 서버(llama.cpp)가 있는가 하면 mlx-lm은 404로 낸다 → 서버마다 코드·본문 모양이 제각각이라 본문 글자 판별 금지 유지 근거.
- 재사용 가능한 로컬 파서 규칙: 복원 순서(Markdown 둘레 제거 → 중괄호 추출 → 파싱 → 스키마 검증 → 모호 시 거부), 답 생성은 JSON·저온(0.2 이하) 고정, 병렬 요구는 2안에서 금지, 토큰 절감은 읽는 쪽만(vLLM 파서·smolagents `ToolCallingAgent`·Outlines 백엔드 참고). 근거: https://docs.vllm.ai/en/latest/api/vllm/parser/ , https://huggingface.co/docs/smolagents/en/reference/agents , https://dottxt-ai.github.io/outlines/latest/guide/architecture/
- 설계 결론([결정 25](../decisions/D25-tool-call-form-combo.md)): 선언(`openai`·`text`) 우선 → `auto`만 4x 코드 표로 감지 → 본문 글자·`type` 판별 금지 → `/props` 사전 점검은 llama.cpp 안내 문서만.

## 8. 2026-11-10 보정 조사 (직접 확인)

쉬운 말: 03-4 설계를 2026년 공개 문헌과 견주어 맞는지 다시 봤다. 설계는 그대로이고, 새 근거 다섯만 더했다.

- (a) arXiv 2609.07370 표 2·표 3 재확인: 수치는 계획과 같고, 파서 기준 순서(펜 제거 → 중괄호 추출 → 파싱 → 이름·필수 인자 대조)도 우리 래더 ①~⑤와 같다. 표 3은 복원 성공 시 정답률이 높고 파서 부담이 복원 실패에 몰리므로, 복원 실패 시 짧은 오류 재시도 권고(AC 4와 별개)가 정당하다.
- (b) TSCG E4 분해(R² 0.88→0.03): 소형 모델 이득은 "압축"이 아니라 "JSON→글자 형식 변환"에서 나오고 순수 압축 이득은 0에 가깝다. 2605.26165(8K에서 JSON 스키마가 창을 넘쳐 EM 2.6% → 절감 시 +20.5pp)가 2안 프롬프트 길이 리스크를 뒷받침한다. 읽기 쪽 절감은 07 후보로만 둔다(답은 JSON 유지 원칙 그대로).
- (d) `tool_call_id` 함정 최신 정보: [llama.cpp 이슈 #26359](https://github.com/ggml-org/llama.cpp/issues/26359)는 2026-09-14로 오래된 처리로 닫힘·미합병이고, 서버는 32자 알파뉴머릭 id를 계속 만든다. [mlx-lm PR #1399](https://github.com/ml-explore/mlx-lm/pull/1399)(9자리로 줄이는 패)는 2026-08-21 "비필요"로 닫혀 합쳐지지 않았다. vLLM의 Mistral용 템플릿은 id를 마지막 9자리로 잘라 넣는다. 새 함정 둘: [hermes-agent PR #99254](https://github.com/NousResearch/hermes-agent/pull/99254)는 툴 역할 메시지에 레거시 `name`을 넣으면 엄격한 호환 프록시가 400으로 거절, [openclaw 이슈 #27406](https://github.com/openclaw/openclaw/issues/27406)은 GGUF 템플릿이 `tool` 역할을 못 읽으면 예외가 납다 → 결정 25의 `role: user` 글자 전달이 로컬 관례에 맞다. snap의 요청 타입에는 `name` 칸이 없어 이 함정은 해당하지 않는다.
- (c)(e) 관례 재확인: 여러 호출을 한 번에 뽑는 것이 관례(OpenAI 가이드·vLLM·smolagents PR #1906) → 2안은 1개부터, 2개 이상은 07 판단 유지. 선언형 캐퍼빌리티가 기본(OpenCode·LiteLLM, PR #30032는 기본값 False로 이행) → 선언 우선 → `auto`만 감지 유지.
- 채택·기각: (a)(c)(e)는 설계 유지로 채택. (b)는 07 후보 유지 채택(읽기 쪽만, 답은 JSON). (d)는 `role: user` 전달 유지 채택, `tool_call_id` 생성 규칙(9자리 충돌)은 03-4 구현에서 정하고 07(실사용 데이터 수집)에서 실측.
