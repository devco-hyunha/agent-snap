# 03-13 단발 run·작업 명세·검증 명령·스모크: 상세 기획

- 상태: done (03-13 전 작업 PASS, 2026-12-10 밤샘. 선행 03-1~03-12는 `feature/agent` 병합 완료(03-12는 2026-12-09). 선행 작업: 03-8 잔여(`Tool::execute` async 전환·승인 게이트 결합, 결정 48)는 별도 계획 없이 03-13의 T0으로 편입(결정 66). 03-13은 `feature/agent` 병합 완료(2026-12-11, PR #33))
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [04](../04-form-protocol/plan.md)(03-4), [08](../08-execute-bridge/plan.md)(03-8), [06](../06-run-command/plan.md)(03-6), [10](../10-run-once-smoke/plan.md)~[12](../12-a-b-tools-2/plan.md)(03-10~12)

## 목적

`snap run "<과제>"` 단발 실행을 끝내고, 3형식과 배치 골격을 갖춘 상태로 실제 엔드포인트 스모크를 돌려 Plan 03을 검증·마감한다.

## 범위(In)

- 03-8 잔여 편입(결정 66): `Tool::execute` async 전환과 승인 게이트 결합(결정 48). 스크립트 안 쓰기·명령 호출이 03-6 승인 future를 기다리는 경로를 잇는다.
- `snap run "<과제>"`: 한 번 호출로 루프를 돌리고 결과를 출력한다.
- 작업 명세: 사용자 원문을 보존하고 목표·입력·완료 조건만 담는다.
- 검증 명령: 완료 조건에 검증 명령이 있으면 루프 종료 뒤 실행하고 성공 여부를 확인한다. 실패하면 0이 아닌 종료 코드와 실패 이유를 낸다.
- 모델 선택: `--model <이름>`, 미지정 시 설정의 모델 목록에서 고른다. 입력을 받을 수 없으면 모델 이름 목록을 담은 오류로 끝낸다.
- 스모크: 실제 엔드포인트로 과제 3개(파일 만들기, 수정, 테스트 실행)를 수행한 기록을 `.local/reports/03-smoke.md`에 남긴다. 3형식(1안·2안·3안) 경로와 배치 골격(03-10~12)을 함께 확인한다.
- 잔여 인계: 미완료 세부 작업·미리뷰 항목을 `tasks.md`의 `## 잔여` 절에 남긴다.

## 비범위(Out)

- 대화형 화면·세션 저장: 범위 밖.
- 스모크 실패 시 기능 추가: 새 세부 작업으로 분리한다.

## 설계 근거

- 결정 25: 3형식_combo의 최종 검증은 스모크에서 한다.
- 결정 23: deadline·트리 종료·wake 규칙이 스모크에서 함께 확인된다.
- 뼈대 AC 3·6·7·8·10.
- 스모크 성공 판별 기준(`/health` 200 대기 후 생성 1발, `finish_reason`/`done_reason`이 `stop`): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-13 스모크 성공 판별 기준' 절.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `docs/plans/03-agent-loop-tools/08-execute-bridge/plan.md` `## 잔여` · 결정 48 | 승인 결합 정본은 "sync 트레이트와 async 창구를 잇는 설계". 설계(트레이트 시그니처 변경·03-6 승인 future 대기 지점)가 아직 정해지지 않음 | T0 착수 전 설계 확정이 필요. 설계가 결론을 바꾸면 리서치 게이트 발동 | 확인함 (2026-12-09 밤샘): 설계는 "트레이트 시그니처 유지 + 실행 지점만 비동기"로 확정(결정 67). 리서치 불필요 | 66·67 |
| 결정 26 · 결정 49 (`futures` 미사용 근거) | `Tool::execute` async화가 `futures` 의존을 끌어와 저사양 우선에 어긋나는지 | 충돌이면 멈추고 승인 요청 | 확인함 (2026-12-09 밤샘): `futures`·`async-lock` 모두 불필요. 현재 의존(`tokio` macros+time, `tokio-util`)으로 해결 가능. 충돌 없음 | 66·26·49 |
| 03-12 훅·MCP 승인 결합 구현 (`12-a-b-tools-2/plan.md`) | 트레이트 전환이 훅·MCP 승인 결합 호출부에 미치는 범위 | 범위 초과면 T0 분리 검토 | 확인함 (2026-12-09 밤샘): `tool.execute` 호출처는 2곳(루프 `run.rs`·`allowlist.rs`)뿐. 훅 지점은 이미 별도 비동기 경로라 전환 영향 없음 | 66 |
| `structure-check-harness` · PROJECT_RULES 개발 규칙 | 구조 점검은 계획 마지막 단계, 표기는 T-FIN(순번과 별개) | 문서의 T6 표기를 T-FIN으로 정정 | 확인함 (2026-12-10 사용자 지적) | 66 |
| `[research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md)` '03-13 스모크 성공 판별 기준' 절 | 스모크 판별 기준이 이미 확정돼 있음(`/health` 200 대기 → 생성 1발, `finish_reason`/`done_reason`=`stop`). 리서치 신규 불필요 | 없음 | 확인함 | 25 |
| 로컬 LLM 환경 (2026-12-10 실측) | strata 원격(`swift.devco.kr`, `qwen4-35b-a3b-custom-ko-gate-q5`) 생성 1발 성공, ollama 로컬(`llama3.2:1b`·`nemotron-3.5-bolt:74b-a9b`) 동작 확인. `snap.jsonc`·`credentials.jsonc` 설정 완료 | 스모크 대상 확인 | 확인함 | 66 |

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T0 03-8 잔여 편입 | `Tool::execute` async 전환, 승인 게이트 결합(결정 48·66) | 게이트 없는 쓰기·명령 개방 | async 창구 + 승인 결합 + 시험 | cargo fmt/clippy/test | 03-8 |
| T1 단발 run | `snap run` CLI, 작업 명세 조립 | 원문 변형 | run 명령 + 시험 | cargo fmt/clippy/test | 03-2 |
| T2 검증 명령 실행 | 완료 조건 검증 명령 실행·실패 표시 | 검증 생략 | 검증 경로 + 시험 | cargo fmt/clippy/test | T1 |
| T3 모델 선택 | `--model`·목록 선택·오류 형식 | 기본값 하드코딩 | 모델 선택 + 시험 | cargo fmt/clippy/test | T1 |
| T4 스모크·보고 | 3형식·배치 골격 포함 과제 3개, `.local/reports/03-smoke.md` | 임의 PASS | 스모크 보고 | 스모크 기록 확인 | T0~T3, 03-4, 03-10~12 |
| T5 잔여 인계 | `## 잔여` 절 기록 | 항목 은폐 | tasks.md 잔여 절 | 문서 확인 | T4 |
| T8 단발 실행 도구 등록 | 규칙 테이블 기본 + `--auto-approve` | 기본 허용·L2 확장 | 도구 등록 + 승인자 + 시험 + 스모크 | cargo fmt/clippy/test | T0~T7 |
| T9 규칙 매칭 통일 | 동작 단위 영문 고정 + 도구 이름 기준 매칭 | 로케일 문구 규칙 매칭·기본 허용 | 영문 고정 상수 + 매칭 수정 + 규칙 문서 + 스모크 3차 | cargo fmt/clippy/test | T8 |
| T-FIN 구조 점검 (미커밋 작업 파일 전수) | 03-13이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T0~T9 |
| T10 구조 점검 잔여 처리 | 도구 이름 상수 정본화 + `approval_gate.rs` 시험 분리 | 제품 동작 변경, 커밋·푸시·병합 | 상수 정본 + 분리된 시험 + 문서 연쇄 | cargo fmt/clippy/test | T-FIN |
| T11 헬스 대기 보정 | 잔여 4 해소: 상태 분기·주소 조립·책임용 시험 | 기본 허용 확장, 임의 PASS | 헬스 대기 보정 + 시험 + 리뷰 기록 | cargo fmt/clippy/test | T10 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/13-run-smoke/T0-execute-async.md` | 03-8 잔여 편입(`Tool::execute` async 전환·승인 게이트 결합) | done (T0b로 async 전환, 게이트 결합은 뒤 단계) |
| `docs/tasks/03/13-run-smoke/T1-single-run.md` | 단발 run | done |
| `docs/tasks/03/13-run-smoke/T2-verify-cmd.md` | 검증 명령 | done |
| `docs/tasks/03/13-run-smoke/T3-model-select.md` | 모델 선택 | done |
| `docs/tasks/03/13-run-smoke/T4-smoke-report.md` | 스모크·보고 | done (`.local/reports/03-smoke.md`) |
| `docs/tasks/03/13-run-smoke/T5-handoff.md` | 잔여 인계 | done (`tasks.md` 잔여 절) |
| `docs/tasks/03/13-run-smoke/T6-bom-key-error.md` | BOM 처리·키 읽기 오류 표시 | done |
| `docs/tasks/03/13-run-smoke/T7-encoding-open.md` | 인코딩별 열기 | done |
| `docs/tasks/03/13-run-smoke/T8-tool-registration.md` | 단발 실행 도구 등록 | done (구현 완료, 리뷰 지적 해소 완료. 규칙 매칭 불일치는 T9에서 해소 — 스모크 3차 성공) |
| `docs/tasks/03/13-run-smoke/T9-rule-matching.md` | 규칙 매칭 통일 | done (구현·재리뷰 PASS, 스모크 3차 성공) |
| `docs/tasks/03/13-run-smoke/T-FIN-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | done (재실행 점검 완료, 잔여 3건 메인이 판정 — 1건은 T10에서 처리, 2건은 관찰 유지) |
| `docs/tasks/03/13-run-smoke/T10-residual-cleanup.md` | 구조 점검 잔여 처리 | done (구현·리뷰 PASS) |
| `docs/reviews/03/03-13-health-r1-r2.md` | T11 헬스 대기 보정 리뷰 기록 | done (r1 미달(minor 4) → 해소, 판정 확정) |

## AC

0. 03-8 잔여 해소: `Tool::execute`가 async 창구로 전환되고, 스크립트 안 쓰기·명령 호출이 승인 게이트를 지난다. 게이트 없는 쓰기·명령 개방은 없다(테스트로 확인).
1. `snap run "<과제>"`가 루프를 한 바퀴 돌리고 결과를 출력한다.
2. 작업 명세에 사용자 원문이 보존되고 목표·입력·완료 조건만 담김을 테스트로 확인한다.
3. 완료 조건 검증 명령을 종료 뒤 실행하고, 실패하면 0이 아닌 종료 코드와 실패 이유를 낸다(모의 서버 테스트).
4. `--model` 미지정 시 설정 목록에서 고르고, 입력을 받을 수 없으면 모델 이름 목록을 담은 오류를 낸다.
5. 스모크 과제 3개 기록이 `.local/reports/03-smoke.md`에 있고, 3형식 경로와 배치 골격 확인이 함께 담겼다.
6. 잔여 항목이 `tasks.md`의 `## 잔여` 절에 기록됐다.
7. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), Windows·Linux 동등 확인, 구조 점검 표 산출물·위반 잔여 같은 계획 이관. Plan 03 완료 시 "코딩 한 바퀴" 기본 도구 목록 대조 결과를 스모크 보고에 남긴다.
