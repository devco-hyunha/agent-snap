# 결정 25 도구 호출 형식 3갈래 조합과 전환 감지 (정본)

- 상태: 승인 (2026-11-28 snap 결정으로 기록)
- 요약 인덱스: [docs/DECISIONS.md](../DECISIONS.md) 25번 행
- 이 문서가 해당 결정의 상세 정본. DECISIONS.md에는 요약과 링크만 둔다.
- 관련: [research/03-tool-calling-forms.md](../research/03-tool-calling-forms.md)(다섯 축 비교·준수율 수치), [research/03-agent-loop-tools.md](../research/03-agent-loop-tools.md) OpenAI 절.

## 1. 결정 (3갈래 조합)

- 도구 호출 형식을 하나로 정하지 않고 3갈래 조합으로 쓴다.
  1. 기본은 OpenAI `tools`/`tool_calls`(1안) — 03-2 루프.
  2. 로컬 미지원 모델은 텍스트 프로토콜 폴백(2안) — 03-4. snap의 메인 사용처가 로컬 AI이므로 폴백은 스모크(03-13)보다 앞서 만드는 순서가 필수.
  3. 코드 모드는 `execute` 브리지(3안)로 두되 03-8에서 1차 읽기 전용으로 제한. 도구 정의·실행·승인 게이트는 03의 `Tool` 경로 그대로, 스크립트 안 쓰기·명령 호출은 승인 게이트에서 승인 시까지 대기.
  4. 모델 프로필에 호출 형식 칸(`tool_call_form`: `auto`·`openai`·`text`)을 두고 경로 선택을 설정으로 정한다.

## 2. 배치 순서

03-1 트레이트 설계 → 03-2 루프 → 03-3 파일 도구 → 03-4 폴백 → 03-5 AGENTS.md → 03-6 run_command → 03-7 트리 종료 → 03-8 execute → 03-9 백그라운드 전환 → 03-10~12 배치 골격 → 03-13 스모크. 스모크는 세 호출 형식과 배치 골격을 갖춘 뒤 마지막에 진행한다.

## 3. 2안 전환 설계 (03-4)

- 결정 1 (전환 주체): 2안 전환은 03-2 루프 안에서 형식을 고르는 상태로 둔다. 루프는 `ToolCallFormat`(1안 `Openai`·2안 `Text`) 상태를 왕복 조립에서 고르고, 4x와 텍스트 2회 연속에서 `tools` 배열을 빼고 2안 조립을 붙인다. 2안 조립·복원·전달 모듈은 03-4가 만든다(SRP 경계 유지). 바깥에서 루프를 다시 여는 래퍼 방식은 쓰지 않는다(전환 후 대화가 길어지는 자리에서 사용성이 떨어지는 이유).
- 결정 2 (1회 텍스트 규격): 텍스트 1회 응답은 03-2 AC 1대로 정상 종료하되 전환 후보 값(`FallbackPoint::NoToolCallText`)만 기록에 남긴다. 전환 확정은 2회 연속에서 한다.
- 결정 3 (감지 우선순위): 선언 → 감지 순을 따른다. `tool_call_form`이 `openai`·`text`면 선언대로 쓰고 감지하지 않는다. `auto`일 때만 4x 상태 코드 표로 감지한다. 응답 본문 글자·`type` 필드 판별은 금지한다(서버마다 코드·`type`이 제각각 — llama.cpp는 400 `code`/`type`, mlx-lm은 404). llama.cpp `GET /props` 사전 점검은 코드 경로가 아니라 안내 문서에만 적는다.
- 결정 4 (복원 래더): assistant 내용 글자에서 ① Markdown 코드블럭 둘레 제거 → ② 중괄호로 묶인 객체 찾아내기 → ③ 파싱 → ④ 실패 시 닫힘 기호 1회 복구 → ⑤ `Tool::schema` 검증 → ⑥ 모호하면 거부하고 짧은 오류로 알린다(arXiv 2609.07370 5절·7절 권고).
- 결정 5 (이어쓰기): 1안 왕복에서 쌓은 messages(시스템·user·assistant·tool)를 그대로 두고 2안 줄만 새로 붙인다. 2안 assistant 줄은 `tool_calls` 없이 내용만 담고 도구 결과는 `role: user` 글자로 붙인다. 같은 요청 재시도는 02-6 한 층만 거친다(결정 10 유지).
- 결정 6 (기록 자리): 전환·복귀 기록은 03-2가 만든 `ToolCallRecord.format`·`LoopResult.fallback_point` 자리에 남긴다. 파일 로그 기록(세션 로그)은 04 배치라 03-4 범위 밖이다.
- 결정 7 (설정 칸): `ModelConfig`에 `tool_call_form`(`openai` 기본·`text`·`auto`)을 더한다. 읽기·저장·기본값·예시 파일(`snap.example.jsonc`)을 같은 작업에서 고치고, 결정 20의 선택 목록 규칙과 같은 자리 규칙으로 둔다.
- 결정 8 (프롬프트 규격·범위 유지): 2안 지시문에 "JSON" 글자를 명시하고 도구가 20개를 넘으면 등록 안내를 남긴다(OpenAI 공식 안내). 스키마 글자 압축(TSCG 2605.04107)은 읽는 쪽 절감 근거가 있어 07 실측 후 후보로 두고 이번 AC에 넣지 않는다. 답 형식은 JSON 유지.

