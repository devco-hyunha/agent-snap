# 05-4 작업 계획 (프로덕션 배선)

- 상태: done (T1·T2·T3 구현·리뷰 PASS, T-FIN 구조 점검 done(위반 5건 중 ③④는 보정 1, ①②⑤는 보정 2에서 파일로 분리해 해소), 작업 단위 전체 리뷰 PASS. 05-3 보정 4 재리뷰가 남긴 100줄 트리거 잔여 1건도 `step_watch.rs` 분리로 해소 — 독립 리뷰 PASS. 이후 주석 전수·구조 보정·점검 보정 라운드는 최종 독립 리뷰 재리뷰 PASS로 닫음).
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.agents/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review 11종): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종, Windows 로컬·WSL Ubuntu).
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절.

## 단계

### T1 델타·스텝 감시 프로덕션 배선
- 근거: 05-1 잔여(표시 경로와 채널 연결), 감사 산출물(프로덕션 참조 0건).
- 범위: `chat_run.rs` 델타 훅 → `MonitorWire`, 도구 호출 경로 → `on_step`. 감시 켬/끔 설정 분기.
- 금지: 코드 동작 없는 껍데기 배선, 함수 내 즉석 문자열.
- 확인: 델타가 감시 태스크에 도달함, 꺼져 있으면 도달하지 않음이 시험으로 확인된다.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/05/04-wiring/T1-wiring.md` 라운드 보고

### T2 교정 루프·설정 연동
- 근거: 05-3 잔여(상위 조립·설정 연동), 상위 05 계획 "범주별 전략과 감시기 켜기·끄기는 설정으로".
- 범위: 감지 결과 → `CorrectionLoop::run`, 모드 3종 분기, 설정 키(켜기/끄기·모드·상한), 모의 서버 재요청 시험.
- 금지: 새 전략 추가, 즉석 문자열.
- 확인: `DetectAndCorrect`에서 모의 서버가 재요청을 받고, 상한 초과 시 로케일 문구 알림이 확인된다.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/05/04-wiring/T2-correction-settings.md` 라운드 보고

### T3 세션 로그 이벤트 프로덕션 연결
- 근거: 05-3 T3 컴포넌트를 프로덕션에서 사용, 상위 05 계획 AC 8.
- 범위: 감지·교정 이벤트가 실제 세션 `.jsonl`에 남는 경로. 04 세션 지표 불변 확인.
- 확인: 이벤트 행이 세션 파일에 쌓이고 04 지표 계산이 그대로 통과한다.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/05/04-wiring/T3-session-log.md` 라운드 보고

### T-FIN 구조 점검 (마지막)
- 근거: PROJECT_RULES 개발 규칙, 상위 05 계획 "세부 작업 공통 기준".
- 범위: 커밋되지 않은 모든 작업 파일을 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제. 대상 스코어 축소 금지.
- 확인: 위반 0건 또는 잔여를 `## 잔여` 절에 이관.
- 검증: 게이트 3종.
- 산출물: `docs/tasks/05/04-wiring/T-FIN-structure-check.md` 구조 점검 표

## 구조 점검 표 (재점검 지적: 100줄 트리거 14건)

- 대상: 재점검 보고서가 지정한 후보 6건과 직전 표 미등재 8건. 판정 기준은 프로젝트 오버레이 「개발 규칙」(100줄 트리거는 검토를 여는 기준, 분리 가능으로 판단하면 같은 작업에서 분리, 남기는 예 3가지).
- 줄 수는 파일 전체 줄 수(빈 줄 포함)다. 표 값은 최종 리뷰 시점 현재 값으로 다시 측정했다.
- 열: 파일 경로 | 전체 줄 수 | 나열한 하위 책임 | 서로 다른 변경 이유 개수 | 판정 | 근거.

