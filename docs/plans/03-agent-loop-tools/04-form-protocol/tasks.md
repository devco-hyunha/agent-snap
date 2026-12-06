# 03-4 작업 계획

- 상태: 완료 (착수 승인 완료 2026-12-01. T1 구현·잔여 R1 SRP 분리 4건·잔여 R2 SRP 분리 3건·잔여 R3 SRP 분리 시험 재료 6건·잔여 R4 폴더링·함수 분리 2건·잔여 R5 SRP 분리 4건 완료, r5 보정 해소로 T1 닫음(기록 `docs/reviews/03/03-4-t1-r1-r5.md`). T2 구조 점검 완료(표 143종). 잔여 R6 SRP 분리 1건·잔여 R7 타입 정의 분리 2건 완료(허락받은 옛 파일 2종 삭제 포함). 재리뷰 r3·r4의 잔여 지적은 표 정정으로 해소(기록 `docs/reviews/03/03-4-t2-r3.md`). PR #22로 `feature/agent` 병합 완료(2026-12-01))
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 2안 폴백 경로
- 근거: 연구 기록 '03-2·03-4 도구 호출 형식과 제약 생성' 절.
- 범위: 2안 조립, 복원 래더 6단계, 전환 규칙(선언 우선·`auto` 감지·2회 연속), `tool_call_form` 설정 칸(읽기·저장·기본값·예시 파일).
- 금지: 1안 재작성, 다중 호출 파싱, 스키마 압축.
- 확인: 래더 단계별 동작, 전환 판별, 설정 칸 왕복.
- 검증: 게이트 3종.

### T2 구조 점검 (미커밋 작업 파일 전수)
- 상태: 완료 (표 산출물 143종으로 갱신. 리뷰 r1 미달 major 5·minor 6 → 코드 분리 4건은 잔여 R5로 이관, 표 정정·문서는 해소. 리뷰 r2 미달 minor 4 → 표 개수 정정으로 해소. 기록 `docs/reviews/03/03-4-t2-r1.md`·`docs/reviews/03/03-4-t2-r2.md`)
- 범위: 03-4가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 산출물: `docs/tasks/03/04-form-protocol/T2-structure-check.md`의 구조 점검 표

## 잔여

### R1 SRP 분리 4건
- 상태: 완료 (r2 라운드 SRP 근거 표에서 분리 판단 2026-12-01 → 분리 4건 반영, 게이트 3종 Windows·WSL 통과. 재리뷰 없음 — 코드·시험·AC 불변이라 HARNESS 9절 «재리뷰 금지» 대상. 03-4 전체 완료·`feature/agent` 병합 완료로 닫음)
- 기준: 파일 안에서 따로 바뀔 수 있는 변경 이유를 열거하고 둘 이상이면 분리한다. 이번 작업에서 새로 생긴 책임은 분리한다. "보조 함수가 그 책임의 단계로만 쓰인다"는 문구는 근거로 인정하지 않는다.
- 범위:
  - `src/agent/run.rs`: 2안·1안 왕복 동작을 왕복 파일로 뺀다. `run.rs`는 루프 흐름(라운드·상한·형식 전이·전송 오류 매핑)만 남긴다.
  - `src/agent/text/restore.rs`: 스키마 `required`·`properties` 대조를 스키마 검증 파일로 뺀다.
  - `src/config/validate/values/endpoint.rs`: 모델 값 검증(`reasoning`·`extra`·`context_window`·`tool_call_form`·`sampling`)을 모델 검증 파일로 뺀다.
  - `src/config/save/model/ops.rs`: 모델 칸 조립(`model_fields`·`change_fields`)을 칸 조립 파일로 뺀다.
- 금지: 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경, 커밋·푸시·병합·파일 삭제.
- 확인: 분리 후 각 파일 책임 하나, 호출부 import 갱신, 옮긴 자리 설명 갱신, 게이트 3종 Windows·WSL 양쪽.
- 유지 판단 2종(`config/types.rs`·`config/validate/error.rs`): 로직 함수가 없고 타입 정의 하나만 맡는다. 근거를 라운드 보고에 남긴다.

### R2 SRP 분리 3건 (저장소 전체 100줄 초과 추가 검토)
- 상태: 구현 완료 (r5 라운드 보고에서 분리 3건 반영, 게이트 3종 Windows·WSL 통과. T1 재리뷰(r5) 대기)
- 범위:
  - `src/llm/redact.rs`: 가림 대상 판별 규칙과 구분자 치환을 분리한다.
  - `src/llm/delta/parse.rs`: `delta` 필드 추출과 최상위 `usage` 추출을 분리한다.
  - `src/config/validate/names.rs`: 엔드포인트 이름 규칙과 모델 이름·`id` 규칙을 분리한다.
- 유지 5종 근거: 타입 정의 전용 파일 3종(`llm/client/error.rs`·`config/types.rs`·`config/validate/error.rs`), `tools/glob.rs`는 "트레이트 구현 하나당 파일 하나" 규칙, `llm/client/transport.rs`는 같은 전송 창구의 생성·동작 한 정의(본문·열기·읽기·가림은 이미 분리됨).
- 금지: 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경, 커밋·푸시·병합·파일 삭제.
- 확인: 분리 후 각 파일 책임 하나, 호출부 import 갱신, 게이트 3종 Windows·WSL 양쪽.

### R3 SRP 분리 시험 재료 6건 (점검 스캔 정정)
- 상태: 구현 완료 (2026-12-01. r4·r5 스캔이 `src`만 돌리고 `tests`를 빼먹은 정정. 100줄 초과 시험 파일 35종 전수 검토를 T1 작업 문서 표에 기록 → r6에서 분리 6건 반영, 게이트 3종 Windows·WSL 양쪽 통과. 시험 단정·통과 개수 합계 601 그대로)
- 범위:
  - `tests/agent/loop_materials.rs` (260줄): 루프 입력·응답 조각·도구 등록·루프 실행·요청 본문 읽기의 다섯 책임을 파일로 나눔
  - `tests/client/mock_request.rs` (213줄): 요청 본문 조립 단정·헤더 인증 단정·본문 크기 단정 나눔
  - `tests/sse/error/redact.rs` (179줄): 가림 규칙 단정과 가림 치환 단정 나눔
  - `tests/mock_server/fixtures.rs` (155줄): 모의 서버 응답 재료와 요청 기록 재료 나눔
  - `tests/tools/materials.rs` (110줄): 가짜 도구 재료·승인자 재료·시험 폴더 재료 나눔
  - `tests/common/materials.rs` (108줄): 설정·폴더 재료와 승인자 재료 나눔
- 금지: 시험 단정·통과 개수 변경, 동작 변경, 커밋·푸시·병합, 파일 삭제.
- 확인: 분리 후 각 파일 책임 하나, `mod` 선언 갱신, 게이트 3종 Windows·WSL 양쪽.
- 유지 29종 근거는 T1 작업 문서의 표에 각 1줄로 남겼다(같은 책임의 단정 하나만 맡는 시험 파일).

### R4 폴더링·함수 분리 2건 (사용자 지적 2026-12-01)
- 상태: 구현 완료 (2026-12-01. 게이트 3종 Windows 로컬·WSL Ubuntu 양쪽 통과, 시험 601 그대로)
- 지적 1 (폴더링): `src/agent/tool_run.rs`·`src/agent/tools_spec.rs`는 같은 폴더에서 `tool_` 접두를 되풀했다. PROJECT_RULES "같은 접두를 공유하는 파일이 한 폴더에 둘 이상이면 하위 폴더로 묶고, 접두는 폴더 이름이 맡는다"에 따라 `src/agent/tool/`로 묶었다.
  - `tool_run.rs` → `tool/run.rs`, `tools_spec.rs` → `tool/spec.rs`. `tool/mod.rs`는 선언과 재수출만 담는다.
  - 호출부 import 갱신: `loop_record.rs`의 `crate::agent::tool::run_call`, `chat_request.rs`의 `crate::agent::tool::tools_spec`. `agent/mod.rs` 재수출은 `pub use tool::run_call`·`pub use tool::tools_spec`.
- 지적 2 (함수 길이·파일 분리): `run.rs`의 `run_with_candidate`가 루프 흐름·전송 오류 매핑·상한 결과를 한 함수에 담았다. 종료 결과 조립을 별도 파일로 뺐다.
  - 신규 `src/agent/exit.rs`: 종료 결과 조립 한 책임. `send_failure`(전송 오류를 미지원 감지와 실패로 나누어 결과로 만듦)·`turn_limit`(상한 도달 결과)을 free function으로 둠. `self`를 쓰지 않는 종료 결과 조립만 옮겼다.
  - `run.rs`는 루프 왕복 창구(`AgentLoop` 구조체·`new`·`run`·`run_with_candidate`·`send`)만 남김. 147줄 → 114줄.
  - 왕복 골격(`openai_round`·`text_round`)은 r4에서 만든 `agent/round.rs`가 그대로 맡는다.
  - 선언 골격: `agent/mod.rs`에 `mod exit;` 추가.
- 금지: 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경, 커밋·푸시·병합·파일 삭제.
- 확인: `run.rs` 114줄은 루프 왕복 창구 한 책임, `exit.rs` 36줄은 종료 결과 조립 한 책임. 파일 이름 접두는 `tool/` 폴더가 맡는다.

### R5 SRP 분리 4건 (T2 구조 점검 리뷰 r1 지적 이관)
- 상태: 완료 (2026-12-01. 분리 4건 반영, 게이트 3종 Windows 로컬·WSL Ubuntu 양쪽 통과, 시험 합계 601 그대로. T2 재리뷰 r2에서 major 4건 해소 확인(기록 `docs/reviews/03/03-4-t2-r2.md`))
- 기준: PROJECT_RULES 개발 규칙(같은 접두 폴더 묶기·타입 정의와 로직 함수 동거 금지·한 파일 안 조립 단계 함수의 모듈 밖 공개 금지).
- 범위:
  - `tests/agent/loop_materials.rs`·`tests/agent/loop_run.rs`: 같은 폴더의 `loop_` 접두 되풀. `tests/agent/loop/`로 묶고 접두는 폴더 이름이 맡는다.
  - `src/config/validate/values/mod.rs`: `check_language`을 값 검증 파일로 뺀다. `mod.rs`는 창구 조합만 남긴다.
  - `src/agent/format/call.rs`: `from_setting`·`as_str`·`is_text`를 형식 이름 매핑 파일로 뺀다. `call.rs`는 타입 정의만 남긴다.
  - `src/llm/summary.rs`: `clamp_len`을 길이 상한 계산 파일로 뺀다. `llm/client/redact.rs`가 재사용하는 `pub(crate)` 공개를 없앤다.
- 금지: 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경, 커밋·푸시·병합·파일 삭제.
- 확인: 분리 후 각 파일 책임 하나, 호출부 import 갱신, 옮긴 자리 설명 갱신, 게이트 3종 Windows·WSL 양쪽.

### R6 SRP 분리 1건 (사용자 지적 2026-12-01)
- 상태: 구현 완료 (2026-12-01. `read.rs`를 `head.rs`·`frame.rs`로 나눔, 게이트 3종 Windows 로컬·WSL Ubuntu 양쪽 통과, 시험 합계 601 그대로. 선언 골격은 `read.rs`가 아니라 시험 묶음 `main.rs` 5종에 뒀다. 근거는 T2 작업 문서 r4 라운드 보고)
- 착수 시점 원문: 사용자가 `tests/agent/text/restore.rs`·`tests/mock_server/read.rs`의 SRP 분리 필요성을 확인 요청 → `restore.rs`는 책임 하나(복원 절차 단정 12종)로 유지, `read.rs`만 분리 대상으로 이관
- 기준: PROJECT_RULES 개발 규칙(데이터 타입은 함수와 같은 파일에 두지 않고 별도 파일로 분리·같은 변경 이유 둘 이상이면 파일로 나눔).
- 범위:
  - `tests/mock_server/read.rs`: 응답 머리 읽기(`Head` 타입 + `read_status_line`·`read_headers`·`read_line`)를 `tests/mock_server/head.rs`로 뺀다. chunked 프래이밍 해체(`ChunkRead` 타입 + `read_frame`·`read_hex_size`)를 `tests/mock_server/frame.rs`로 뺀다. `read.rs`는 `RawClient` 연결 창구와 선언만 남긴다.
  - `tests/agent/text/restore.rs`: 유지. 12종 단정이 전부 `restore_text_call`의 복원 절차 한 책임이고, 래더 단계별 분리는 과도한 분리 금지에 걸린다. 근거를 T2 표에 남긴다.
- 금지: 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경, 커밋·푸시·병합·파일 삭제.
- 확인: 분리 후 각 파일 책임 하나, 호출부 import 갱신, 옮긴 자리 설명 갱신, 게이트 3종 Windows·WSL 양쪽.

### R7 타입 정의 분리 2건 (R6 재리뷰 r3 major 1 이관)
- 상태: 완료 (2026-12-01. R6 재리뷰 r3에서 PROJECT_RULES "데이터 타입은 함수와 같은 파일에 두지 않는다" 위반 지적 → 타입 정의 파일 분리 이관. `head/`·`frame/` 폴더와 `type.rs`·`parse.rs`·`mod.rs` 6종 생성, 선언 골격 5종 경로 갱신. 사용자 허락으로 `tests/mock_server/head.rs`·`tests/mock_server/frame.rs` 2종을 삭제해 옛 파일이 새 폴더 선언과 충돌하지 않게 했다. 게이트 3종 Windows 로컬·WSL Ubuntu 양쪽 통과, 시험 합계 601 그대로)
- 기준: PROJECT_RULES 개발 규칙(데이터 타입은 함수와 같은 파일에 두지 않고 별도 파일로 분리. 그 타입의 inherent impl·trait 구현만 타입 정의 파일에 둘 수 있음. 파싱·조립·검사 로직 함수를 같은 타입 정의 파일에 두면 위반).
- 범위:
  - `tests/mock_server/head/`: `Head` 타입을 `head/type.rs`로, `read_status_line`·`read_headers`·`read_line`을 `head/parse.rs`로 나눈다. `head/mod.rs`는 선언과 재수출만 담는다.
  - `tests/mock_server/frame/`: `ChunkRead` 타입을 `frame/type.rs`로, `read_frame`·`read_hex_size`를 `frame/parse.rs`로 나눈다. `frame/mod.rs`는 선언과 재수출만 담는다.
  - 선언 골격: `tests/mock_server/main.rs`와 `#[path]`로 재사용하는 시험 묶음 4종(`tests/agent/main.rs`·`tests/client/main.rs`·`tests/discovery/main.rs`·`tests/model/main.rs`)의 경로를 `../mock_server/head/mod.rs`·`../mock_server/frame/mod.rs`로 바꾼다.
- 금지: 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경(합계 601 유지), 커밋·푸시·병합·파일 삭제.
- 확인: 분리 후 각 파일 책임 하나, 호출부 import 갱신, 옮긴 자리 설명 갱신, 게이트 3종 Windows·WSL 양쪽.

## 테스트 계획
모의 서버 재료로 네트워크 없이 확인한다. `tool_call_id` 재투입 함정은 06 실측 전까지 기록만 남긴다.

## DoD
AC 1~5 충족, 게이트 3종 통과, `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료. Windows·Linux 동등 확인.