## 4. 근거

- 업계 관례 조사(2026-11-10, [03 도구 호출 형식 문서](../research/03-tool-calling-forms.md) 8절): OpenCode·LiteLLM·Vercel AI SDK가 전부 사전 선언형(카탈로그·캐퍼빌리티 표·조회 함수)을 기본으로 쓰고, 4xx 후 "tools 제거 재시도"는 공개된 문서가 없으며 형식 고정 재시도(`requireAssistantAfterTool`)만 확인.
- llama.cpp·vLLM·mlx-lm 실무 함정: 상태 코드와 `type`이 서버마다 불일치, `tool_call_id` 재투입 400(llama.cpp 이슈 #26359, mlx-lm 이슈 #1375), 과도한 KV 양자화(`-ctk q4_0`)의 도구 호출 성능 저하.
- arXiv 2609.07370 감사 주의: 4.4절 "실패 658개"가 표 2 합계와 계산이 어긋난다는 외부 감사(sunny34.com)가 있어 준수율 인용은 표 2·표 3만 쓴다.
- 사용자 판단(2026-11-08): Cursor 단독은 로컬 도구 호출 실패가 잦음, OpenAI 단독은 로컬이 약점(snap 메인과 충돌), OpenCode는 로컬 호출이 가장 원만하나 보안 부담 → 형식 3갈래를 모델 프로필로 고르는 조합.
- 사용자 판단(2026-11-10): 전환 주체는 래퍼가 아니라 루프 확장.
- 제약 생성 근거(2026-11-29 조사): 인자 JSON 제약 생성은 `llguidance`(MIT, 1.9.1, MSRV 1.87)를 쓴다. "on the order of 50μs of CPU time per token (for 128k tokenizer)", "Llguidance computes token masks on the fly and has essentially no startup cost." xgrammar은 사전 계산이 "seconds, and sometimes minutes"라 기각, bnf는 토큰 마스킹과 무관해 기각. 도구 스키마 자체 검사는 `jsonschema`(MIT, 0.63.2, MSRV 1.85.0)로 한다. 상세: [research/03-agent-loop-tools.md](../research/03-agent-loop-tools.md) '03-2·03-4 도구 호출 형식과 제약 생성' 절.
- 보정 근거(2026-11-10 리서치 직접 확인): 2609.07370 표 2·표 3 재확인 — 수치는 계획과 같고, 파서 기준 순서(펜 제거 → 중괄호 추출 → 파싱 → 이름·필수 인자 대조)도 우리 래더 ①~⑤와 같다. TSCG E4 분해(R² 0.88→0.03): 소형 모델 이득은 "압축"이 아니라 "JSON→글자 형식 변환"에서 나오고 순수 압축 이득은 0에 가깝다. 2605.26165(8K에서 JSON 스키마가 창을 넘쳐 EM 2.6% → 절감 시 +20.5pp)가 2안 프롬프트 길이 리스크를 뒷받침. 툴 역할 메시지에 레거시 `name`을 넣으면 엄격한 OpenAI 호환 프록시가 400으로 거절(hermes-agent PR #99254) → 결정 5의 `role: user` 전달이 로컬 관례에 맞음.

## 5. 다시 볼 점

- `tool_call_id` 재투입 400 함정(9자리 알파뉴머릭 규칙)은 03-4 구현에서 id 생성 규칙을 정하고, 실측 확인은 07(실사용 데이터 수집)에서 본다. llama.cpp는 32자 id를 계속 만들고(이슈 #26359 stale 닫힘·미합병), mlx-lm PR #1399(9자리 축소)도 미합병이라 생성 규칙을 우리 쪽에서 정해야 한다.
- TSCG(스키마 압축)·TOON(읽기 쪽 절감) 채택 여부는 07 실측(전환율·프롬프트 길이) 후 별도 기획으로 판단한다.
- 07 실사용에서 4x 코드 표(400·404·405·406·415·422·501)에 걸리지 않는 서버가 나오면 `auto` 감지 표를 다시 본다.
- 선언형 캐퍼빌리티(`capabilities.tools`)를 설정 칸으로 더 넓힐지는 03-4 착수 결과와 07 데이터를 보고 판단한다.
- 03-8 엔진 선정과 라이선스는 [결정 26](D26-execute-bridge-engine.md)로 마감했다.
