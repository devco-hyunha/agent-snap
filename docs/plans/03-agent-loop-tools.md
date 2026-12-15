# 03 에이전트 루프와 도구

- 상태: 완료 (세부 계획 13종. 03-1~03-13 완료·`feature/agent` 순차 병합: 03-1 트레이트(PR #18)·03-2 루프(PR #20)·03-3 파일 도구(PR #21)·03-4 텍스트 폴백(PR #22)·03-5 AGENTS.md(PR #23)·03-6 run_command(PR #24)·유지보수 경계 보정(PR #25, 2026-12-03)·03-7 프로세스 트리(2026-12-04)·03-8 execute 브리지(2026-12-06)·03-9 백그라운드(2026-12-06)·03-10 배치 1차(2026-12-07)·03-11 웹·체크포인트(PR #30, 2026-12-07)·03-12 심볼 도구·훅·MCP(`feature/agent-symbol-hooks`, 결정 54~65, 2026-12-09)·03-13 단발 run·스모크(PR #33, 2026-12-11). 각 단계는 T·구조 점검·잔여 해소·작업 단위 종합 리뷰 PASS로 닫음. 유지보수 `03-boundary-read-fix` 완료. 03-8 잔여(승인 게이트 결합·`Tool::execute` async화, 결정 48)는 03-13의 T0으로 편입해 해소(결정 66·68). 남은 세부 계획 없음. 결정 23~26·44~68. 리뷰 기록 `docs/reviews/03/`)

## 근거(선행 계획 잔여)
- 02 `tasks.md`의 `## 잔여` 절을 포인터로 따라간다. 잔여 PASS 뒤에 착수한다.
- 02 산출물 계승: `LlmClient` 트레이트(트레이트로만 받음), 설정·자격 파일 읽기, 재시도 적용된 클라이언트, 모의 서버 시험 재료. 이름·경로를 바꾸면 옮긴 자리의 설명을 함께 고친다.
- 03-13 잔여 처리 결과(2026-12-11): `docs/plans/03-agent-loop-tools/13-a-b-tools-3/tasks.md` `## 잔여` 절이 정본. 1~5번·7번(구조 점검 이관)은 03-13에서 해소 완료(7번은 T10 상수 정본화·시험 파일 분리, 248파일 구조 점검 위반 0건). 04가 계속 받을 항목은 6번(04·05 인계: 세션 상태 관리·규칙 계층)뿐이며, `docs/plans/04-cli-session-context.md` `## 근거(선행 계획 잔여)` 절이 받는다.

## 목적
도구를 써서 실제 코딩 작업을 끝까지 수행하는 에이전트 루프를 만든다.

## 범위(In)
- agent: 시스템 프롬프트, 메시지 기록, 도구 호출, 도구 결과 전달, 반복 상한, 종료 조건.
- 도구 호출 형식은 모델 프로필로 고른다: 기본은 OpenAI `tools`/`tool_calls`, 로컬 미지원 모델은 텍스트 프로토콜 폴백, `execute`(코드 모드)는 도구 목록을 한 자리에 몰아 넣는 브리지로 둔다.
- tools(`Tool` 트레이트, 도구당 파일 하나): read_file, write_file, edit_file(정확한 문자열 교체, 일치가 하나가 아니면 이유를 담아 실패), list_dir, glob, grep, run_command.
- 작업 폴더 경계: `..`, 절대 경로, 심볼릭 링크로 작업 폴더 밖에 쓰는 것을 거부한다.
- 승인·실행은 CLI가 주입하는 승인자 인터페이스로 분리한다(이후 자동화 단계 교체 가능). 기본 승인자는 명령마다 확인한다. 승인 요청은 도구 이름이 아니라 동작 단위(명령 실행·파일 수정·도구 호출)로 쪼개서 밝힌다. (근거: `docs/research/01-coding-agent-survey.md`)
- 셸/`run_command` 실행 deadline(기본 600초, 설정으로 변경 가능).
- 대화형 승인 응답 deadline(기본 300초, 만료 시 거부).
- 명령 중단·deadline 만료 시 프로세스 트리 종료(플랫폼별; Windows Job Object 우선).
- 도구·검색 결과를 모델에 넘기기 전 글자 상한은 8,192자다(결정 28). 넘으면 잘라서 전달한다.
- 작은 로컬 모델에 맞춘 짧은 시스템 프롬프트를 쓴다.
- `snap run "<과제>"` 단발 실행.
- 단발 호출의 작업 명세는 사용자 원문을 보존하고 목표·입력·완료 조건만 담는다.
- 작업 명세의 완료 조건에 검증 명령이 있으면 에이전트가 끝난 뒤 그 명령을 실행해 성공 여부를 확인하고, 실패하면 실패를 드러낸다.
- 모델 선택: `run`은 `--model <이름>`으로 고른다. 지정하지 않으면 설정의 모델 목록에서 골라 실행한다. 입력을 받을 수 없으면 모델 이름 목록을 담은 오류로 끝낸다.
- 작업 폴더의 `AGENTS.md`를 읽어 프로젝트 지시로 시스템 프롬프트에 조립한다. 04 세션의 규칙 파일 사용과 같은 규칙이고, 03은 04 규칙 계층 설계에 앞서 최소 형태만 쓴다.
- 비밀 파일 차단: 파일 도구는 사용자 설정 폴더와 작업 폴더(하위 폴더 포함)의 `snap.jsonc`와 `credentials.jsonc`를 읽거나 쓰지 않고 목록·검색 결과로도 내보내지 않는다.
- 도구 호출 인자: 인자 JSON을 해석하고, 깨진 JSON은 복구를 시도하며, 실패하면 모델에 짧은 오류를 돌려준다.
- 상수 배치: 승인·실행 deadline 기본값(600초·300초)과 반복 상한 같은 상수는 상수 모듈 한곳에 모은다.
- 텍스트 배치: 화면 표시 문구·도구 결과 문구·거부 사유·승인 요청 문구 같은 사용자 노출 텍스트는 로케일 모듈(locale 폴더 구조)에 모은다. 함수에서 즉석 문자열을 만들지 않는다. 01 뼈대가 정한 `consts/`·`locale/` 자리를 따라 쓴다.

## 비범위(Out)
대화형 화면, 세션 저장, 감시.
- 자동화 단계(승인 단계 확장)·세션 동안 허용·패턴 자동 허용·무인.
- 실행 격리.
- 실행 시간 상한이 지난 명령의 백그라운드 전환과 주기 확인은 03-9에서 다룬다. 대화형 세션에서 이어지는 상태 관리는 04에서 다룬다.

## 조사
- 주제: 언어 모델용 도구 인터페이스 설계(에이전트-컴퓨터 인터페이스), 코드 편집 형식별 성공률, 작은 모델의 도구 호출 안정성.
- opencode, Codex CLI의 편집 도구와 명령 승인 설계를 참고한다.
- Pi 코딩 에이전트와 Flue 에이전트 하네스의 짧은 시스템 프롬프트와 최소 도구 구성을 확인해 참고한다. 두 도구의 관계는 열어 본 페이지에 나오지 않아 별개로 확인한다.

## 정책 정본
정책 정의(자동화 단계 L1~L3)는 결정 정본 문서에 두고, 이 기획 문서는 03 범위·AC·세부 작업만 다룬다. 재정의하지 않는다.

| 결정 | 정책 자리 | 정본 문서 |
|---|---|---|
| 23 | 실행·승인 신뢰성(시간 상한·트리 종료·wake)과 자율성 단계(L1 기본, L2·L3 비범위) | [../decisions/D23-execution-reliability-autonomy.md](../decisions/D23-execution-reliability-autonomy.md) |
| 24 | 도구 격리 보류와 경계·비밀 차단, 승인 정책 | [../decisions/D24-tool-isolation-approval.md](../decisions/D24-tool-isolation-approval.md) |
| 25 | 호출 형식 3갈래 채택과 전환 감지(`tool_call_form`) | [../decisions/D25-tool-call-form-combo.md](../decisions/D25-tool-call-form-combo.md) |
| 26 | `execute` 브리지 엔진 선택 | [../decisions/D26-execute-bridge-engine.md](../decisions/D26-execute-bridge-engine.md) |
| 27 | `read_file` 읽기 상한(줄 2,000 + 바이트 50KiB)·기본 읽기 거부 | [../DECISIONS.md](../DECISIONS.md) · 03-3 |
| 28 | 도구·검색 결과 글자 상한 8,192자 | [../DECISIONS.md](../DECISIONS.md) · 03-3 |
| 29 | 백그라운드 wake 주기 기본 30초 | [../DECISIONS.md](../DECISIONS.md) · 03-9 |
| 30 | 승인 규칙 저장 보안(패턴만·비밀 조각 거부) | [../DECISIONS.md](../DECISIONS.md) · 03-10 |
| 31 | 체크포인트 커밋 기준(승인 연동) | [../DECISIONS.md](../DECISIONS.md) · 03-11 |
| 32 | 심볼 도구 7종 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 33 | `execute` 스크립트 기록·한도·컨텍스트 요약 | [../DECISIONS.md](../DECISIONS.md) · 03-8 |
| 47 | `execute` 스크립트 한도 상수 배치와 `agent.script_timeout_seconds` 설정 키 | [../DECISIONS.md](../DECISIONS.md) · 03-8 |
| 34 | 백그라운드 상태 3구분 | [../DECISIONS.md](../DECISIONS.md) · 03-9 |
| 35 | 스트림 델타 누적 단일 경로 | [../DECISIONS.md](../DECISIONS.md) |
| 36~41 | 자격 권한·`.git` 쓰기·저장 순서·`sync_all`·stdin 차단·N1 미적용·N7 이관 | [../DECISIONS.md](../DECISIONS.md) · 유지보수 `03-boundary-read-fix`(T1~T11·단위 PASS·T11 PASS·`feature/agent` 병합 완료(2026-12-02)) |
| 42~43 | 리뷰 확인 단위 표·착수 전 점검 게이트 | [../DECISIONS.md](../DECISIONS.md) · `harness/PROJECT_RULES.md` 반영 |
| 48 | 03-8 1차 `execute`는 sync 실행, 승인 future 결합은 잔여 이관 | [../DECISIONS.md](../DECISIONS.md) · 03-8 |
| 49 | 03-8 `parallel` 기능 켜기·`thread::scope` 워커 스레드 실행·`unsafe`는 `flow.rs` 한 파일만 | [../DECISIONS.md](../DECISIONS.md) · 03-8 |
| 50 | 03-9 Linux 부모 종료 정리: 전용 감시 스레드 + `PR_SET_PDEATHSIG` (결정 46 다시 볼 점 해소) | [../DECISIONS.md](../DECISIONS.md) · 03-9 |
| 51 | 03-9 정지·재개 확장 없음, 만료 시 살아 있는 자식만 등록 (결정 45 다시 볼 점 해소) | [../DECISIONS.md](../DECISIONS.md) · 03-9 |
| 52 | 체크포인트 저장 위치(작업 폴더 밖 전역 경로) | [../DECISIONS.md](../DECISIONS.md) · 03-11 |
| 53 | 웹 검색 백엔드(기본 없음, 사용자가 설정으로 고름) | [../DECISIONS.md](../DECISIONS.md) · 03-11 |
| 54 | `find_refs` 트리 한계 보완(그립 폴백) | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 55 | 훅 실행 전·후·승인 게이트·타임아웃 거부·재귀 방지 플래그 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 56 | MCP 이중 시대·서버별+도구 단위 승인 병행 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 57 | `file_diagnostics` LSP 온디맨드 구동 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 58 | `rename_symbol`·`replace_symbol` 안전 순서 권고 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 59 | `file_diagnostics` LSP 연동은 자체 최소 클라이언트 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 60 | tree-sitter 파서 범위 24개월 이내 13종 + 그립 폴백 전체 확대 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 61 | `find_refs` 그립 폴백을 심볼 도구 전체에 적용 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 62 | MCP 클라이언트는 `rmcp` 3.12.1 채택 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 63 | MCP 연결 방식 1차 범위는 stdio + 원격(Streamable HTTP) 둘 다 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 64 | MCP 서버 선언 자리는 사용자 설정 폴더 기본 + 공유 서버만 export | [../DECISIONS.md](../DECISIONS.md) · 03-12 |
| 65 | MCP 서버별 승인 모드 3종 + 도구 단위 규칙 병행 | [../DECISIONS.md](../DECISIONS.md) · 03-12 |

인덱스: [../DECISIONS.md](../DECISIONS.md). 결정 27~43 본문은 인덱스 표를 정본으로 본다.

## 반영할 연구
- 도구는 최소·구조화하고 실패 시 짧은 오류를 돌려준다(SWE-agent 2405.15793).
- 도구 호출 파서는 JSON 복구와 재시도를 하고, 도구 호출 턴은 낮은 온도로 둔다(2609.07370).
- 편집은 검색-치환을 기본으로 하고, 형식별 실패율은 07(실사용 데이터 수집)에서 잰다(2604.27296).
- 셸·승인 시간 상한, 프로세스 트리 종료(Job Object), 백그라운드 전환 방식을 참고한다.
- 반복 상한은 런마다 카운터를 리셋하고 `turn_limit`으로 별도 종료한다(Prospero `turn_budget`/`task_budget`, Claude Code `maxTurns`, OpenCode `steps`, Pi `maxTurns`). 무제한 루프는 채택하지 않는다.
- 도구 호출 인자 생성에는 `llguidance`(MIT, 토큰 마스킹, 사전 컴파일 0)로 문리 제약을 걸고, 생성 뒤 `jsonschema`로 검증한다. 사전 컴파일 비용이 큰 `xgrammar`는 쓰지 않는다.
- grep은 `ripgrep` 기본 동작(`.gitignore` 준수)을 따르고, 출력 상한(`--max-count`·`--max-columns`·`--max-bytes`)으로 큰 매칭을 자른다.
- 승인 화면은 동작·경로, 한 줄 이유, 4종 선택(한 번·세션·패턴 저장·지시와 거부)으로 보여준다. 규칙 테이블은 3열(`action`·`resource`·`effect`)이고 `deny → ask → allow` 첫 일치로 판정한다.
- `execute` 브리지의 rquickjs 실행 한계는 `set_memory_limit`(커스텀 할당자 비활성 조건), `set_max_stack_size`, `set_interrupt_handler`(시간 초과), `memory_usage()` 계측으로 건다.
- 스모크는 로컬 LLM `/health` 200 대기 후 생성 1회, 내용 비어있지 않음·`tokens_predicted > 0`·종료 사유 `stop`을 성공 기준으로 삼는다(length/limit 제외).
- 체크포인트는 그림자 git 저장소에 턴 단위(파일 스냅샷·대화·트리거 도구 호출)로 저장하고, 되돌리기는 코드+대화/대화만/코드만 3종을 지원한다.
- 심볼 검색은 `tree-sitter`(MIT)와 언어별 파서 크레이트로 두고, 하이라이트 크레이트·단일 언어 크레이트는 쓰지 않는다.

## 세부 작업
세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝나는 기능 하나다. 아래 순서대로 하나씩 진행한다. 세부 작업마다 plan.md, spec.md, tasks.md를 `docs/plans/03-agent-loop-tools/<세부>/`에 둔다. 아래 표의 `문서` 열은 plan.md를 가리키고, 같은 폴더에 spec.md·tasks.md가 함께 있다.

| 순서 | 번호 | 이름 | 선행 | 문서 |
|---|---|---|---|---|
| 1 | 03-1 | `Tool` 트레이트 설계(도구 등록·결과·승인자 자리) | 02 | [03-agent-loop-tools/01-tool-trait/plan.md](./03-agent-loop-tools/01-tool-trait/plan.md) |
| 2 | 03-2 | 에이전트 루프·호출 형식 1안(OpenAI 기본 경로) | 03-1 | [03-agent-loop-tools/02-agent-loop/plan.md](./03-agent-loop-tools/02-agent-loop/plan.md) |
| 3 | 03-3 | 파일 도구·grep·glob·list_dir·비밀 파일 차단 | 03-1, 03-2 | [03-agent-loop-tools/03-file-tools/plan.md](./03-agent-loop-tools/03-file-tools/plan.md) |
| 4 | 03-4 | 호출 형식 2안 텍스트 프로토콜 폴백(로컬 미지원 모델) | 03-2 | [03-agent-loop-tools/04-form-protocol/plan.md](./03-agent-loop-tools/04-form-protocol/plan.md) |
| 5 | 03-5 | AGENTS.md 읽기 조립 | 03-2 | [03-agent-loop-tools/05-agents-md/plan.md](./03-agent-loop-tools/05-agents-md/plan.md) |
| 6 | 03-6 | run_command·승인자 주입·승인/실행 deadline | 03-2, 03-3 | [03-agent-loop-tools/06-run-command/plan.md](./03-agent-loop-tools/06-run-command/plan.md) |
| 7 | 03-7 | 프로세스 트리 종료(Job Object 등) | 03-6 | [03-agent-loop-tools/07-process-tree/plan.md](./03-agent-loop-tools/07-process-tree/plan.md) |
| 8 | 03-8 | 호출 형식 3안 execute 브리지(읽기 전용 도구부터) | 03-3, 03-6 | [03-agent-loop-tools/08-execute-bridge/plan.md](./03-agent-loop-tools/08-execute-bridge/plan.md) |
| 9 | 03-9 | 실행 시간 상한 후 백그라운드 전환과 주기 확인 | 03-6, 03-7 | [03-agent-loop-tools/09-timeout-background/plan.md](./03-agent-loop-tools/09-timeout-background/plan.md) |
| 10 | 03-10 | 배치 골격 1차(계획 모드·승인 규칙 골격(L1)·ask_user) | 03-2, 03-6 | [03-agent-loop-tools/10-run-once-smoke/plan.md](./03-agent-loop-tools/10-run-once-smoke/plan.md) |
| 11 | 03-11 | 배치 골격 2차(웹 도구·체크포인트) | 03-10 | [03-agent-loop-tools/11-a-b-tools/plan.md](./03-agent-loop-tools/11-a-b-tools/plan.md) |
| 12 | 03-12 | 배치 골격 3차(심볼 도구·훅·MCP) | 03-11 | [03-agent-loop-tools/12-a-b-tools-2/plan.md](./03-agent-loop-tools/12-a-b-tools-2/plan.md) |
| 13 | 03-13 | 단발 run·작업 명세·검증 명령·스모크(3형식·배치 골격 최종 검증)과 잔여 인계. 03-8 잔여(async 창구·승인 결합)는 T0으로 편입 | 03-4, 03-8, 03-6, 03-10~12 | [03-agent-loop-tools/13-a-b-tools-3/plan.md](./03-agent-loop-tools/13-a-b-tools-3/plan.md) |

순서 근거:
- 03-1(트레이트 설계)가 루프·파일도구·execute의 재료이므로 맨 앞에 둔다.
- 03-4(로컬 AI 폴백)은 주요 사용처가 로컬 모델이므로 스모크(03-13)보다 앞서 만든다.
- 03-8(execute)는 도구 7개가 갖춰진 뒤 같은 게이트를 지나는 브리지로 붙인다.
- 배치 골격(03-10~12)은 순서 10~12에 두고, 스모크(03-13)는 3형식과 배치 골격을 다 갖춘 뒤 최종 검증으로 순서 13에 맨 마지막에 둔다. 번호와 순서는 1:1로 맞춘다.
- AC 10(완료 시 인계)은 순서 13의 03-13 세부 작업이 `tasks.md`의 `## 잔여` 절을 채우는 작업으로 대응한다.

배치 메모:
- 03-8 잔여(승인 게이트 결합·`Tool::execute` async화)는 별도 계획 없이 03-13의 T0으로 편입한다(결정 66, 2026-12-10 사용자 결정). 03-13이 쓰기·명령 스크립트 개방 여부를 함께 판단하므로, 개방을 열 계획이면 async 창구 작업이 선행이 된다(결정 48 다시 볼 점, 2026-12-06 확정). 미루기로 닫지 않는다.
- 병렬 호출(parallel_tool_calls, 한 응답의 여러 호출)은 03-2가 순차 실행만 처리하고, 한 응답의 여러 호출 파라미터는 07(실사용 데이터 수집)에서 측정한 뒤 판단한다. 2안 이상의 여러 호출 파싱은 03-4가 정한다.
- `tool_call_form` 필드(`openai`·`text`·`auto`: 선언 우선, `auto`만 감지)와 검증 규칙은 03-4 모델 프로필이 만든다. 03-2는 미지원 감지 인터페이스와 4xx 판별만 만든다.
- MCP 확장은 03-12에 배치한다.

### 세부 작업 공통 기준
각 세부 작업의 tasks.md는 이 절을 따른다.
- 문서 규격: `plan.md`에 `## 작업계획` 표와 `## 작업 파일` 표, T-파일은 `docs/tasks/03/...`에 둔다.
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md` 개발 규칙 절, dev-principles 경로를 넣는다.
- 지정 잎(build·review 11종): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale. 11종을 따르고 tasks.md에 그대로 적는다.
- 작업 방식: 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- 마지막 단계는 항상 `구조 점검`으로 둔다. 커밋되지 않은 모든 작업 파일을 파일·함수·폴더 단위로 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 기능 단위 통과로 갈음하지 않는다. 점검 항목은 PROJECT_RULES 개발 규칙의 구조 점검 항목을 따른다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- Windows·Linux 동등: 지원 대상은 Windows와 Linux 동등이고 같은 커밋에서 서로 한 번씩 검증한다. Windows는 로컬 게이트 3종, Linux는 `wsl -d Ubuntu -- bash -lc`로 게이트 3종을 돌린다. `.rs`를 바꾼 작업은 양쪽 검증을 DoD에 둔다.
- 공통 DoD: 그 세부 작업의 AC를 충족한다. 검증 명령이 통과한다. Windows·Linux 동등 검증을 마쳤다. `docs/RESEARCH.md` 적용 위치를 갱신했다. 코드 품질 리뷰(review-harness 체크리스트와 dev-principles 2~11절, 테스트 코드 포함)가 PASS했고 기록이 `docs/reviews/03/`에 있다. 구조 점검 표 산출물이 있고 위반 잔여를 같은 계획 잔여로 이관했다.
- AC-코드 대조: 리뷰는 spec.md의 AC 한 줄과 그 AC를 검증하는 시험 코드의 단정을 한 줄씩 견줘 표로 남긴다. AC가 "거부"를 말하는데 시험이 "잘림"이나 "성공"을 단정하면 미달로 본다. AC에 없는 동작(경계·입력 차단·상한)은 spec에 AC로 적혀 있는지 먼저 확인하고, 없으면 계획 결함으로 같은 계획 잔여에 남긴다.

## AC
1. 모의 서버 시나리오에서 도구 호출 → 결과 전달 → 최종 답 루프가 끝까지 돈다.
2. 작업 폴더 밖 쓰기 거부, run_command 미승인 시 미실행, edit_file 다중 일치 실패를 테스트로 확인한다. 사용자 설정 폴더와 작업 폴더의 `snap.jsonc`, `credentials.jsonc` 파일을 파일 도구가 다루지 않음을 테스트로 확인한다.
3. 실제 엔드포인트로 과제 3개(파일 만들기, 수정, 테스트 실행)를 수행한 기록이 `.local/reports/03-smoke.md`에 있다.
4. 도구 호출을 지원하지 않는 모델이면 이유가 담긴 오류를 낸다. 모델을 지정하지 않으면 목록에서 고른 모델로 실행하고, 입력을 받을 수 없으면 모델 이름 목록을 담은 오류를 낸다. 설정 폴더 위치가 정해진다(테스트, 폴더 환경 정보는 주입).
5. RESEARCH.md에 조사 항목과 적용 위치가 있다. 검증 명령을 통과한다.
6. 단발 호출 작업 명세에 사용자 원문이 보존되고 목표·입력·완료 조건만 담김을 테스트로 확인한다.
7. 작업 명세의 완료 조건에 검증 명령이 있으면 에이전트가 끝난 뒤 그 명령을 실행하고, 실패하면 0이 아닌 종료 코드와 실패 이유를 낸다(모의 서버 테스트).
8. `run_command`가 deadline 만료 시 명령을 끝내지 않고 백그라운드로 옮겼다는 표시를 도구 결과로 내고, wake로 완료 결과를 받음을 확인한다. 백그라운드 명령도 프로그램 종료에 자식 프로세스가 테스트에서 남지 않음을 확인한다(플랫폼 가능 범위, 기본값 600초·설정 가능).
9. 승인 응답 deadline 만료 시 명령이 실행되지 않고 거부로 기록됨을 테스트로 확인한다(기본값 300초·설정 가능). 승인자 미주입/비대화형은 즉시 거부.
10. (완료 시 인계) 잔여 항목을 03-13 세부 작업의 `tasks.md`(`docs/plans/03-agent-loop-tools/13-a-b-tools-3/tasks.md`)의 `## 잔여` 절에 남기고, 04·05에 넘길 항목(세션 상태 관리, 규칙 계층)을 근거로 넘긴다.

## 테스트 계획
검증 명령(`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`), 실제 엔드포인트 스모크.

## 문서 영향
- 정책 정본 문서와 `docs/DECISIONS.md`(결정 23~26)
- `AGENTS.md` 키 규칙
- `snap.example.jsonc` 위치 설명: 02-2가 만든 예시 파일(자리표시자)에 `tool_call_form` 칸을 추가한다. 02-8 계획이 "손대지 말 것"으로 정한 빈 파일은 저장소 루트에 존재하지 않으며, 새 파일(예시·임시 설정 템플릿)을 만들지 않는다.
- `docs/RESEARCH.md` 작업 03 인덱스, `docs/research/03-*.md` 상세

## 리스크
로컬 모델의 도구 호출 품질이 낮을 수 있다. 결과를 보고하고, 텍스트 프로토콜 대안은 필요하면 별도 작업으로 기획한다.
- `run_command`로 비밀 파일을 읽는 우회는 이름 규칙으로 다 막을 수 없다. 실행 전 사용자 확인으로 막고 스모크 보고에 한계로 적는다.
- 승인 timeout과 무인 계속을 혼동하지 않는다. 만료=거부는 자동화 단계가 아니다.

## DoD
AC 충족, 검증 통과, 리뷰 PASS.
- 추가: 03 완료 시 "코딩 한 바퀴" 기본 도구가 전부 갖춰진 상태여 한다. 기능 목록과 대조한 결과를 `.local/reports/03-smoke.md`에 남긴다. 목록의 후보 중 04 배치 항목을 04 기획에 넘기는지 확인한다.
- Windows·Linux 동등: 세부 작업마다 Windows 로컬 게이트 3종과 WSL(Ubuntu) 게이트 3종을 같은 커밋에서 한 번씩 검증한다.
- 구조 점검: 세부 작업마다 마지막 단계로 구조 점검 표를 남기고, 위반 잔여를 같은 계획 잔여로 이관한다.
- 인계: 03 잔여는 03-13 세부 작업 `docs/plans/03-agent-loop-tools/13-a-b-tools-3/tasks.md` `## 잔여` 절이 정본이다. 1~5번·7번은 해소 완료이고, 04에 넘길 규칙 계층·세션 상태 관리(6번)는 04 계획의 근거 절이 가리키게 한다.
