# 03-13 작업 계획 (단발 run·스모크)

- 상태: done (전 작업 PASS, 2026-12-10 밤샘. 선행 03-1~03-12는 `feature/agent` 병합 완료(03-12는 2026-12-09). 선행 작업: 03-8 잔여(`Tool::execute` async 전환·승인 게이트 결합, 결정 48)는 별도 계획 없이 03-13의 T0으로 편입(결정 66))
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T0 03-8 잔여 편입 — done (구현·검증·독립 리뷰 PASS)
- 근거: 결정 48(승인 결합 1차 봉인), 결정 66(03-13 T0으로 편입), 결정 67(설계 정본) → 결정 68로 뒤집힘(async 전환 채택). 03-8 `## 잔여` 절이 정본.
- 범위: `Tool::execute` async 전환, 03-6 승인 future 결합 경로, 스크립트 안 쓰기·명령 호출의 반복문 내 게이트.
- 금지: 게이트 없는 쓰기·명령 개방, 03-8 봉인 규칙(허용 목록 밖 거부) 완화.
- 확인: async 창구 전환, 승인 결합 경로, 봉인 유지 시험.
- 검증: 게이트 3종.
- 진행: 스크립트 경로 승인 게이트 결합·워커 스레드 브리지·시험 7종·게이트 3종(Windows·WSL) 통과. 로그: `.local/logs/13-run-smoke/`. 상세: `docs/tasks/03/13-run-smoke/T0-execute-async.md` 라운드 보고.
- T0b (`Tool::execute` async 전환, 결정 68): 구현·검증 완료(2026-12-10). `Tool::execute`를 `async fn`으로 전환, `async-trait` 0.1.92 추가, 시험 호출부 152줄 `.await`·`#[tokio::test]` 전환, 웹 도구 브리지 3종(`web/bridge.rs`·`web/search/run.rs`·`web/upload/bridge.rs`) async 전환. 리뷰 r1 미달→보정→r2 미달(문서 정합 minor 3건, 메인이 같은 턴에 해소). 상세: `docs/tasks/03/13-run-smoke/T0b-tool-async.md`.

### T1 단발 run — done (구현·검증·독립 리뷰 PASS)
- 범위: `snap run` 명령, 작업 명세 조립(원문 보존·목표·입력·완료 조건).
- 금지: 원문 변형.
- 확인: 명세 조립, 루프 한 바퀴 출력.
- 검증: 게이트 3종(Windows·WSL 양쪽 통과).
- 진행: 구현 1회 → 리뷰 3회(r1 미달→보정→r2 미달→보정→r3 PASS). 로그: `.local/logs/13-run-smoke/`. 리뷰 기록: `docs/reviews/03/03-13-t1-r1-r3.md`. 상세: `docs/tasks/03/13-run-smoke/T1-single-run.md`.

### T2 검증 명령 실행 — done (구현·검증·독립 리뷰 PASS)
- 범위: 완료 조건 검증 명령 실행, 성공·실패 표시, 승인 규칙 결합.
- 금지: 검증 생략.
- 확인: 성공 표시, 실패 시 0이 아닌 종료 코드·이유.
- 검증: 게이트 3종(Windows·WSL 양쪽 통과).
- 진행: 구현 1회 → 리뷰 2회(r1 미달(minor 2: 문구 로케일 미이관, main.rs 132줄)→보정→r2 PASS). 상세: `docs/tasks/03/13-run-smoke/T2-verify-cmd.md`.

### T3 모델 선택 — done (구현·검증·독립 리뷰 PASS)
- 범위: `--model` 지정, 미지정 시 설정 목록 선택, 입력 불가 시 모델 이름 목록 오류.
- 금지: 기본값 하드코딩.
- 확인: 지정·미지정·오류 3경로.
- 검증: 게이트 3종(Windows·WSL 양쪽 통과).
- 진행: 구현 1회 → 리뷰 1회(r1 미달(minor 2: 산출물 목록·tasks 상태줄 문서 정합)→메인 문서 반영으로 해소). 상세: `docs/tasks/03/13-run-smoke/T3-model-select.md`.