| 파일 | 전체 줄 수 | 나열한 하위 책임 | 변경 이유 개수 | 판정 | 근거 |
|---|---|---|---|---|---|
| `crates/snap-cli/src/chat_command/shown.rs` | 104 | ①슬래시 줄 처리·대기 큐 소진 ②커맨드 실행 결과 표시 ③줄에서 커맨드 해석 | 1 | 유지 | 100줄 트리거를 열었다. ①~③이 모두 "코어 커맨드 실행 부품에 이어 붙여 표시"라는 같은 변경 이유를 따른다(실행 본문은 코어 정본). |
| `crates/snap-cli/src/chat_monitor/delta_hook.rs` | 102 | ①델타 훅 구조체+`on_delta` ②설정→훅 조립 ③조합·배선 손으로 훅 조립 2종 | 1 | 유지 | 100줄 트리거를 열었다. ①~③이 모두 "델타 조각을 표시와 감시에 나누는 훅 조립"이라는 같은 변경 이유를 따른다. |
| `crates/snap-cli/src/main.rs` | 136 | ①인자 파싱→서브명령 분기 ②검증 명령 1회 실행 | 1 | 유지 | 100줄 트리거를 열었다. ①·②가 같은 변경 이유("실행 파일 진입 배선")에 속한다. 검증 명령 실행은 `run` 경로 마지막 배선 단계라 진입 배선과 함께 바뀌고, 실행 본문은 코어 정본이 맡는다. 나눌 자리가 진입 분기 밖에 없다. |
| `crates/snap-core/src/config/types.rs` | 260 | ①최상위 설정 타입 ②HTTP·에이전트·서버 타입 ③컨텍스트·검색 타입 ④엔드포인트·모델·샘플링 타입 | 1 | 분리(이행 완료) | 100줄 트리거를 열었고, 로직 함수 `mode_from_name`·판정 메서드 `monitoring_active`이 타입 정의 파일에 있어 오버레이 "타입 정의와 로직 함수 한 파일 동거" 위반. 보정 2에서 `config/monitor_types/`(`types.rs`·`mode.rs`)로 옮겼다. 남은 것은 deserialize 타입 정의와 `Default` 구현뿐이다. |
| `crates/snap-core/src/monitor/correct/log/mod.rs` | 112 | ①이벤트 행 조립 ②세션 파일에 이벤트 한 줄 덧붙이기 | 1 | 유지 | 100줄 트리거를 열었다. ①②가 함께 바뀌는 한 경로다(행에 필드가 늘면 덧붙이는 글자도 함께 늘어난다). `SessionLogError`는 `log_error.rs`로 이미 옮겼고, 남은 것은 그 한 경로뿐이라 두 번째 변경 이유가 없다. |
| `crates/snap-core/src/monitor/language_mixed/marks.rs` | 101 | ①본문 구간 계산 ②코드 표식 마스킹 ③경로 표식 마스킹 ④문자 분류 판정 | 1 | 유지 | 100줄 트리거를 열었다. ①~④가 모두 "감시에서 뺄 자리(코드·경로)를 표식으로 가린다"는 같은 변경 이유를 따른다(표식 종류가 늘어도 같은 파일에서 갱신). |
| `crates/snap-core/src/monitor/correction/retry.rs` | 181 | ①감싼기 구조체·복사 ②`open` 재요청 분기 ③취소 뒤 재요청 헬퍼 | 1 | 유지 | 100줄 트리거를 열었다. ①~③이 모두 "감지 끊기 표시를 보고 재요청을 보낼지 정하는 감싼기"라는 같은 변경 이유에 속한다. 분기 헬퍼 ③을 빼면 감싼기 동작을 읽을 때 두 파일이 함께 열려야 하므로 오히려 책임이 갈라진다. |
| `crates/snap-core/src/monitor/correction/wiring.rs` | 140 | ①배선 감시체 구조체 ②델타·스텝 감시 ③교정 루프 실행 ④이벤트 기록 | 1 | 유지 | 100줄 트리거를 열었다. ①~④가 모두 "감지 결과를 교정 루프와 세션 로그로 잇는 배선"이라는 같은 변경 이유에 속한다(직전 표에도 단일 책임으로 등재됨). |
| `crates/snap-core/src/tools/context/constructors.rs` | 237 | ①기본 상수 칸 3종 ②주입 조합별 생성자 7종(`new`·`with_clock`·`with_async_approver`·`with_questions`·`with_checkpoints`·`with_async_approver_and_checkpoints`·`with_async_approver_and_questions`) | 1 | 유지 | 100줄 트리거를 열었다. 7개 생성자가 모두 "주입 값 조합마다 컨텍스트를 조립"이라는 같은 변경 이유를 따른다(주입 칸이 늘면 이 파일에 조합을 추가). 조합마다 별도 파일로 나누면 파일 7개가 한 책임만 갖고, 오버레이 「과도한 분리 금지」에 걸린다. |
| `crates/snap-core/tests/monitor/correct/wiring_events.rs` | 351 | ①이벤트 모으는 창구 재료 ②모의 서버 없는 이벤트 도달 시험 7종 ③세션 파일 경로 확인 시험 ④실패 창구 확인 ⑤항상 감지하는 스텝 재료 | 1 | 유지 | 100줄 트리거를 열었다. ①~⑤가 모두 "교정 배선 감시체가 세션 로그 이벤트 창구에 무엇을 남기는가"라는 같은 대상·역할을 본다. 시험 파일 100줄은 검토 트리거일 뿐이고 서로 다른 요구가 섞이지 않았다. |
| `crates/snap-core/tests/monitor/correct/wiring_modes.rs` | 261 | ①모드별 조합 재료 ②모드 3종 분기 시험 5종 ③콜백 기록 재료 ④프로덕션 조합 감지 확인 | 1 | 유지 | 100줄 트리거를 열었다. ①~④가 모두 "프로덕션 조합 조립의 모드별 분기"라는 같은 대상·역할을 본다. |
| `crates/snap-core/tests/monitor/wiring_step.rs` | 359 | ①가짜 도구·설정·승인자 재료 ②스텝 감지 도달 시험 2종 ③자동 모드 프로덕션 경로 시험 | 1 | 유지 | 100줄 트리거를 열었다. ①~③이 모두 "도구 호출 왕복이 스텝 감시에 도달하는가"라는 같은 대상·역할을 본다. |
| `crates/snap-core/src/monitor/correct/strategies/continuation.rs` | 92 | ①이어 쓰기 계획 조립 ②깨끗한 접두 계산 ③반복 시작 위치 탐색 | 1 | 유지 | 100줄 트리거를 열었다. ①~③이 모두 "잘린 접두 + 교정 지시"라는 같은 산출물을 만드는 같은 변경 이유를 따른다. |
| `crates/snap-core/tests/monitor/correct/strategy_select.rs` | 56 | ①전략 이름 목록 확인 ②목록 밖 이름 거부 ③범주별 전략 선택 | 1 | 유지 | 100줄 트리거 미도달. 세 시험이 모두 "이름→전략 고르기 정본(`strategy_of_name`·`category_strategy`)"이라는 같은 대상의 시험이다. 보정 2에서 중복 사본(`strategy_names.rs`)을 지우고 책임 1개로 맞췄다. |

