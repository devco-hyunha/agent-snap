# 작업 03 에이전트 루프·도구 조사

- 인덱스: [docs/RESEARCH.md](../RESEARCH.md) 03 절
- 역할: 조사 상세. 규범 정본이 아니다. 정책은 `docs/decisions/`와 `docs/DECISIONS.md`.
- 결정 대응: 실행 신뢰성·자율성은 [결정 23](../decisions/D23-execution-reliability-autonomy.md), 도구 격리·승인 보류는 [결정 24](../decisions/D24-tool-isolation-approval.md), 호출 형식 3갈래는 [결정 25](../decisions/D25-tool-call-form-combo.md), 엔진 선택은 [결정 26](../decisions/D26-execute-bridge-engine.md).
- 적용 위치는 03이 맡는 설계 책임(모듈·기능)을 가리킨다. 03 구현 코드는 이 저장소에 아직 없고, 착수 시 snap 규칙으로 새로 만든다.
- 절 순서는 세부 작업 순서(03-1 → 03-13)를 따르고, 그 뒤에 결정 근거 절을 둔다.

## 03-1 도구 인터페이스와 작은 모델 논문

확인: 2026-10-28. arxiv.org 초록 페이지를 직접 열어 제목과 내용을 확인했다.

- SWE-agent
  - 링크: [arXiv 2405.15793](https://arxiv.org/abs/2405.15793)
  - 핵심: 제목은 "SWE-agent: Agent-Computer Interfaces Enable Automated Software Engineering"이다. 언어 모델 에이전트도 사람 개발자의 IDE처럼 자기에게 맞춘 인터페이스가 필요하다고 보고, 파일 만들기·편집, 저장소 탐색, 테스트 실행을 돕는 인터페이스로 SWE-bench 12.5% pass@1을 얻었다고 한다. 초록에는 "도구 최소", "짧은 오류"라는 표현이 없으며 인터페이스 설계가 성능을 좌우한다는 데까지만 확인했다.
  - 적용 위치: `snap-core`의 도구 트레이트와 도구 7종, 도구 트레이트의 이름·설명·스키마·실행 선언, 실패를 `오류: 이유` 한 줄로 변환하는 책임.
- 에이전트 도구 설계 참고 (opencode, Codex CLI, Pi, Flue)
  - 확인: 2026-10-28.
- opencode
  - 링크: [Tools](https://opencode.ai/docs/tools/), [Permissions](https://opencode.ai/docs/permissions/)
    - 핵심: 편집 도구는 정확한 텍스트 일치를 바꾸는 방식이라고만 적혀 있고, 인자와 다중 일치 처리는 문서에 없다. grep과 glob은 ripgrep을 쓰고 `.gitignore`를 존중하며 glob은 수정 시각순으로 돌려준다. 권한은 allow, ask, deny 세 가지이고 bash는 명령 패턴(와일드카드, 마지막으로 맞는 규칙 우선)별로 정할 수 있으며 편집·쓰기·패치는 하나의 edit 권한으로 묶인다. 승인 창에서는 한 번 허용, 세션 동안 허용, 거부를 고른다.
    - 적용 위치: 명령 실행 전 사용자 확인(허용·거부 두 갈래)은 03-6의 승인자 책임. 콘솔(사람 확인 창)은 04 배치.
  - 미적용: 패턴별 자동 허용 규칙과 세션 동안 허용(범위 밖, 필요해지면 별도 작업).
- Codex CLI
  - 링크: [저장소 README](https://github.com/openai/codex), [승인과 보안](https://learn.chatgpt.com/docs/agent-approvals-security)
    - 핵심: 샌드박스 모드(read-only, workspace-write, danger-full-access)와 승인 정책(on-request, never, granular)을 따로 둔다. 샌드박스 안 명령은 묻지 않고 실행하며, 밖으로 나가거나 네트워크가 필요하면 승인을 요청한다. 승인 검토자가 기본은 사용자다. 검색-치환 편집 도구와 다중 일치 처리는 열어 본 문서에 없어 확인하지 못했다.
    - 적용 위치: 03-6의 승인자 인터페이스가 승인자 미주입 시 기다리지 않고 거부한다. 콘솔(사람 확인 창)은 04 배치.
  - 미적용: 샌드박스 격리(운영체제별 구현이 크고 범위 밖).
- Pi 코딩 에이전트
  - 링크: [coding-agent README](https://github.com/badlogic/pi-mono/tree/main/packages/coding-agent), [사용법](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/usage.md), [동작 방식](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/how-pi-works.md)
    - 핵심: 최소 하네스를 표방하며 하위 에이전트와 계획 모드를 기본에서 뺀다. 도구 호출마다 묻지 않고 샌드박스를 권한다. 시스템 프롬프트는 기본 지시와 발견한 맥락 파일로 만들고, 요청에는 도구 정의와 스킬 설명이 실리며 스킬 본문은 필요할 때 불러온다. 기본 도구 목록과 프롬프트 길이는 열어 본 문서에서 확인하지 못했다.
    - 적용 위치: 시스템 프롬프트 골격과 프롬프트 조립 책임.
  - 미적용: 승인 없이 실행하는 방식(이 프로젝트는 명령 실행에 사용자 확인을 요구).
- Flue
  - 링크: [withastro/flue](https://github.com/withastro/flue)
    - 핵심: Apache-2.0, TypeScript 에이전트 하네스다. 에이전트를 함수로 선언하고 그 안에서 모델, 샌드박스, 스킬, 도구를 조합한다. 도구는 일반 모듈에서 가져오는 타입 있는 동작이고, 샌드박스는 가상·로컬·원격 컨테이너로 바꿔 끼운다. Pi와의 관계는 열어 본 페이지에 나오지 않았다.
    - 적용 위치: 도구 트레이트(이름·설명·스키마·실행을 한 트레이트에 선언)와 도구 컨텍스트(작업 폴더·승인자 주입) 책임.
  - 미적용: 함수 선언 방식의 에이전트 정의(언어와 맞지 않음), 원격 샌드박스.

## 03-2 루프 반복 상한

확인: 2026-11-29. 아래 링크를 직접 열어 확인했다.

- Prospero
  - 링크: [skeeto/prospero docs](https://github.com/skeeto/prospero)
  - 핵심: `turn_budget` 기본 0, `task_budget` 200.
- Claude Code
  - 링크: [Interactive mode](https://code.claude.com/docs/en/interactive-mode)
  - 핵심: `--max-turns` 옵션과 `maxTurns` 설정 칸을 둔다.
- OpenCode
  - 링크: [Agents](https://opencode.ai/docs/agents/)
  - 핵심: 예시에 `steps: 8`이 있다.
- Pi
  - 링크: [agent-loop.ts 원문](https://raw.githubusercontent.com/badlogic/pi-mono/main/packages/agent/src/agent-loop.ts), [durable spec](https://raw.githubusercontent.com/badlogic/pi-mono/main/packages/durable/docs/spec.md)
  - 핵심: 핵심 루프 파일 953줄에 상한이 없다. `packages/durable`의 `AgentState.maxTurns`만 상한을 만든다. "Tool rounds one run takes at most (section 8.5); an integer, `1` or more; unset, no limit." 도달 시 종료 이유를 `turn_limit`으로 남긴다. "Stored on the conversation, like its model: children and forks inherit it."
  - 확인 못 함: `packages/agent/README.md`는 본문 0줄이라 열어도 내용이 없다.
- Codex CLI
  - 링크: [config reference](https://learn.chatgpt.com/docs/config-file/config-reference), [CLI reference](https://learn.chatgpt.com/docs/cli/reference.md)
  - 핵심: 설정 레퍼런스 5,023줄에서 `max_turn`·`max_iterations`·`turn_limit` 검색 0건. 루프 상한 키가 없다. `--limit`(type `1-20`, defaultValue `20`)은 "Maximum number of tasks to return"으로 cloud 목록 조회용이다.
  - 확인 못 함: "상한이 없다"는 공식 문구가 아니라 키가 존재하지 않는다는 검색 결과다.
- 적용 위치: 03-2 루프 상한. Pi의 `turn_limit`을 따라 상한 도달을 별도 종료 코드로 남긴다. 카운터는 런 시작 시 0으로 리셋하는 도구 라운드 단위로 잡는다.
- 미적용: Codex식 상한 키 부재(로컬 LLM 폭주 비용 감당 불가), Pi식 2단 구조(핵심 루프 무제한 + 상위 하네스 상한). snap은 하네스를 하나만 둔다.

## 03-2·03-4 도구 호출 형식과 제약 생성

확인: 2026-10-28·2026-11-29. arxiv.org 초록, 공식 문서, crates.io API를 직접 열어 확인했다.

- OpenAI 호환 형식
  - 링크: [OpenAI 함수 호출](https://developers.openai.com/api/docs/guides/function-calling), [OpenRouter 도구 호출](https://openrouter.ai/docs/guides/features/tool-calling), [Ollama 도구 호출](https://docs.ollama.com/capabilities/tool-calling)
  - 핵심: 요청의 `tools` 배열은 `type: "function"`과 `function`(`name`, `description`, JSON Schema `parameters`)이다. 응답 메시지의 `tool_calls` 각 항목은 `id`와 `function.name`, `function.arguments`(JSON 문자열)를 가지며 `finish_reason`은 `tool_calls`이다. 결과는 assistant 메시지를 기록에 덧붙인 뒤 `role: "tool"`, `tool_call_id`, `content` 메시지로 돌려준다. 한 응답에 호출이 여러 개일 수 있고 `parallel_tool_calls`를 `false`로 제한할 수 있다. OpenRouter는 `tools`를 매 요청에 넣으라고 한다. OpenAI 함수 호출 문서의 Chat Completions 기본값은 strict가 꺼져 있다. Ollama의 네이티브 API는 `arguments`가 객체이고 결과에 `tool_name`을 쓰는 등 달라서, 호환 경로(`/v1`)만 쓴다. OpenAI `platform.openai.com` API 참조(chat create)는 403으로 열리지 않았다.
  - 적용 위치: 루프가 매 요청에 `tools`를 싣고, 응답의 호출을 순서대로 실행하고, `tool_call_id`를 붙인 결과를 기록에 덧붙임. 인자 문자열 해석 책임.
- 도구 미지원 서버·모델
  - 링크: [llama.cpp 함수 호출](https://github.com/ggml-org/llama.cpp/blob/master/docs/function-calling.md), [OpenRouter 도구 호출](https://openrouter.ai/docs/guides/features/tool-calling)
  - 핵심: llama.cpp 서버는 `--jinja`와 도구를 아는 채팅 템플릿이 있어야 하고, 템플릿을 모르면 Generic 처리로 떨어져 토큰이 더 들고 효율이 낮다. `/props`의 `chat_template`, `chat_template_tool_use`로 확인할 수 있다. 극단적인 KV 캐시 양자화는 도구 호출을 해칠 수 있다. OpenRouter는 `supported_parameters=tools`로 모델을 거를 수 있다고 한다. 도구를 못 쓰는 모델이 오류를 내는지 무시하는지는 열어 본 문서 어디에도 적혀 있지 않아 확인하지 못했다.
  - 적용 위치: 4xx 응답은 루프가 도구 미지원 오류로 알린다. 03-2 T2 적용: 코드 표는 `crates/snap-core/src/consts/agent.rs`의 `TOOL_UNSUPPORTED_STATUS_CODES`(결정 25 다시 볼 점 표), 감지 로직은 `crates/snap-core/src/agent/detect.rs`. 본문 글자·`type` 판별은 쓰지 않는다. 스모크(03-13)에서 표 실측을 다시 본다.
  - 미적용: 모델 목록 메타데이터(`supported_parameters`)로 사전 판별(서버마다 없어서 공통 근거가 안 됨).
- 작은 모델의 도구 호출 신뢰성
  - 링크: [arXiv 2609.07370](https://arxiv.org/abs/2609.07370)
  - 핵심: 제목은 "Beyond Fluent Generation: A CPU Reliability Benchmark for MCP-Style Tool Calling in Sub-2B Small Language Models for Edge Deployment"이다. 2B 미만 모델 5종을 100개 과제에서 탐욕 디코딩과 샘플링으로 비교했다. 복구 파서를 거치기 전 원시 응답 1,000개 중 유효한 JSON은 5개뿐이어서 결과가 파서에 크게 좌우됐고, 샘플링에서 0.5B 모델은 72%에서 32%로 떨어졌다. 권고는 스키마 검증, 제약 생성, 최소 권한 실행, 중요한 동작의 사람 확인이다. 초록에 "재시도"는 없다.
  - 적용 위치: 인자 JSON 복구·검증 책임, 오류를 모델에 돌려 이어 가는 루프 책임, 기본 온도 0.
- 제약 디코딩·structured output
  - llguidance: [crates.io/llguidance](https://crates.io/crates/llguidance), [README](https://raw.githubusercontent.com/guidance-ai/llguidance/main/README.md) — "This library implements constrained decoding... It can enforce arbitrary context-free grammar on the output of LLM". MIT, 1.9.1, MSRV 1.87. "on the order of 50μs of CPU time per token (for 128k tokenizer)". "Llguidance computes token masks on the fly and has essentially no startup cost."
  - xgrammar: [crates.io/xgrammar](https://crates.io/crates/xgrammar) — Apache-2.0, 0.7.0. Rust 바인딩은 furiosa-ai/xgrammar-rs. "XGrammar follows an approach similar to llama.cpp... The pre-computation often runs into seconds, and sometimes minutes."
  - bnf: [crates.io/bnf](https://crates.io/crates/bnf) — MIT, 0.6.0. "A library for parsing Backus–Naur form context-free grammars". `grammar.generate()`, `parse_input`만 하고 토큰 마스킹은 하지 않는다.
  - jsonschema: [crates.io/jsonschema](https://crates.io/crates/jsonschema) — MIT, 0.63.2, MSRV 1.85.0. "A high-performance JSON Schema validator for Rust". 생성 후 검증 방식이다.
  - Python 제약 생성 3종: [Outlines](https://dottxt-ai.github.io/outlines/latest/), [SGLang structured outputs](https://docs.sglang.io/docs/advanced_features/structured_outputs), [Guidance](https://github.com/guidance-ai/guidance) — Outlines는 "guarantees structured outputs during generation", "Microseconds of overhead vs seconds of retries". SGLang은 "The model output will be guaranteed to follow the given constraints", 백엔드 3종(XGrammar 기본·Outlines·Llguidance). Guidance는 "constrain generation (e.g. with regex and CFGs)", "A JSON schema is actually a context free grammar".
  - 확인 못 함: `rustgrammar`·`jsonschema-diff`·`jsonschema-validator`·`llama-infer`·`candle-lls`는 crates.io 404·GitHub 검색 0건.
  - 적용 위치: 03-2·03-4의 인자 JSON 제약 생성에 llguidance를 쓴다. 도구 스키마 자체 검사는 jsonschema로 한다.
  - 미적용: xgrammar(사전 계산이 "seconds, and sometimes minutes"로 시작 지연 설계와 충돌), bnf(마스킹 무관), Python 3종(Python이라 코크레이트에 직접 못 넣음. 설계 근거로만 반영).

## 03-3 파일 읽기 상한과 구간 읽기

확인: 2026-11-29. 아래 링크를 직접 열어 확인했다.

- OpenCode `read` 도구
  - 링크: [Tools](https://opencode.ai/docs/tools/)
  - 핵심: 텍스트 읽기는 페이지당 "2,000 lines and 50 KiB"로 제한한다. 한 줄은 2,000자 넘게 잘린다. 큰 결과는 `offset`·`limit`으로 페이지를 넘긴다. 첨부는 PNG·JPEG·GIF·WebP·PDF를 소스 20 MiB까지 모델에 넘기고 다른 바이너리는 실패한다.
- Claude Code `Read` 도구
  - 링크: [Tools](https://code.claude.com/docs/en/tools)
  - 핵심: 한 호출은 기본 "at most 25,000 tokens"(`CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS`로 조정)이고 "refuses a whole file over 256 KB"다. 큰 파일은 `offset`·`limit`으로 페이지로 읽는다. 토큰 초과 시 "PARTIAL view notice"로 앞페이지만 주고, 256 KB 초과나 구간 읽기 초과에는 일부를 `offset`·`limit`으로 읽으라고 안내한다. PDF는 10쪽 넘으면 `pages` 파라미터로 "up to 20 pages at a time". 이미지는 128 MB 초과 거부.
  - 404 기록: `docs.claude.com/en/docs/claude-code/codingbase-tools` → 404. 대안 `code.claude.com/docs/en/tools`로 확인.
- 코드 편집 출력 형식
  - 링크: [arXiv 2604.27296](https://arxiv.org/abs/2604.27296)
  - 핵심: 제목은 "To Diff or Not to Diff? Structure-Aware and Adaptive Output Formats for Efficient LLM-based Code Editing"이다. 줄 번호 기반 일반 diff는 모델이 쓰기 어렵다고 하고, 블록·함수 단위 diff와 diff/전체 코드 선택 학습(AdaEdit)을 제안한다. 검색-치환 형식은 초록에 나오지 않아, 이 논문은 "줄 번호 diff를 피한다"는 근거로만 쓴다. 형식별 실패율 비교는 작업 06에서 한다.
  - 적용 위치: 편집 도구는 줄 번호 없이 정확한 문자열을 찾아 바꿈. 시스템 프롬프트가 이 방식을 안내.
- 적용 위치: 03-3 읽기 상한. 상한을 "페이지당 줄 수·용량" 두 축으로 두고, 초과분은 `offset`·`limit` 구간 읽기로 넘기고, 잘린 안내를 결과에 붙인다.
- 채택: OpenCode형 "페이지당 줄 수·용량" + `offset`·`limit` + 잘림 안내.
- 미적용: Claude Code `allow_large: true`(전체 읽기 허용)는 로컬 LLM 컨텍스트 상한 관리가 불명확해 기본 설계에서 기각.

## 03-3 ripgrep 성능과 `.gitignore` 기본 존중

확인: 2026-11-29. README와 GUIDE.md, man 페이지를 직접 열어 확인했다.

- 링크: [ripgrep README](https://github.com/BurntSushi/ripgrep), [GUIDE.md](https://raw.githubusercontent.com/BurntSushi/ripgrep/master/guide/src/GUIDE.md), [rg man 페이지](https://man.archlinux.org/man/extra/ripgrep/rg.1.en)
- 핵심: "By default, ripgrep will respect gitignore rules and automatically skip hidden files/directories and binary files. (To disable all automatic filtering by default, use `rg -uuu`.)" 자동 필터는 `.gitignore` 글자를 부모 폴더까지 포함해 적용하고, "Applies your ignore patterns in `.gitignore` files using a `RegexSet`."
- 성능: "Finally, high match counts also tend to both tank performance and smooth out the differences between tools": `rg the` → Line count 83499915, 6.948s(1.00x), ugrep 11.721s(1.69x), GNU grep 15.217s(2.19x). `rg -n -w '[A-Z]+_SUSPEND'` 536줄 0.082s(Intel i9-12900K 5.2 GHz), `-n` 포함 1.664s. `rg '[A-Za-z]{30}'` 6749줄 15.569s.
- 출력 상한: `-m/--max-count=NUM` "Limit the number of matching lines per file searched to NUM." `-M/--max-columns` "Limit the length of lines printed by ripgrep."(man: "ripgrep will omit lines longer than this limit in bytes. Instead of printing long lines, only the number of matches in that line is printed."), `--max-bytes NUM` "Limit how many bytes are read and searched from each file or stream... pairs well with `--max-count 1`."
- 확인 못 함: GUIDE.md에 전용 성능 절이 없다(목차는 Basics, Recursive search, Automatic filtering, Manual filtering: globs, Manual filtering: file types, Replacements, Configuration file, File encoding, Binary data, Preprocessor, Common options).
- 적용 위치: 03-3 목록·검색 도구. ripgrep 기본 동작을 그대로 쓰고 `.gitignore` 존중 설정 플래그를 두지 않는다. 출력 상한은 `-m`·`-M`·`--max-bytes` 3종. 매치 수가 큰 패턴은 성능이 매치 처리 속도에 묶인다는 근거로 모델 컨텍스트에 들어가기 전에 결과 상한으로 자른다.
- 미적용: `-uuu`(자동 필터 해제, 노출하지 않음), `--sort path`(병렬 제거로 느려질 수 있음), `--pre` 프리프로세서(GUIDE가 파일마다 프로세스를 띄워 지연이 커진다고 밝힘). opencode의 `.gitignore` 존중 관례는 같은 근거로 채택하고, 목록 도구의 고정 제외(`.git`·`target`)만 유지한다.

## 03-5 AGENTS.md 규칙 파일 주입

확인: 2026-11-11. 아래 링크를 모두 직접 열어 확인했다.

- Codex AGENTS.md
  - 링크: [agents-md 가이드](https://developers.openai.com/codex/guides/agents-md)
  - 핵심: 매 실행마다 AGENTS.md를 읽고, 루트에서 현재 폴더로 내려가며 아래쪽 파일이 앞 지침을 덮어쓰도록 아래에서 위로 이어 붙인다. 빈 파일은 무시하고 `project_doc_max_bytes`(기본 32 KiB)에 닿으면 멈춘다.
  - 적용 위치: 03-5의 AGENTS.md 읽기·표시 책임. 읽기 → 규범 뒤 원문 붙임, 상한 초과 시 길이 표시만(Codex와 잘 달리 잘라 넣지는 안 함). 읽기 실패는 화면 창구와 요청 기록 두 곳에 표시하고 파일 없음과 구분한다. 계층 우선순위는 04 배치.
- Claude Code memory
  - 링크: [memory 문서](https://code.claude.com/docs/en/memory)
  - 핵심: CLAUDE.md·AGENTS.md를 세션 시작에 컨텍스트로 읽고, 파일마다 200줄 이하를 권한다. 긴 파일은 컨텍스트를 더 소모해 순응도가 떨어진다. AGENTS.md가 있으면 CLAUDE.md는 읽지 않는다.
  - 적용 위치: 03-5 길이 표시 근거(상한 권고). 단일 파일만 읽기는 03-5가 채택.
- Cursor rules
  - 링크: [rules 문서](https://cursor.com/docs/context/rules)
  - 핵심: 규칙 내용(AGENTS.md 포함)이 모델 컨텍스트 앞머리에 들어간다. 참조 파일은 프롬프트에 인라인하지 않고 필요할 때 읽는다.
  - 적용 위치: 03-5 조립 순서(규범 → AGENTS.md, 앞머리 유지)와 Lost in the Middle(arXiv 2307.03172) 근거를 각주로 명시.
- OpenCode rules
  - 링크: [rules 문서](https://opencode.ai/docs/rules/)
  - 핵심: AGENTS.md를 프로젝트·전역에서 읽고, AGENTS.md가 있으면 CLAUDE.md는 읽지 않는다(첫 번째로 맞는 파일만 사용).
  - 적용 위치: 03-5는 루트 `AGENTS.md` 단일 파일만 읽는다.
- 관련 확인: Lost in the Middle는 arXiv 2307.03172가 맞고, 2409.10372는 이 주제와 무관한 논문이라 어떤 문서에도 인용하지 않는다.
- 미적용·04 배치로 넘김: 가장 가까운 AGENTS.md가 앞 지침을 덮어쓰는 계층 우선순위, 규칙 파일 색인·메모리.

## 03-6 승인 화면 표시

확인: 2026-11-29. 공식 문서와 저장소 원문을 직접 열어 확인했다.

- 링크: [OpenCode Permissions](https://opencode.ai/docs/permissions/), [Claude Code Permissions](https://code.claude.com/docs/en/permissions), [Codex sandboxing](https://learn.chatgpt.com/docs/sandboxing.md?surface=cli), [Gemini CLI ToolConfirmationMessage.tsx](https://github.com/google-gemini/gemini-cli/blob/f8541cf7/packages/cli/src/ui/components/messages/ToolConfirmationMessage.tsx), [Gemini CLI settings](https://geminicli.com/docs/cli/settings/)
- 핵심:
  - OpenCode 선택지 3지: "Allow once | `once` | Approve only the pending request", "Allow always | `always` | Approve it and save the tool's proposed patterns for the project", "Reject | `reject` | Reject it and every other pending permission request in that session". `resource`는 "Value being used, such as a path, command, URL, query, skill ID, or agent ID". "Tools choose the proposed saved pattern: some propose `*`, shell proposes command prefixes, web fetches propose the URL's site (such as `https://opencode.ai/*`), and skills and subagents propose their IDs."
  - Claude Code: "A permission prompt shows what Claude is about to do, followed by your options." 거절 시 "Claude Code sends your comment to Claude as the reason for the denial, and Claude continues working." 영속 저장은 `.claude/settings.local.json`.
  - Codex: "When an approval offers different scopes, such as approving once or for the session, choose the narrowest scope that lets the task continue." 모델 요구는 `sandbox_permissions` = `"require_escalated"` + justification 한 문장.
  - Gemini CLI 선택지 라벨: `Allow once`, `Allow for this session`, `Allow for this file in all future sessions`(edit), `Allow this command for all future sessions`(exec), `Modify with external editor`, `No, suggest changes (esc)`. 영속 선택지는 `security.enablePermanentToolApproval`(기본 `false`)로 켠다.
  - Codex 화면 예시(3자 실측, codex-cli 0.166.0): `Environment: local`, `Reason: The sandbox blocked the write...` + 명령 원문, 선택지 `Yes, proceed (y)` / `Yes, and don't ask again for commands that start with ... (p)` / `No, and tell Codex what to do differently (esc)`. 공식 원문 아님.
  - 확인 못 함: Codex 승인 화면 선택지의 공식 원문, Gemini CLI 승인 화면에 무엇이 표시되는지(명령 원문·경로 표시 형식)를 다룬 공식 문서 문구.
- 적용 위치: 03-6 승인 화면. 표시 항목 3종(실행 대상 원문, 승인 필요 이유 한 줄, 선택지 4지: 한 번만·이번 세션은·이 패턴은 영속·거부하고 지시). 승인 화면이 저장 규칙 문자열을 미리 보여주고 그 문자열을 그대로 설정에 쓴다.
- 미적용: 승인 화면에서 모드를 통째로 바꾸는 선택지(로컬 LLM에 classifier 없음), "Modify with external editor"(외부 프로세스 연동, 03 범위 밖).

## 03-6 Prospero 코딩 하네스 벤치마크

확인: 2026-11-02. 아래 링크를 직접 열어 확인했다. [prospero.org](http://www.prospero.org/)는 동명 디렉터리 서비스로 본 하네스와 무관하다(이름 충돌).

- Prospero (nullprogram / skeeto)
  - 링크: [nullprogram (2026-10-31)](https://nullprogram.com/blog/2026-10-31/), [skeeto/prospero](https://github.com/skeeto/prospero)(README·`docs/windows.md` 요약), [GeekNews](https://news.hada.io/topic?id=36346)
  - 핵심: 모든 작업에 deadline을 두고(Plan·`ask_user`만 무기한), 권한 미응답은 timeout으로 거부하며, 네트워크·watchdog·mailbox bound·셸 timeout 후 비동기 백그라운드와 주기 wake를 쓴다. 자식 프로세스는 트리와 함께 수명을 맞추고 Windows에서는 Job Object를 쓴다. 모델 제공자는 비내장(OpenAI Chat Completions·Anthropic Messages, INI·`env:KEY`)이며, 권한은 완전한 보안 경계가 아니라 실수·범위 상기용이다(실격리는 하네스 격리). 서브에이전트·원격 헤드리스·데스크톱 제어·패시브 렌더링·스킬/자기문서가 제품 차별점이다.
  - 적용 위치: 실행 시간 상한·승인 응답 시간 상한 책임. 실행 600초와 승인 300초의 기본값은 [결정 23](../decisions/D23-execution-reliability-autonomy.md)을 따른다. `agent` 섹션의 `run_command_deadline`과 `approval_deadline`을 설정에서 읽는다. 승인 기한까지 응답이 없으면 거부한다.
  - 본 절은 조사 기록이며 규범 정본이 아니다. 적용·금지·단계 정의의 정본은 [결정 23](../decisions/D23-execution-reliability-autonomy.md).
  - 화면과 원격 제어는 현재 범위에서 보류한다. 비대화형 승인 요청의 즉시 거부와 응답 기한이 지난 승인 요청의 거부는 결정 23에 기록했다.
  - 이미 정렬: 제공자 비내장, 권한≠완전 보안 경계(결정 24의 경량 목표).

## 03-7 프로세스 트리 종료 실측

확인: 2026-11-14. Windows 11 로컬에서 직접 확인했다. 근거 문서는 MSDN Job Objects 개요 절이고, 직접 열어 확인한 링크는 [Job Objects - Win32 apps](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)이다.

- 실측 결과(로컬 Windows, `cargo test` 재실행으로 확인):
  - `CreateJobObjectW` + `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`를 건 Job Object에 셸을 할당하면, 셸이 만든 손자(자식의 자식)가 묶음에 들어가고 트리가 함께 끝난다.
  - Job Object를 닫기만(`CloseHandle`)해도 같은 종료 동작이 나온다.
  - 손자 2단 명령(`start /b cmd /c "ping && echo leak > marker"`)로 자식·손자를 만들고, 트리를 끝낸 뒤 5초를 더 관찰해 마커 미생성을 확인했다(자식 잔존 없음).
- 그룹 밖으로 나가는 경로(Breakaway) 판정(MSDN 확인): 기본 동작은 자식이 Job Object를 상속한다. 밖으로 나가려면 Job에 `JOB_OBJECT_LIMIT_BREAKAWAY_OK`·`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK` 확장을 걸어야 한다. snap의 Job Object는 두 확장을 걸지 않는다 → Windows에서는 breakaway 경로가 막힌다(MSDN "Prevent breakaways of any kind" 절). 따라서 Windows에서 표시할 경로는 없다.
- Unix의 같은 경로는 `setsid`로 새 세션을 만든 자식에 그룹 시그널이 닿지 않는 것이다. 이 경로는 snap 책임 범위가 아니므로 시그널 범위 밖임을 시험으로 표시한다(Unix 전용).
- Job Object는 할당 이후의 하위 프로세스를 상속으로 담는다. 셸보다 먼저 Job Object를 만든다. 정리 범위는 셸과 그 하위 프로세스다.
- 03-7에서는 정리 범위를 유지하기 위해 프로세스 그룹 이탈을 허용하는 옵션(`JOB_OBJECT_LIMIT_BREAKAWAY_OK`·`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`)을 적용하지 않는다. 실행 시간이 지난 명령의 백그라운드 전환은 03-9에서 다룬다.

## 03-7 저수준 크레이트 비교

확인: 2026-12-03. 수치는 crates.io API를 직접 열어 확인했다.

- 후보 비교(직접 확인 수치):
  - `windows-sys` 0.101.0: MIT OR Apache-2.0, MSRV 1.85, 의존 1개(`windows-link`), 패키지 2.52MB. features에 `Win32_System_JobObjects`·`Win32_Foundation`·`Win32_Security` 실재. 호출은 전부 `unsafe fn`이라 `unsafe` 블록 필요.
  - `windows` 0.101.0: MIT OR Apache-2.0, MSRV 1.85, 의존 6개(`windows-core`·`windows-collections`·`windows-future`·`windows-numerics`·`windows-reference`·`windows-time`), 패키지 9.48MB. `Result` 래퍼를 주지만 `unsafe fn` 호출은 그대로 남는다.
  - `libc` 0.2.191: MIT OR Apache-2.0. Linux 그룹 시그널(`killpg`·`setpgid`·`setsid`)을 부를 수 있다. Windows Job Object는 없다.
  - `nix` 0.32.0: MIT, 의존 5개(`libc` 포함). `killpg`가 안전 API인 `Result<()>`로 나온다. Windows는 다룰 수 없다.
- 채택: `windows-sys`(Windows Job Object) + `libc`(Linux 그룹 시그널). 기각: `windows`(무게·`unsafe` 이득 미미), `nix`(Linux는 `std`의 `process_group`으로 충분), `libc` 단독 + Windows 자체 FFI(FFI 선언 부담).
- 사례 조사(직접 열어 확인한 파일만):
  - Codex CLI: [win/job.rs](https://github.com/openai/codex/blob/main/codex-rs/utils/pty/src/win/job.rs) — `winapi`로 Job Object 날호출 직접 조립. `CreateJobObjectW` → `SetInformationJobObject` → `AssignProcessToJobObject` → `NtResumeProcess` 순서. 두 갈래를 둔다: `create()`는 `KILL_ON_JOB_CLOSE | BREAKAWAY_OK`(백그라운드 보존용), `create_without_breakaway()`는 `KILL_ON_JOB_CLOSE`만(이탈 차단용). snap 03-7은 후자와 같은 경로다. `assign_process` 주석이 "할당은 이미 만들어진 하위에 소급 적용되지 않는다"로 Job Object를 셸보다 먼저 만드는 근거를 밝힌다. `JobObject`을 소유 구조체로 두고 `Drop` 정리를 별도 타입(`TerminateOnDrop`)으로 둔다.
  - Zed: [pty_info.rs](https://github.com/zed-industries/zed/blob/main/crates/terminal/src/pty_info.rs) — `windows` 크레이트(`GetProcessId`) + `libc::killpg`(SIGKILL·SIGTERM). Job Object는 안 쓴다. PTY foreground 그룹 기준.
  - gptme: [shell.py](https://github.com/gptme/gptme/blob/main/gptme/tools/shell.py) — `start_new_session=True`(POSIX)로 새 그룹을 만들고 `os.killpg`로 SIGTERM → SIGKILL. 파일 앞머리에 "POSIX만 해당, Windows에는 프로세스 그룹 승격 경로 없음"을 명시.
  - Amazon Q CLI: [execute/windows.rs](https://github.com/aws/amazon-q-developer-cli/blob/main/crates/chat-cli/src/cli/chat/tools/execute/windows.rs) — Job Object 없이 `tokio::process::Command`만. 트리 종료 코드 없음.
  - Aider: [run_cmd.py](https://github.com/Aider-AI/aider/blob/main/aider/run_cmd.py) — `subprocess` + `psutil`(부모 이름 확인용). 트리 종료 구현 없음.
  - Claude Code: [Interactive mode 문서](https://code.claude.com/docs/en/interactive-mode) — `setsid`로 빠진 자식까지 종료한다고 명시. 구현 코드는 비공개.
  - OpenCode: 조사 서브가 제시한 `packages/core/src/shell.ts`·`packages/opencode/src/shell.ts` 두 경로를 직접 열었으나 404로 확인되지 않았다. 근거로 쓰지 않는다.
- 교훈: Job Object를 쓰는 에이전트는 Codex뿐이고 그마저 날호출을 직접 조립한다. 안전 래퍼를 쓰는 에이전트는 사실상 없다. snap의 `unsafe_code = "forbid"`를 좁게 푸는 결정(결정 44)이 필요하다.
- Codex에서 얻은 추가 설계 근거: Job Object는 소유 구조체로 만들고(`Drop`에서 정리), 할당은 하위에 소급 적용되지 않으므로 셸을 세운 뒤 즉시 할당한다. snap은 breakaway를 걸지 않는 쪽(`create_without_breakaway`와 같은 플래그)을 쓴다.

## 03-7 Linux 종료 경로 조사 (PR_SET_PDEATHSIG)

확인: 2026-12-03. man-pages·std 문서·저장소 원문을 직접 열어 확인했다.

- 신호 대상: `PR_SET_PDEATHSIG`는 "부모 프로세스"가 아니라 그 자식을 만든 스레드 종료에 묶인다. 공식 매뉴얼 CAVEATS에 "the signal will be sent when that thread terminates ... rather than after all of the threads in the parent process terminate"로 명시. [PR_SET_PDEATHSIG(2const)](https://man7.org/linux/man-pages/man2/PR_SET_PDEATHSIG.2const.html) (Linux 2.1.57부터).
- 설정 해제 조건: `fork`한 자식에게는 이어지지 않음, setuid·setgid 실행과 euid·gid 변경에서 풀림. 부모 스레드와 조상 subreaper가 이미 죽은 뒤 설정하면 신호가 오지 않음.
- WSL: WSL2 커널 헤더에 `PR_SET_PDEATHSIG` 실재([WSL2-Linux-Kernel prctl.h](https://raw.githubusercontent.com/microsoft/WSL2-Linux-Kernel/427645e3/include/uapi/linux/prctl.h)). WSL1은 인사이더 빌드 15007에서 해결([microsoft/WSL#1037](https://github.com/Microsoft/BashOnWindows/issues/1037)).
- CI: GitHub Actions `ubuntu-latest` 표준 러너는 VM이고 컨테이너가 아니다([러너 레퍼런스](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)). 취소 시 스테입 진입 프로세스에 SIGINT → 7500ms 후 SIGTERM → 트리 킬([취소 레퍼런스](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-cancellation)).
- `pre_exec` 요건: `fork` 직후 자식 맥락에서 async-signal-safe만 허용. `Error::new`·`Error::other`는 할당이라 금지. [std `CommandExt`](https://doc.rust-lang.org/std/os/unix/process/trait.CommandExt.html). Codex는 `prctl` 성공 후 `getppid() != parent_pid`이면 `raise(SIGTERM)`로 스스로를 끝내는 가드를 둔다([process_group.rs](https://raw.githubusercontent.com/openai/codex/main/codex-rs/utils/pty/src/process_group.rs)).
- 스레드 재활용 위험: 멀티스레드 런타임 워커가 죽는 동안 자식이 먼저 SIGTERM으로 죽는 장애가 실제 보고됨([goose#9332](https://github.com/aaif-goose/goose/issues/9332)). snap은 셸 스폰을 스폰 스레드에서 하고, 스폰 스레드는 런타임 수명과 함께 사는 워커라 이 경로를 피한다.
- 경쟁 처리(Codex): `getpgid`→`killpg` 사이 번호 재사용을 막지 않고 `ESRCH`·`NotFound`만 조용히 삼킨다. `wait_for_process_group_exit(grace)`로 "재활용된 그룹 ID가 남는" 시간을 넘긴다(같은 파일).
- 시험 패턴 실재: 테스트 바이너리를 역할로 재실행 → 자식 PID 보고 → 부모에 SIGKILL → 자식 소멸 폴링([rightkit-process parent_death.rs](https://docs.rs/crate/rightkit-process/latest/source/tests/parent_death.rs), [goose subprocess_cleanup.rs](https://raw.githubusercontent.com/aaif-goose/goose/main/crates/goose/tests/subprocess_cleanup.rs)).
- 채택: 그룹 시그널(`killpg`)을 주 창구로 유지하고, `PR_SET_PDEATHSIG`는 보조 안전망으로만 더한다. 드롭에서는 신호를 보내지 않는다(번호 재사용 위험 제거).

## 03-8 rquickjs 실행 한도

확인: 2026-11-29. docs.rs와 GitHub 원문을 직접 열어 확인했다.

- 링크: [docs.rs/rquickjs](https://docs.rs/rquickjs/latest/rquickjs/), [Runtime 문서](https://docs.rs/rquickjs/latest/rquickjs/struct.Runtime.html), [README](https://raw.githubusercontent.com/DelSkayn/rquickjs/master/README.md), [CHANGELOG](https://raw.githubusercontent.com/DelSkayn/rquickjs/master/CHANGELOG.md)
- 핵심: 0.15.0, MIT, MSRV 1.87. 메모리 한도는 `set_memory_limit(&self, limit: usize)` — "Setting the limit to 0 is equivalent to unlimited memory. Note that is a Noop when a custom allocator is being used, as is the case for the `rust-alloc` or `allocator` features." 스택은 `set_max_stack_size` — "The default values is 256x1024 bytes." GC는 `set_gc_threshold`·`run_gc`. 시간 한도는 `set_interrupt_handler` — "If the provided closure returns true the interpreter will raise and uncatchable exception".
- 메모리 실측: `MemoryUsage = JSMemoryUsage`(26필드, `malloc_size`·`memory_used_size` 포함)를 `Runtime::memory_usage()`로 조회.
- 크기·기동: README에 "210 KiB of x86 code for a simple hello world program", "The complete life cycle of a runtime instance completes in less than 300 microseconds"(QuickJS 엔진 측 인용).
- 비동기: "As both Runtime and Context use a lock it is discouraged to use them in a async environment." → `AsyncRuntime`·`AsyncContext` 사용.
- Windows: README 표에 `x86_64-pc-windows-msvc` shipped bindings·tested 모두 예시, quickjs 지원 열은 "experimental".
- 확인 못 함: `Memory`·`MemoryLimit` 타입과 `memory` 모듈은 0.15 모듈 목록에 없다. `idle_timeout`은 `async.rs` 원문과 GitHub 코드 검색에 없다. Promise·future 왕복 비용 수치는 공식 문서에 없다.
- 적용 위치: 03-8. 메모리 상한은 `set_memory_limit(n)` 하나, 시간 상한은 `set_interrupt_handler`에 경과 시간 비교, 스택은 `set_max_stack_size(256 * 1024)` 명시. `memory_usage()`의 `malloc_size`·`memory_used_size`를 로그에 남긴다.
- 미적용: `Memory`·`MemoryLimit` 래퍼(0.15에 없음), `idle_timeout`(없음 → interrupt handler로 대체), Promise 왕복 비용 수치 근거 설계(수치 없음), `parallel` 기능("may not works as expected. Use it for your own risk."), 커스텀 얼로커(`rust-alloc`·`allocator` 기능은 `set_memory_limit`을 Noop로 만듦).

## 03-9 timeout→백그라운드 wake 설계 비교

확인: 2026-11-18. 아래 링크를 직접 열어 확인했다.

- Prospero 백그라운드 동작 (원문)
  - 링크: [docs/usage.md 원문](https://raw.githubusercontent.com/skeeto/prospero/master/docs/usage.md), [nullprogram (2026-10-31)](https://nullprogram.com/blog/2026-10-31/)
  - 핵심: 실행 중인 셸 명령이나 서브에이전트를 Ctrl+B로 job에 옮기면 부모는 새 요청을 받을 수 있고, job은 그 다음 요청에서 어떻게 끝났는지 알린다. 자식이 부모를 깨우는 통지는 wake로 들어온다. 백그라운드 호스팅은 `prospero serve` 엔진 뒤에 있다.
  - 적용: wake를 에이전트 턴 하나와 대응시키는 설계로 쓴다. 03-2의 도구 결과 전달에 wake 결과를 얹는다.
  - 미적용: GUI 트레이 아이콘·원격 헤드리스(hosts)·패시브 렌더링(PLAN 범위 밖, 경량 목표와 충돌).
- Claude Code background Bash
  - 링크: [Interactive mode](https://code.claude.com/docs/en/interactive-mode)
  - 핵심: timeout에 닿은 명령은 종료하지 않고 자동으로 백그라운드로 옮긴다. `run_in_background`는 task id를 즉시 돌려주고, 출력은 파일에 기록하고 Read로 읽는다. 종료 코드는 다음 요청에서 알린다. 프로그램 종료 시 백그라운드 작업을 정리하고, setsid로 빠진 자식도 함께 끝난다. `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS`로 끄는 토글을 두고, 시간 무제한은 대화형 세션에서다.
  - 적용: 만료 시 종료 대신 백그라운드로 옮기는 결, 프로그램 종료 시 정리, 출력을 파일에 두지 않고 wake 결과로만 넘기는 결을 03-9 설계에 반영한다.
  - 미적용: 토글로 끄는 설정(결정 23의 "03에서 항상 켜짐"과 맞지 않음), 5GB 출력 상한과 메모리 압박 정지(저사양 PC 기준, 06 후보).
- Prospero `job_timeout` 1800초 대조(`docs/windows.md`·`docs/usage.md` 요약): 03-6의 `run_limit` 600초와 크기가 다르다. 03-9는 값 자체를 바꾸지 않고, 같은 값에서 wake 경로를 더한다.
- 미적용: Claude Code식 task id 목록·별도 조회 도구(`TaskOutput`·`KillShell`), Prospero식 `jobs`·`job_status`·`cancel_job` 모델 창구. (사람이 제어하는 UI로 04 배치)

### 정지·재개 확장 검토 (2026-12-06, 읽기 전용 리서치 서브)

결론: 03-9에 정지·재개 확장이 필요 없다(결정 51). 만료 시점에는 이미 살아 있는 자식만 상태 갱신으로 등록한다.

- Windows: [Job Objects 문서](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) — 할당은 한 번이면 풀 수 없고 이후 만들어지는 자식은 기본 상속. snap은 스폰 직후 할당(결정 45)이라 만료 시점 새 등록 경쟁이 없다. `CREATE_SUSPENDED`+`NtResumeProcess`는 [Codex CLI `win/job.rs`](https://github.com/openai/codex/blob/main/codex-rs/utils/pty/src/win/job.rs)의 `spawn_background`(백그라운드 「신규 스폰」을 실행 전에 잡는 경로)에서만 쓰는 기법이다.
- Linux: [pidfd_open(2)](https://man7.org/linux/man-pages/man2/pidfd_open.2.html)는 등록 경쟁을 파일 기술자(`EPOLLHUP` 종료 감지, pid 재사용 없음)로 풀지만 이 계획에 필요한 시퀀스가 없다. [PR_SET_PDEATHSIG](https://man7.org/linux/man-pages/man2/PR_SET_PDEATHSIG.2const.html)는 정지·재개가 아니라 부모 스레드 종료 신호이고, 전용 감시 스레드 방식(결정 50)으로 스레드 재활용 위험을 해소한다.
- 사례: Prospero([nullprogram](https://nullprogram.com/blog/2026/10/31/), [docs/usage.md](https://raw.githubusercontent.com/skeeto/prospero/master/docs/usage.md))는 타임아웃에 닿은 셸 명령을 비동기 백그라운드 작업으로 전환하고 트리 전체가 함께 살고 죽는 것만 명시한다. Claude Code([Interactive mode](https://code.claude.com/docs/en/interactive-mode))도 타임아웃 시 정지 대신 자동으로 백그라운드로 옮기고 종료 시 `setsid`로 빠진 자식까지 정리한다. 둘 다 「살아 있는 채로 추적 대상만 바꾼다」 방식이고 정지·재개 절차가 없다.
- 적용: 03-9 `plan.md` `## 리서치 및 설계 근거` 절, 결정 51. 기각: 정지·재개 확장(등록 순간 경쟁이 없어 불필요).
- 다시 볼 점: 「만료 뒤에 새로 시작하는 실행」(신규 스폰을 백그라운드로 여는 경로)이 생기면 그때만 선할당 후보로 다시 연다(결정 51 다시 볼 점).

## 03-13 스모크 성공 판별 기준

확인: 2026-11-29. 공식 문서와 시험 코드를 직접 열어 확인했다.

- 링크: [llama-server README](https://github.com/ggml-org/llama.cpp/blob/HEAD/tools/server/README.md), [llama.cpp 시험 코드 utils.py](https://github.com/ggml-org/llama.cpp/blob/b8635075/tools/server/tests/utils.py), [Ollama API](https://github.com/ollama/ollama/blob/main/docs/api.md), [docs.ollama.com/api/chat](https://docs.ollama.com/api/chat)
- 핵심:
  - llama-server: `GET /health`가 503 — `{"error": {"code": 503, "message": "Loading model", "type": "unavailable_error"}}`(로딩 중), 200 — `{"status": "ok" }`(준비 완료). 자체 시험 코드는 타임아웃 루프로 200을 기다린다: "while time.time() - start_time < timeout_seconds: ... if response.status_code == 200: self.ready = True". 생성 한 발 예는 `POST /completion`에 `"n_predict": 128`.
  - 생성 성공 필드: `"content"`, `"tokens_predicted": 8`, `"stop_type": "limit"`, chat은 `"finish_reason": "length"`.
  - Ollama: `POST /api/chat`, `GET /api/tags`, `GET /api/version`. 성공 시 통계 필드 `total_duration`·`load_duration`·`prompt_eval_count`·`eval_count`. 응답은 `done: true`, `done_reason: stop`.
  - 확인 못 함: "smoke test"라는 이름의 전용 절차·용어 정의는 공식 문서에 없다.
- 적용 위치: 03-13 스모크. 2단계로 가른다. (1) 준비: `/health`가 200 `{"status":"ok"}`일 때까지 타임아웃 루드로 대기(503은 실패 아님). (2) 생성: 짧은 고정 프롬프트로 1발 생성하고 content가 비지 않고 `tokens_predicted > 0`이며 `finish_reason`(또는 `done_reason`)이 `stop`이면 성공.
- 미적용: `stop_type: "limit"`·`finish_reason: "length"`(토큰 상한 도달이라 성공 판별에서 제외), 성능 수치(`total_duration` 등).

## 03-10 승인 규칙 테이블 설계

확인: 2026-11-29. 공식 문서를 직접 열어 확인했다.

- 링크: [Claude Code Permissions](https://code.claude.com/docs/en/permissions), [OpenCode Permissions](https://opencode.ai/docs/permissions/), [Codex 승인과 보안](https://learn.chatgpt.com/docs/agent-approvals-security), [Codex sandboxing](https://learn.chatgpt.com/docs/sandboxing.md?surface=cli), [Codex config reference](https://learn.chatgpt.com/docs/config-file/config-reference)
- 핵심: 규칙을 3열로 쪼갠다. (1) `action`(무엇을), (2) `resource`(어디에·무엇을 대상으로), (3) `effect`(allow/ask/deny).
  - Claude Code: "Rules are evaluated in order: deny, then ask, then allow. The first match in that order determines the outcome, and rule specificity doesn't change the order." "An allow rule can't carve an exception out of a deny rule." 규칙 형태는 `Tool` 또는 `Tool(specifier)`. "Permission rules are enforced by Claude Code, not by the model."
  - OpenCode: "OpenCode combines rules in order and uses the last match." "Any `deny` denies the operation; otherwise any `ask` asks; otherwise the operation is allowed." 규칙에 없으면 기본 `ask`. 하드 디니는 "turns `allow` or `ask` into `deny` and never grants access".
  - Codex: "Sandbox mode: What Codex can do technically / Approval policy: When Codex must ask you before it executes an action"으로 2축. 조합 예는 `danger-full-access` + `never`, `workspace-write` + `on-request`. `approval_policy`에 `granular` 5분할(sandbox_approval·rules·mcp_elicitations·request_permissions·skill_approval). `<writable_root>/.git`은 재귀 읽기 전용.
- 적용 위치: 03-10 규칙 테이블. 3열 구조, 판정 순서는 `deny → ask → allow` 첫 매칭. 규칙 표(effect)와 권한 경표(쓰기 가능 경로·네트워크)를 분리한다. 예외는 규칙 순서가 아니라 레이어(기본 → 전역 → 작업자 → 하드 디니)로만 허용한다.
- 미적용: OpenCode식 마지막 규칙 우선, Claude Code식 `Tool(param:value)` 파라미터 매칭, Codex `granular` 5분할(snap에 MCP·skill이 없음).

## 03-11 웹 도구와 네트워크 승인

확인: 2026-11-29. 아래 링크를 직접 열어 확인했다.

- OpenCode 웹 도구
  - 링크: [Tools](https://opencode.ai/docs/tools/), [Permissions](https://opencode.ai/docs/permissions/)
  - 핵심: `webfetch`는 HTTP·HTTPS URL 하나를 markdown(기본)·text·html로 얻고 `timeout`은 120초까지. HTML·평문·JSON·XML 같은 텍스트 응답만 받고 이미지·바이너리는 받지 않는다. 큰 출력은 잘라 쓰고 전문은 관리 저장소에 둔다. 권한 자원은 요청 URL, `websearch`는 쿼리. 규칙은 action·resource·effect 세 문자열이고 `allow`·`deny`·`ask`, 규칙에 없으면 기본 `ask`, 마지막 규칙 우선. 승인 선택지는 `once`·`always`·`reject`.
- Codex CLI 네트워크·승인
  - 링크: [승인과 보안](https://learn.chatgpt.com/docs/agent-approvals-security.md), [권한](https://learn.chatgpt.com/docs/permissions.md)
  - 핵심: 기본은 네트워크 접근이 꺼져 있다. `sandbox_mode = "read-only"`·`workspace-write`, `approval_policy = "on-request"`. 작업 폴더 밖 편집·네트워크 필요 명령은 승인을 요청한다. `network_access = true`(기본 `workspace-write`에서는 꺼짐). `web_search = "cached"`(기본)·`"disabled"`·`"live"`. 도메인 규칙은 네트워크 프록시가 활성일 때만 강제. `permissions..network.enabled` 기본 `false`.
  - 404 기록: `learn.chatgpt.com/docs/configure-network-access.md` → 404. 대안 `agent-approvals-security.md`로 확인.
- 적용 위치: 03-11 웹 도구. (1) 기본 네트워크 차단, (2) 웹 읽기 `markdown` 변환·큰 출력 잘라쓰기, (3) URL 단위 승인(기본 `ask`), (4) 웹 검색 캐시·라이브·비활성 3단.
- 미적용: Codex `network_proxy` 도메인 프록시 자체(소켓·SOCKS5·업스트림 프록시)는 로컬 단일 사용자용이라 범위 과다로 기각.

## 03-11 체크포인트 저장 구조

확인: 2026-11-29. 공식 문서와 저장소 원문을 직접 열어 확인했다.

- 링크: [Claude Code Checkpointing](https://code.claude.com/docs/en/checkpointing), [Claude Code 디렉터리](https://code.claude.com/docs/en/claude-directory), [Gemini CLI Checkpointing](https://geminicli.com/docs/cli/checkpointing/), [Aider git 연동](https://aider.chat/docs/git.html), [Aider commands.py](https://github.com/Aider-AI/aider/blob/main/aider/commands.py)
- 핵심:
  - Claude Code: 단위 "Every prompt you send that starts a turn creates a new checkpoint". 보존 "the 100 most recent checkpoints in a session". 정리 "by default about 30 days after the session last saved one ... set `cleanupPeriodDays`". 위치 `~/.claude/file-history/<session-id>/`. 되돌리기 3범위: "Restore code and conversation / Restore conversation / Restore code". 한계: "A file that only Bash commands changed isn't tracked and stays as it is."
  - Gemini CLI: 단위 "When you approve a tool that modifies the file system (like `write_file` or `replace`), the CLI automatically creates a 'checkpoint.'" 구성 3종: 그림자 git 저장소 `~/.gemini/history/<project_hash>`, 대화 기록, 트리거한 도구 호출. JSON 위치 `~/.gemini/tmp/<project_hash>/checkpoints`. 파일명 형식 `2025-06-22T10-00-00_000Z-my-file.txt-write_file`.
  - Aider: "Whenever aider edits a file, it commits those changes with a descriptive commit message." `/undo` = "Undo the last git commit if it was done by aider". 구현은 `git checkout "HEAD~1", file_path` + `git reset --soft HEAD~1`. 가드: "The last commit has already been pushed to the origin. Undoing is not possible."
- 적용 위치: 03-11 체크포인트. 저장 단위는 프롬프트(턴) 단위. 저장 내용은 파일 스냅샷 + 대화 + 트리거한 도구 호출 3종. 그림자 git 저장소로 프로젝트 git과 분리한다. 되돌리기는 3범위(코드+대화 / 대화만 / 코드만).
- 미적용: Aider식 프로젝트 git 커밋(하네스 6원칙 3번과 충돌), Claude Code식 편집 도구 파일만 추적(Bash 변경 누락 → 트리 전체 스냅샷으로 대체).

### 03-11 체크포인트 저장 위치 결정(방향 1안: 작업 폴더 밖 전역 경로)

확정: 2026-12-07. 리뷰 지적 1"체크포인트 저장 위치"의 비교 검토 결과를 여기에 남긴다.

- 확정: 저장 위치는 "작업 폴더 밖 전역 경로"다. 그림자 저장소는 사용자 홈 아래 전역 경로에 만들고, 프로젝트별(작업 폴더 절대 경로의 해시)로 폴더를 나눈다. 제품 기준 위치는 "설정 폴더(`config_dir`) 아래 `checkpoints`"이고, 제품에서 `config_dir`가 사용자 홈 아래 전역 경로(Windows `%APPDATA%\snap`, 리눅스 `~/.config/snap`)이므로 결과도 전역 경로가 된다. 시험은 임시 폴더를 `config_dir`로 주입하므로 실제 사용자 홈에 쓰지 않는다.
- 근거 1(주류 관행): Claude Code는 `~/.claude/file-history/<session-id>/`, Gemini CLI는 `~/.gemini/history/<project_hash>`(그림자 git 저장소)·`~/.gemini/tmp/<project_hash>/checkpoints`(JSON). 둘 다 "작업 폴더 밖 전역 경로"다. 위 "핵심" 절의 원문 확인이 그대로 근거가 된다.
- 근거 2(오염 방지): "방향 B(작업 폴더 자체가 그림자 저장소)"는 프로젝트 저장소가 있는 폴더에서 사용자 브랜치·인덱스를 직접 오염함이 코드 확인(`shadow.rs`의 `add`/`commit`/`checkout`이 같은 `.git`의 인덱스·`HEAD`를 움직임). "방향 1안"은 "프로젝트 저장소 폴더에 아무것도 쓰지 않는" 구조라 무접촉이 구조적으로 성립한다.
- 프로젝트 식별 방법(코드·문서 기록): 전역 기본 폴더 아래 "프로젝트별 폴더" 이름 형식은 `project-<작업 폴더 이름>-<해시>`다. 해시는 작업 폴더 절대 경로를 FNV-1a 64비트로 돌린 16자리 16진수이고, 계산 정본은 `crates/snap-core/src/config/checkpoint_paths.rs`의 `hash_path`다. 작업 폴더 경로는 먼저 정규화(`location.rs`)해서 심볼릭 링크·`..`가 해시를 갈라르지 않게 한다.
- 무접촉 배선: `record.rs`·`restore.rs`가 `context.working_dir` 대신 전역 그림자 저장소 경로를 쓴다(`location.rs`의 `shadow_dir_for`가 한곳 정본). `shadow.rs`는 "그림자 저장소"와 "되돌릴 작업 폴더"를 분리된 인자로 받고, `git` 명령은 그림자 저장소 안에서 실행하되 대상 파일만 `--work-tree`로 작업 폴더를 가리킨다. 인덱스·고정 가지·`HEAD`는 그림자 저장소 안에 있다.
- 미적용: 작업 폴더 안 숨김 폴더(현 상수 `CHECKPOINT_DIR_NAME`의 원래 의도)는 "작업 폴더 밖 전역 경로"로 대체했다. 프로젝트 저장소 폴더 안에 그림자 저장소를 두는 방식(방향 B)은 위 오염 확인으로 기각했다.

### 03-11 웹 검색 백엔드 결정(기본 없음, 사용자가 고름)

확정: 2026-12-07. 무료·로컬 원칙에 맞는 웹 검색 백엔드를 고르다 사용자 선택으로 확정했다.

- 확정: 기본 백엔드는 없다. 설정에 검색 주소를 넣으면 그 셀프호스트 검색으로 켜지고, 검색 서비스 주소를 설정에 넣고 그 서비스의 키를 함께 넣으면 그 외부 서비스로 켜진다. 주소는 코드에 두지 않고 전부 설정으로 받는다(오버레이의 엔드포인트 주소 코드 금지). 둘 다 없으면 도구는 목록에 뜨되 호출 시 "웹 검색을 쓸 수 없습니다"를 돌려준다.
- 구조 근거(오픈코드 관행): 오픈코드는 도구 이름과 계약(질의 → 결과 목록)을 고정하고 뒤에 붙는 백엔드만 고르는 구조다. 공급자 5종(Exa·Firecrawl·Parallel·Tavily·TinyFish) 중 고르거나 자동 전환하고, 로컬 모델이면 구버전에서 도구가 숨겨진 문제를 "기본 활성 + 끌 때만 설정"으로 고쳤다([Web search](https://opencode.ai/docs/websearch/), [이슈 #44307](https://github.com/anomalyco/opencode/issues/44307), [PR #45472](https://github.com/anomalyco/opencode/pull/45472)). 서드파티 플러그인이 같은 도구 뒤에 셀프호스트 검색·덕덕고를 넣는 흐름도 관행이다.
- 무료·로컬 검증: 유료 검색 API는 무료 크레딧 소진 시 402로 막히고 카드를 요구해 무료 원칙과 충돌한다. Exa 익명 한도는 일당 약 50건 수준으로 실사용에 부족하다. 셀프호스트 검색은 소프트웨어가 무료지만 사용자가 직접 띄우고 유지보수해야 한다.
- 미적용 1(유료 API 기본): 무료·로컬 원칙과 충돌. Exa 익명 한도가 좁고, 브이브이는 카드 등록을 요구한다.
- 미적용 2(검색 사이트 자동 요청): `robots.txt`가 자동 접근을 금지하고, 데이터센터 주소는 캡차·403이 잦으며, 자동 조작 신호가 걸리면 결과 대신 거부 페이지가 나온다.
- 미적용 3(브라우저 자동화): 자동화 크레이트 필수 의존이 15~19개라 크레이트 0개 추가 원칙과 충돌하고, 프로그램이 수백 MB급이며, 로컬 소형 모델의 브라우저 조작 성공률이 낮고(3B급 32%), 클릭·입력이 쓰기 동작이라 승인 판별이 모호하다. 03-11 비범위에도 이미 브라우저 자동화가 있다.
- 적용 위치: 03-11 웹 검색 도구. 도구 계약은 고정, 백엔드는 설정으로 고름, 기본은 없음.
- 주소 설정화(확정 2026-12-07): 외부 검색 서비스 주소도 코드 상수로 두지 않고 설정으로 받는다. 오버레이가 엔드포인트 주소를 코드에 넣지 금지하고 예외는 자동 발견 기본 주소 2종뿐이라, 코드 상수(`SEARCH_SERVICE_URL`)는 그 예외에 없어 기각했다. 대안인 "주소 상수를 새 결정으로 허용"과 "외부 서비스 경로 제외"도 함께 고려했지만, 주소까지 설정으로 받는 쪽이 기존 규칙을 새 예외 없이 지키고 "사용자가 고르는 백엔드" 설계와 정확히 맞아 채택했다. 명세 문구는 "키만 넣고 켜진다"에서 "주소와 키를 넣고 켜진다"로 갱신했다.

## 03-12 훅·MCP 확장 지점

확인: 2026-11-29. 아래 링크를 직접 열어 확인했다.

- Claude Code 훅
  - 링크: [Hooks](https://code.claude.com/docs/en/hooks)
  - 핵심: JSON 설정 파일의 `"hooks"` 키에 "이벤트 → matcher → handler" 3중 구조로 선언한다. 선언은 `~/.claude/settings.json`·`.claude/settings.json`·`.claude/settings.local.json`·`hooks/hooks.json`. 세션 단위 `SessionStart`·`SessionEnd`, 턴 단위 `UserPromptSubmit`·`Stop`, 루프 내 모든 도구 호출 `PreToolUse`·`PostToolUse`. `PreToolUse`는 도구 호출 전에 막을 수 있다. 명령 훅은 stdin으로 JSON을 받고 종료 코드로 결과를 전한다. `"disableAllHooks": true`로 끄는다.
- Codex CLI 훅
  - 링크: [Hooks](https://learn.chatgpt.com/docs/hooks.md)
  - 핵심: `hooks.json` 또는 `config.toml`의 `[hooks]`(`[[hooks.PreToolUse.hooks]]`)로 선언. 턴 중 `PreToolUse`·`PermissionRequest`·`PostToolUse`·`UserPromptSubmit`·`Stop`, 모델 요청마다 `PreModelRequest`·`PostModelRequest`, 중단 시 `Interrupt`. `timeout` 생략 시 대부분 600초, `SessionEnd`·`Interrupt`는 기본 1초. `command`·`mcp_tool` 핸들러 지원. 비관리 훅은 신뢰 승인 필요.
- OpenCode 훅: 확인 못 함. 공식 문서(tools·permissions)에 훅 이벤트 선언 칸·이벤트 표가 없다.
- MCP 서버 선언
  - 링크: [Claude Code MCP](https://code.claude.com/docs/en/mcp), [OpenCode MCP](https://opencode.ai/docs/mcp-servers/), [Codex MCP](https://learn.chatgpt.com/docs/extend/mcp.md), [MCP 규격](https://modelcontextprotocol.io/specification/2025-06-18)
  - 핵심: Claude Code는 프로젝트 루트 `.mcp.json`의 `mcpServers`, 스코프 `local`·`project`·`user`. OpenCode는 `opencode.jsonc`의 `mcp.servers.<name>`, `type` `local`(command)·`remote`(url), `timeout`(실행 12시간). Codex는 `config.toml`의 `[mcp_servers.<name>]`(`command`·`args`·`url`), `tool_timeout_sec` 기본 60, `default_tools_approval_mode` = `auto`·`prompt`·`writes`·`approve`. 규격은 클라이언트가 stdio 서버를 서브프로세스로 실행, Streamable HTTP는 엔드포인트 하나.
- 적용 위치: 03-12 훅·MCP. 훅은 "이름 있는 이벤트 → 필터 → 핸들러" 3중 구조, 선언 파일은 프로젝트 설정 파일 하나, 최소 이벤트 5종(`SessionStart`·`UserPromptSubmit`·`PreToolUse`·`PostToolUse`·`Stop`). MCP는 stdio(`command`·`args`·`env`)·원격(`url`) 두 형태, 서버별 도구 승인 모드 4종.
- 미적용: Claude Code HTTP·프롬프트·서브에이전트 훅 핸들러, Codex `requirements.toml` 관리 정책, OpenCode Code Mode 전용 MCP 노출(03 범위 밖).

## 03-12 심볼 탐색 라이브러리

확인: 2026-11-29. crates.io API와 GitHub API를 직접 열어 확인했다.

- 링크: [crates.io/tree-sitter](https://crates.io/crates/tree-sitter), [tree-sitter.github.io](https://tree-sitter.github.io/tree-sitter/), [crates.io/tree-sitter-highlight](https://crates.io/crates/tree-sitter-highlight), [crates.io/syntect](https://crates.io/crates/syntect), [crates.io/codeindex](https://crates.io/crates/codeindex), [rust-analyzer 저장소](https://github.com/rust-lang/rust-analyzer)
- 핵심:
  - tree-sitter: MIT, 0.27.2, MSRV 1.90, 최근 다운로드 25,542,363, 27,611 스타, pushed 2026-11-28. 언어별 파서 23종(Agda, Bash, C, C++, C#, CSS, ERB/EJS, Go, Haskell, HTML, Java, JavaScript, JSDoc, JSON, Julia, OCaml, PHP, Python, Regex, Ruby, Rust, Scala, TypeScript, Verilog). 런타임은 "pure C11", "dependency-free".
  - tree-sitter-highlight: MIT, 0.27.2. "Library for performing syntax highlighting with Tree-sitter" → 심볼 탐색용 아님.
  - syntect: MIT, 5.3.0. "library for high quality syntax highlighting and code intelligence using Sublime Text's grammars" → 파서 없음.
  - rust-analyzer: 본체는 Apache-2.0, "A Rust compiler front-end for IDEs", 17,021 스타, 저장소 크기 127,450 KB. crates.io 자리는 0.0.1·설명 "TBD"·코드 7줄(자리표시). Rust 단일 언어.
  - codeindex: MIT, 0.2.5, MSRV 1.96, 최근 다운로드 44, 11 스타, 생성 2026-11-21. "Local code and Markdown search for coding agents", 키워드 bm25·code-search.
  - 확인 못 함: `synt`·`tree-sitter-sitter`·`swissscout`는 crates.io 404·GitHub 검색 0건.
- 적용 위치: 03-12 심볼 도구. tree-sitter 0.27.2를 1순위로 두고 언어별 파서 크레이트(`tree-sitter-rust`, `tree-sitter-javascript` 등)를 추가하는 구조.
- 미적용: tree-sitter-highlight(하이라트 전용), syntect(하이라트 전용), rust-analyzer(Rust 전용 + crates.io 라이브러리 없음 → LSP 경유 옵션만), codeindex(생성 2026-11-21·11 스타·MSRV 1.96 → 채택 보류, BM25 인덱스는 심볼 탐색과 목적 다름).

## 결정 23 근거: 자동화 단계·체크포인트·무인 옵션 검토

확인: 2026-11-02.

- 링크: Prospero 절, opencode allow/ask/deny, 문 유형·자율성 단계, [결정 23](../decisions/D23-execution-reliability-autonomy.md)
- 비교: (1) 무인 on/off 토글 — 단순하나 체크포인트·허용 범위가 뭉개짐. (2) 체크포인트만 — 사람 간섭 지점은 명확하나 Prospero식 무인 옵션이 없음. (3) 자동화 단계(L1~L3)+단계 안 체크포인트 — 기본은 L1, 이후 L3를 옵션으로 켤 수 있음.
- 적용 위치: [결정 23](../decisions/D23-execution-reliability-autonomy.md), `docs/plans/03-agent-loop-tools.md`(신뢰성·승인자 주입). L2·L3 설정 UI/키는 06 이후 기획.
- 본 절은 조사 기록이며 규범 정본이 아니다. 적용·금지·단계 정의의 정본은 [결정 23](../decisions/D23-execution-reliability-autonomy.md).
- 미적용(지금): L2·L3 구현, 기본 무인.

## 결정 24 근거: 코딩 에이전트별 승인·되돌리기·샌드박스 비교

확인: 2026-10-30. 아래 링크는 모두 직접 열어 확인했다.

- 링크: [Claude Code 권한](https://code.claude.com/docs/en/permissions), [Claude Code 체크포인트](https://code.claude.com/docs/en/checkpointing), [Claude Code 샌드박스](https://code.claude.com/docs/en/sandboxing), [Codex 승인과 보안](https://learn.chatgpt.com/docs/agent-approvals-security), [Gemini CLI 샌드박스](https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/sandbox.md), [Gemini CLI 체크포인트](https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/checkpointing.md), [Aider git 연동](https://aider.chat/docs/git.html), [OpenHands 보안](https://docs.openhands.dev/sdk/guides/security), [Goose 권한](https://goose-docs.ai/docs/guides/managing-tools/goose-permissions/)
- 핵심
  - Claude Code: 파일 쓰기와 셸 모두 기본 승인이다. 작업 폴더 안 편집을 자동 허용하는 모드가 있다. 프롬프트마다 체크포인트를 남기지만 셸로 바뀐 파일은 복원하지 않는다. 샌드박스는 기본 꺼짐이고 네이티브 Windows는 지원하지 않는다.
  - Codex CLI: 작업 폴더 안 쓰기는 승인 없이, 폴더 밖과 네트워크는 승인한다. 샌드박스가 쓰기를 작업 폴더로 제한하고 `.git` 등은 읽기 전용이다. 내장 되돌리기는 문서에서 확인하지 못했다.
  - Gemini CLI: 체크포인트(기본 꺼짐)와 여러 샌드박스 방식이 있고, Windows 네이티브 방식은 낮은 무결성 수준을 쓴다.
  - Aider: 편집마다 git 자동 커밋, 편집 전 미커밋 변경을 먼저 커밋, 직전 커밋 되돌리기를 한다.
  - OpenHands: 위험한 행동만 승인하는 정책을 고를 수 있고 Docker 격리가 기본이다.
  - Goose: 기본은 전부 자동이고, 쓰기 도구만 승인받는 모드가 있다.
  - 공통: 파일 쓰기 승인 여부는 갈리고, 승인을 받지 않는 쪽은 되돌리기나 샌드박스로 보완한다. git이 추적하지 않는 파일을 따로 다루는 곳은 확인하지 못했다.
- 적용 위치: [결정 24](../decisions/D24-tool-isolation-approval.md) 판단 근거.
- 미적용: 각 에이전트의 샌드박스 구현(Docker, WSL, 별도 프로그램, 플랫폼 의존은 snap의 경량 목표와 맞지 않음).

## 결정 24 근거: 에이전트 도구의 일방향/양방향 문 분류

확인: 2026-10-30. 네 링크 모두 직접 열어 확인했다.

- 링크: [Mental Models in the Agentic Era](https://productmindset.substack.com/p/mental-models-in-the-agentic-era), [Amazon 2015 주주서한](https://www.sec.gov/Archives/edgar/data/1018724/000119312516530910/d168744dex991.htm), [Replit 운영 DB 삭제 보도(The Register)](https://www.theregister.com/software/2025-07-21/vibe-coding-service-replit-deleted-production-database/719783), [Building effective agents(Anthropic)](https://www.anthropic.com/research/building-effective-agents)
- 핵심: 행동을 되돌릴 수 있는지로 나눈다. 읽기·요약·초안은 승인 없이 실행하고, 지출·발송·삭제·게시처럼 되돌릴 수 없는 행동은 모두 승인 게이트를 거친다. 근거는 베이조스 2015년 주주서한의 Type 1/Type 2 결정과 Replit 운영 DB 삭제 사례이며, 사례는 당사자 주장을 전한 보도다. 자율성은 제안, 초안, 승인 후 실행, 실행 후 보고의 단계로 두고 신뢰가 쌓이면 올린다. Anthropic 글은 체크포인트에서 사람 피드백과 중단 조건을 권하지만 단계 정의는 없다.
- 적용 위치: 작업 03의 도구 승인 정책(도구별 문 유형 분류). 구체적 분류는 격리 방식이 정해진 뒤 03 기획에 반영한다([결정 24](../decisions/D24-tool-isolation-approval.md)).
- 미적용: "도구를 문 유형으로 나누면 권한 구조의 80%가 정해진다"는 수치(원문에 근거 없음), 자율성 단계 확대(04 실사용 뒤 판단).

## 설정·키 위치와 비밀 파일 차단

확인: 2026-10-28.

- opencode
  - 링크: [Config](https://opencode.ai/docs/config/), [Providers](https://opencode.ai/docs/providers/), [Permissions](https://opencode.ai/docs/permissions/)
  - 핵심: 전역 설정은 `~/.config/opencode/opencode.json`이고 프로젝트의 `opencode.json`과 병합한다. 키는 `~/.local/share/opencode/auth.json`에 두거나 설정에서 `{env:}`, `{file:}`로 참조한다. 권한 기본값은 `*.env`, `*.env.*` 읽기에 승인을 요청하고 `*.env.example`은 허용한다.
- Codex CLI
  - 링크: [config 기본](https://learn.chatgpt.com/docs/config-file/config-basic), [인증](https://learn.chatgpt.com/docs/auth)
  - 핵심: `~/.codex/config.toml`을 읽고, 신뢰한 프로젝트의 `.codex/config.toml`만 불러온다. 키는 `~/.codex/auth.json` 또는 운영체제 자격 증명 저장소에 둔다.
- Claude Code
  - 링크: [Settings](https://code.claude.com/docs/en/settings), [Authentication](https://code.claude.com/docs/en/authentication), [Security](https://code.claude.com/docs/en/security), [Permissions](https://code.claude.com/docs/en/permissions)
  - 핵심: 설정은 `~/.claude/settings.json`과 프로젝트의 `.claude/settings.json`, `settings.local.json`이다. 키는 환경 변수 또는 자격 파일로 받는다. `Read(./.env)` 같은 읽기 거부 규칙이 있지만 `grep -r` 같은 명령은 막지 못한다고 문서에 밝혀 두었다.
- aider
  - 링크: [.env](https://aider.chat/docs/config/dotenv.html), [aider.conf.yml](https://aider.chat/docs/config/aider_conf.html)
  - 핵심: `.aider.conf.yml`과 `.env`를 홈, git 루트, 현재 폴더 순으로 읽고 나중에 읽은 것이 우선한다.
- 사용자 설정 폴더 관례
  - 링크: [dirs::config_dir](https://docs.rs/dirs/latest/dirs/fn.config_dir.html), [XDG Base Directory](https://specifications.freedesktop.org/basedir/latest/)
  - 핵심: Windows는 Roaming AppData, 리눅스는 `$XDG_CONFIG_HOME` 또는 `$HOME/.config`이다. XDG 값이 상대 경로면 무시한다.
- 적용 위치: 사용자 설정 폴더, `AGENT_SNAP_CONFIG_DIR`, 파일 도구의 비밀 파일 차단. 설정 파일과 자격 파일 분리는 02에서 끝났다. 03-3 T3·T4에서 차단 규칙 한곳 정본은 `crates/snap-core/src/consts/guard.rs`의 `BLOCKED_FILE_NAMES`·`BLOCKED_NAME_PREFIX`, 이름 검사는 `crates/snap-core/src/tools/guard/secret.rs`의 `is_blocked_file`, 보행 제외는 `crates/snap-core/src/tools/walk.rs`의 `is_excluded`. `.env`·`.env` 접두는 차단(deny)으로 두고 `.env.example`도 현행 차단한다.
- 미적용: 프로젝트별 덮어쓰기(지금 필요 없음), `dirs` 크레이트(표준 라이브러리로 충분), macOS `Library/Application Support`(Windows 우선, 다른 에이전트도 홈 아래 폴더를 씀), OpenCode형 승인 요청(ask). snap은 차단으로 두고 승인 화면은 03-6.

## 멀티 세션·서브세션 기능 비교 (타 에이전트)

확인: 2026-11-07. 공식 문서와 저장소 원문을 직접 열었다. Prospero는 README 페이지 본문이 비어 있어 같은 저장소의 `docs/usage.md` 원문과 저자 블로그로 확인했다.

- Claude Code
  - 링크: [Sub-agents](https://code.claude.com/docs/en/sub-agents), [Sessions](https://code.claude.com/docs/en/sessions), [Agents](https://code.claude.com/docs/en/agents), [Agent teams](https://code.claude.com/docs/en/agent-teams)
  - 핵심: 서브에이전트는 빈 컨텍스트에서 부모가 만든 위임 문맥만 받고 요약만 돌려준다. 포크(fork)만 부모 대화 전체를 상속한다. 에이전트 팀의 mailbox와 cross-session messaging이 세션 간 전달을 맡는다. `claude --continue`·`--resume`·`/resume`·`/clear`·`/compact`가 있다.
  - snap 관련: 서브 세션 열기와 부모-자식 전달은 04 범위 확장 항목이다. 03의 단발 run에는 들어가지 않는다.
- Cursor
  - 링크: [Subagents](https://cursor.com/docs/subagents), [CLI overview](https://cursor.com/docs/cli/overview), [Agent overview](https://cursor.com/docs/agent/overview)
  - 핵심: Task 도구로 서브에이전트를 열고, 부모가 프롬프트에 필요한 정보를 담아 보낸 뒤 결과만 받는다. CLI는 `agent resume`·`--continue`, 사이드 채팅(`/.side`)로 부모를 숨은 참고용으로 쓴다.
- Codex CLI
  - 링크: [CLI reference](https://learn.chatgpt.com/docs/cli/reference.md)
  - 핵심: `codex resume --last`·`codex fork`·세션 저장(기본 `~/.codex`)을 지원한다. `codex queue --thread <id> --message`로 이미 열린 세션에 메시지를 보낸다.
- Prospero
  - 링크: [docs/usage.md 원문](https://raw.githubusercontent.com/skeeto/prospero/master/docs/usage.md), [저자 블로그](https://nullprogram.com/blog/2026-10-31/)
  - 핵심: 서브에이전트가 부모를 깨우는 통지로 보고하고, `send_message`와 `@세션 지목`으로 세션 간 대화를 한다. `/compact`·`/side`·`/fork`가 있고, 폴더 없는 대화("No folder")로 프로젝트와 무관한 대화도 한다.
- Gemini CLI·OpenCode·Antigravity
  - 링크: [Gemini CLI subagents](https://github.com/google-gemini/gemini-cli/blob/main/docs/core/subagents.md), [Gemini CLI session management](https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/session-management.md), [OpenCode agents](https://opencode.ai/docs/agents/)
  - 핵심: 서브에이전트(격리 컨텍스트)와 세션 이어가기를 지원한다. OpenCode는 `mode: subagent`로 자식 세션을 새로 열고 `--continue`·`--session`·`--fork`로 이어간다. Gemini는 `/resume` 체크포인트가 있다. Antigravity는 공식 문서가 없어 Google 블로그 기준으로 서브에이전트 위임과 새 주제별 새 채팅 안내만 확인했다.
- 공통 소견: 새 세션 열기와 브리프 전달을 한 개의 명령으로 묶은 도구는 없다. 새 세션은 `prospero DIR`, `/clear`로 열고, 브리프는 `send_message`(Prospero), `codex queue`, Claude Code의 `@` 세션 지목으로 따로 보낸다.
- 적용 제안(승인 대기): 서브 세션 열기, 부모→자식 중간 지시, 자식→부모 보고, 세션 간 대화, 사이드 대화, 새 세션 + 브리프 전달은 03 범위 밖이고 04(세션 저장·지목 호출) 위에 얹는 확장이다. 하네스의 delegation-brief 포인터 샌드위치가 브리프 전달 규격 정본이므로 제품 규칙으로 옮긴다.
- 미적용: Prospero식 GUI·데스크톱 제어, Antigravity 블로그 기반 설계(공식 문서 아님). 03에는 반영하지 않는다.