### T4 스모크·보고 — done (보고 갱신·독립 리뷰 PASS)
- 근거: 연구 기록 '03-13 스모크 성공 판별 기준' 절.
- 범위: 실제 엔드포인트 과제 3개, 3형식·배치 골격 확인, 엔진 기동 시간·바이너리 크기 실측, `.local/reports/03-smoke.md`.
- 금지: 임의 PASS.
- 확인: 기록 파일에 3개 과제·3형식·골격 확인이 모두 담겼는지.
- 검증: 스모크 기록 확인.
- 진행: 401 원인 확정(BOM)·해결(T6) 후 재수행. 생성 1발은 판정 불가(기준 1/3종 확인), 쓰기·명령 3과제는 `run_once` 도구 미등록+`RejectAll` 구조로 잔여. 리뷰 r1 미달(minor 1)→메인 반영으로 PASS. 기록: `docs/reviews/03/03-13-t4-r1.md`.

### T5 잔여 인계 — done (문서 기록·독립 리뷰 PASS)
- 범위: `tasks.md`의 `## 잔여` 절 기록, 04·05 인계 근거.
- 금지: 항목 은폐.
- 확인: 잔여 절 기록.
- 검증: 문서 확인.
- 진행: 잔여 6건(은폐 없음) 기록, 04·05 인계 포인터 정합. 리뷰 PASS(minor 2건은 문서 정합 수준, 판정 무관). 상세: `docs/tasks/03/13-run-smoke/T5-handoff.md`.

### T6 BOM 처리·키 읽기 오류 표시 — done (구현·독립 리뷰 PASS)
- 근거: 사용자 지적 2026-12-10 15:45(인코딩 실패가 큰 문제). 스모크 401의 원인 결함.
- 범위: 파싱 한곳에 BOM 거름, 키 읽기 실패 삼킴 제거(`MissingFile`만 키 없이 진행).
- 진행: `jsonc/parse.rs` BOM 거름, `run/once.rs` `?` 전달+`RunOnceError`. 리뷰 r1 미달(범위 밖 파일)→메인 판정(시작 전 변경분 분리)으로 PASS. 상세: `docs/tasks/03/13-run-smoke/T6-bom-key-error.md`.

### T7 인코딩별 열기 — done (구현·독립 리뷰 PASS)
- 근거: 사용자 결정 2026-12-10 16:55("인코딩 별로 테스트해서 알맞은 인코딩으로 열도록").
- 범위: BOM 기반 감지·UTF-16→UTF-8 변환, 읽기 경로 바이트 단위, 표 밖 인코딩 거부 오류, 5종 시험.
- 금지: 인코딩 추측 변환, 저장 경로 변경, 외래 의존성.
- 검증: 게이트 3종(Windows·WSL).
- 진행: `jsonc/decode/` 창구 + 읽기 연결 + 시험 12건. 리뷰 r1 미달(major 2)→BE 자격 시험 보정→r2 PASS. 상세: `docs/tasks/03/13-run-smoke/T7-encoding-open.md`.

### T8 단발 실행 도구 등록 (규칙 테이블 기본 + `--auto-approve` 플래그) — done (구현 완료, 리뷰 지적 해소 완료. 규칙 매칭 불일치는 T9에서 해소 — 스모크 3차 성공)
- 근거: 잔여 1번의 후속. 도구 등록 리서치(2026-12-10, 읽기 전용 서브)에서 옵션 비교 후 사용자 결정 "옵션 1+2 결합"(2026-12-10 18:05). 결정 23 §5.6에 정합 갱신 완료(2026-12-10 18:15).
- 범위:
  1. 도구 등록: `run_once`에 읽기·쓰기·명령 도구를 등록한다(현재 빈 목록).
  2. 규칙 로딩 통일: `run_verify`의 `load_rules(config_dir)`를 `run_once`도 읽게 한다(비대칭 해소).
  3. 기본 승인자(옵션 1): `RuleApprover(규칙, RejectAll)` — `deny → ask → allow` 첫 매칭 중 `allow`만 실행.
  4. `--auto-approve` 플래그(옵션 2): 켠 사용자에게만 전부 통과. 기본 꺼짐, 매 실행 명시, `Approver` 주입 지점에서 구현만 교체.
  5. 시험: 규칙 통과/거부, 플래그 유무별 승인자 교체, 체크포인트 기록.
  6. 스모크 과제 3개 재수행(규칙 허용 행 하에서), `.local/reports/03-smoke.md` 갱신.