## 잔여

- 없음. 구조 점검 위반 5건(상세: `docs/tasks/05/04-wiring/T-FIN-structure-check.md`)과 05-3 보정 4 재리뷰가 넘긴 100줄 트리거 잔여 1건을 모두 이번 작업에서 해소했다.
  1. `crates/snap-cli/src/chat_run.rs`: `chat_turn/`(턴 조립)·`chat_command/`(입력·커맨드 표시)로 분리.
  2. `crates/snap-cli/src/chat_monitor.rs`: `chat_monitor/` 폴더(`delta_hook`·`mode_set`·`notice`·`turn_log`)로 분리.
  3. `crates/snap-core/src/config/types.rs`: `correction_loop`을 `config/monitor_loop.rs`로 분리.
  4. `crates/snap-core/src/monitor/correction_events.rs`: `correction_event`를 `monitor/correction/event_build.rs`로 분리(점검 보정 전범위 1에서 과도한 분리 판단으로 `monitor/correction/events.rs`에 통합).
  5. `crates/snap-cli/tests/chat_monitor_delta.rs`: `tests/chat_monitor/`(`reach`·`display`·`limit`·`set`·`materials`)로 분리.
- `crates/snap-core/tests/monitor/materials.rs`: 감시체 재료 5종이 한 파일에 있어 구조 점검에서 재확인했다. 대상이 하나인 공용 재료 파일이라 분리하지 않는다(오버레이 「과도한 분리 금지」).
- 100줄 트리거 잔여 1건은 2026-12-19 이어서 해소했다: `crates/snap-core/src/agent/loop_record.rs`(176줄)에서 "스텝 감시 모드 분기" 책임(`step_step_monitor`·`StepMonitor`·`watch_tool_step`)을 `crates/snap-core/src/agent/step_watch.rs`(93줄)로 분리하고, `loop_record.rs`는 "루프 왕복 기록" 책임만 89줄로 남겼다(독립 리뷰 PASS).

## 테스트 계획

- 모의 서버 3시나리오(감지→로그, 교정→재요청, 상한 초과).
- 감시 켬/끔 지연 비교.
- 설정 없는 기본 동작.

## DoD

- 상위 05 계획 목적과 AC 2·3·6·8 충족.
- 게이트 3종 통과, Windows 로컬·WSL Ubuntu 게이트 3종을 같은 커밋에서 한 번씩 검증한다.
- 구조 점검 표 산출물이 있고 위반 잔여를 이 절에 남겼다.
- 문서 연쇄 반영 목록 완료.