- 금지: 기본 허용(규칙 없는 통과), 플래그 기본 켜짐·설정 키화, L2(세션·패턴 허용) 확장, 임의 PASS.
- 확인: 규칙 파일 허용 행이 있을 때만 쓰기·명령 통과, 플래그 시 전부 통과, 쓰기 전 체크포인트 기록.
- 검증: 게이트 3종(Windows·WSL), 독립 리뷰 PASS, 스모크 기록 확인.
- 착수 전 점검: 결정 23 §5.6 정합(완료), 규칙 로딩 비대칭 코드 확인(`run/verify.rs`가 읽고 `run/once.rs`는 `Vec::new()` 고정), 체크포인트 자동 연결 확인(리서치에서 `agent/tool/run.rs` 경유 확인됨).

### T9 규칙 매칭 통일 (동작 단위 영문 고정 + 도구 이름 기준) — done (구현·재리뷰 PASS, 스모크 3차 성공)
- 근거: T8.4 스모크 2차에서 드러난 규칙 매칭 불일치. 게이트가 만드는 동작 단위(로케일 문구)와 규칙 행 `action` 열이 영구 불일치라 규칙 파일로 쓰기·명령을 통과시킬 수 없음(2026-12-10 검토). 정본(03-10 spec)은 `action`=동작 단위, `resource`=대상 패턴(도구 이름·명령 접두)을 정함. MCP 경로는 이미 영문 고정 키(`mcp-tool`)를 씀.
- 범위:
  1. 동작 단위 영문 고정 상수 통일: `consts/`에 영문 고정 키를 추가(예: `command-run`·`file-write`·`file-edit`). 로케일 문구는 승인 화면 표시용으로만 쓰고 규칙 매칭에는 쓰지 않음.
  2. 매칭 로직 수정: 게이트가 규칙 판정 시 도구 이름을 함께 넘기고, `AsyncRuleApprover`가 `resource` 축을 도구 이름과 비교. `ApprovalAction`에 도구 이름 칸 추가 또는 게이트 시그니처 조정.
  3. 규칙 형식·문서 정리: 규칙 파일 `action` 열 값을 영문 고정 키로 통일하고 문서 예시를 그 쪽으로 갱신.
  4. 스모크 3차: 수정된 매칭으로 규칙 행이 통과하는지 재수행, `.local/reports/03-smoke.md` 갱신.
- 금지: 기본 허용, 로케일 문구를 규칙 매칭 키로 사용, L2 확장, 임의 PASS.
- 확인: 규칙 파일에 영문 고정 키 행이 있을 때만 쓰기·명령 통과, `--auto-approve` 시 전부 통과, 검증 명령 경로(`--verify`)와 같은 규칙 행으로 양쪽 통과.
- 검증: 게이트 3종(Windows·WSL), 독립 리뷰 PASS, 스모크 기록 확인.
- 착수 전 점검: 03-10 spec `action`/`resource` 의미 확인, MCP `mcp-tool` 영문 고정 관행 확인, 검증 명령 경로(`run/verify.rs`)의 매칭 축 확인.

### T-FIN 구조 점검 (미커밋 작업 파일 전수) — done (재실행 점검 완료, 잔여 3건 메인이 판정)
- 범위: 03-13이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 재실행 근거(2026-12-10 18:02 사용자 지시): 마지막 점검은 T6·T7 코드가 커밋되기 전 시점의 미커밋만 봤다. 지금은 밤샘 전체(T6·T7 신규 파일 포함)가 트리에 올라와 있으므로 같은 기준으로 전수를 다시 점검한다. 선행: T8(도구 등록)이 끝나야 최종 트리에 모든 변경이 몰린다(2026-12-10 18:15 사용자 지시: T-FIN은 03-13 마지막 작업, T8 다음). 이전 표의 100줄 판단·잔여 이관은 재사용하되, 이후 추가된 파일(`jsonc/decode/`, `run/once_error.rs`, `tests/jsonc/decode/`, `tests/jsonc/parse/bom.rs`, `tests/run/once_key.rs`, `tests/config/read/encoding.rs`, `tests/credentials/encoding.rs`, `tests/run/verify/` 계통)을 표에 새로 넣는다.
- 진행(이전 실행, 재사용분): 파일 전수 표 작성, 기능 위반 0건, 100줄 트리거 후보 3건 판단(1건 유지·2건 잔여 이관). 잔여 7번으로 이관. 상세: `docs/tasks/03/13-run-smoke/T-FIN-structure-check.md`.

### T10 구조 점검 잔여 처리 (상수 정본화 + 시험 파일 분리) — done (구현·리뷰 PASS)
- 근거: 구조 점검 잔여 이관(`tasks.md` `## 잔여` 7번). 도구 등록·승인 경로 확장이 끝난 시점이라 지금이 처리 적기다(2026-12-11 사용자 지시: 잔여는 03-13에서 처리).
- 범위:
  1. 도구 이름 상수 정본화: `tools/approval/action.rs`·`run/verify.rs`가 각자 들고 있는 `RUN_COMMAND_TOOL_NAME` 로컬 상수를 `consts/` 정본 하나로 모은다. 도구 `name()` 구현 문자열과 시험 리터럴은 대상이 아니다(이유는 작업 문서 실측 표).
  2. 시험 파일 분리: `tests/execute/approval_gate.rs`(216줄)를 「동기 승인 판정 규격」(5시험)과 「스크립트 쓰기 게이트 결합」(6시험)으로 나눈다. 공통 재료는 `materials/`로 이동.
  3. 문서 연쇄: `T-FIN-structure-check.md` 「잔여 이관」 1·3번 해소 갱신, 이 절 7번 해소 갱신, `plan.md`에 T10 줄 추가.
- 금지: 제품 동작 변경(상수 위치 이동·시험 파일 분기 외 코드 수정), 규칙 매칭 로직 변경, 커밋·푸시·병합, 임의 PASS.
- 확인: 승인 조립 경로·검증 경로에 도구 이름 로컬 상수가 남지 않음, 도구 `name()`·시험 리터럴 변경 0건, 시험 11개 그대로, 게이트 3종 통과, 독립 리뷰 PASS.
- 검증: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(Windows 로컬·WSL Ubuntu 양쪽).
- 상세: `docs/tasks/03/13-run-smoke/T10-residual-cleanup.md`.

### T11 헬스 대기 보정 (잔여 4 해소, 스트라 404) — done (독립 리뷰 r1 미달(minor 4) → 해소, 기록 `docs/reviews/03/03-13-health-r1-r2.md`)
- 근거: 잔여 4. 스모크 재실행에서 `/v1/health` 404가 120초 대기를 막던 결함 확인(2026-12-11).
- 범위: `run/health.rs` 상태 분기(200·404 통과, 401·503 계속 대기), `llm/client/endpoint.rs` `health_url` 조립(ensure_v1 재사용), 상태 코드 상수(`consts/defaults.rs`), 책임용 시험 3파일(`health_wait`·`health_url`·`health_client`), 로케일·예시 파일 보정(구조 점검 관찰 반영).
- 확인: 시험 48건, 게이트 3종 양쪽 통과, 스모크 보고 7.1~7.3절.
- 검증: 게이트 3종. 상세: 리뷰 기록 위 경로.

## 잔여

인계 출처: `.local/reports/03-smoke.md` 5절(은폐 금지). 잔여 절 정본 위치는 이 파일이며, 04·05 인계는 `docs/plans/04-cli-session-context.md` `## 근거(선행 계획 잔여)` 절이 이 절을 포인터로 따라간다.

1. ~~`run_once` 도구 등록 경로~~ → 해소 완료(2026-12-11). T8(도구 등록·승인자 2종·`--auto-approve`)와 T9(규칙 매칭 통일: 동작 단위 영문 고정 키 + 도구 이름 기준)로 단발 실행에 쓰기·명령 도구를 등록·승인했다. 스모크 3차에서 과제 3개(파일 만들기·수정·명령 실행) 전부 승인 게이트 통과 확인(`.local/reports/03-smoke.md` 6.3절). 근거: `.local/reports/03-smoke.md` 1절·5절 3번, T8·T9 작업 문서.
2. ~~생성 1발 `finish_reason=stop` 직접 관측~~ → 해소 완료(2026-12-11). `LoopAnswer`에 `finish_reason`·`tokens_predicted` 칸이 생겼고(`crates/snap-core/src/agent/outcome.rs`), 7.2절 재실행에서 기준 3종(content 불림, `tokens_predicted=18`, `finish_reason=stop`)을 출력에서 전부 직접 확인했다. 근거: `.local/reports/03-smoke.md` 판별 기준 2단계·5절 2번·7.2절.
3. `Failed`·`Unsupported` 결과의 종료 코드 → 코드 반영 완료(2026-12-11): `main.rs`가 `Failed`·`Unsupported`에 종료 코드 1을 낸다. 실측(모델 이름 오타 경로)은 종료 코드 1 확인. 관찰 유지: `Failed`·`Unsupported` 자체를 만드는 실행 재현은 아직 없다(모의 서버·전송 실패 재현으로 보강 후보). 근거: `.local/reports/03-smoke.md` 4절·5절 4번.
4. `/health` 200 대기 루프 → 해소 완료(2026-12-11). `crates/snap-core/src/run/health.rs`가 `wait_until_healthy`로 구현돼 있고 `run_once`가 루프 전에 호출한다. 결정 19(자동 발견 프로브의 상시 폴링·`/health` 선행 확인 없음)와는 별개 경로다(단발 실행 시작 전 1회 대기). 스트라 원격(`https://swift.devco.kr/v1`)이 `/v1/health` 404로 막던 문제도 같이 해소: 404는 「헬스 경로 없는 서버」로 통과, 401·503은 「아직 준비 중」으로 계속 대기(`.local/reports/03-smoke.md` 7.1절). 근거: `.local/reports/03-smoke.md` 1절·5절 5번, 결정 19.
5. "코딩 한 바퀴" 기본 도구 목록 대조 → 해소 완료(2026-12-11). 계획 03 요구 7종과 `run_once` 등록 7종이 1:1 일치하고, 스모크 실행에서 읽기·쓰기·명령 도구가 실제로 돌았다(`.local/reports/03-smoke.md` 7.3절). 근거: `.local/reports/03-smoke.md` 4절·5절 6번.
6. 04·05 인계 항목: 세션 상태 관리와 규칙 계층. 03-10에서 04에 인계된 규칙 계층(프로젝트·사용자·기본 규칙 파일)은 `docs/plans/04-cli-session-context.md`가 이미 받는다(`## 근거(선행 계획 잔여)` 절). 03은 AGENTS.md 읽기 최소 경로만 제공했고, 03이 넘긴 항목을 04 계획의 근거 절이 가리키게 한다(`docs/plans/03-agent-loop-tools.md` 인계 절).
7. 구조 점검 이관(2026-12-10, T-FIN) → 해소 완료(2026-12-11): `crates/snap-core/tests/execute/approval_gate.rs` 「승인 판정(동기)」·「쓰기 게이트(비동기)」 분리와 `RUN_COMMAND_TOOL_NAME` 상수 중복 정본화는 03-13 T10에서 완료(`docs/tasks/03/13-run-smoke/T10-residual-cleanup.md`, 리뷰 PASS). 관찰 유지 1건: `crates/snap-core/src/tools/execute/bridge/run.rs`는 승인 경로 확장 시 재검토(지금은 유지 판단). 전체 재실행은 2026-12-11 구조 점검 서브(248파일)에서 위반 0건 확인. 근거: 구조 점검 표(`docs/tasks/03/13-run-smoke/T-FIN-structure-check.md` 「점검 결과 재실행」 절).

## 테스트 계획
모의 서버 재료로 네트워크 없이 확인한다. 스모크는 실제 엔드포인트 설정을 가진 때만 수행하고, 없으면 수행 기록을 잔여로 남긴다.

## DoD
AC 1~7 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관. Plan 03 완료 시 "코딩 한 바퀴" 기본 도구 목록 대조 결과를 스모크 보고에 남긴다.