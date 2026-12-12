# 03-3 작업 계획

- 상태: 완료 (착수 승인 완료 2026-11-30. T1~T5 구현·구조 점검·잔여 R1~R14 해소, 독립 리뷰 PASS. PR #21로 `feature/agent` 병합 완료 (2026-12-01). 읽기 상한은 줄 2,000 + 바이트 50KiB 둘 다로 확정(사용자 승인 2026-11-30, 결정 27). 결과 상한 8,192자(결정 28). `.git` 쓰기 거부는 결정 37·유지보수 T7. 유지보수 단위 PASS·T11 PASS·`feature/agent` 병합 완료(2026-12-02))
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 읽기·쓰기·편집 도구
- 범위: `read_file`·`write_file`·`edit_file`(검색-치환, 다중 일치 실패), 읽기 상한과 구간 읽기(결정 27·28).
- 금지: `run_command`, 경로 경계(경계는 T3가 담당).
- 확인: 다중 일치 실패, 큰 파일 거부(정본), `offset`·`limit` 동작.
- 검증: 게이트 3종.

### T2 목록·검색 도구
- 근거: 연구 기록 '03-3 ripgrep 성능과 `.gitignore` 기본 존중' 절.
- 범위: `list_dir`·`glob`·`grep`, 고정 제외(`.git`·`target`).
- 금지: `.gitignore` 규칙 해석.
- 확인: 패턴 일치, 고정 제외.
- 검증: 게이트 3종.

### T3 경로 경계·비밀 차단
- 범위: 작업 폴더 밖 거부(`..`·절대 경로·심볼릭 링크), `snap.jsonc`·`credentials.jsonc` 차단.
- 금지: `.env` 계열(별도 T4), 규칙 일반화.
- 확인: 경계 거부 3종, 차단 읽기·쓰기·목록·검색.
- 검증: 게이트 3종.

### T4 `.env` 계열 차단
- 범위: `.env`·`.env`로 시작하는 파일 읽기·쓰기·목록·검색 차단.
- 금지: 일반 패턴 규칙 확장.
- 확인: 차단 4경로 확인.
- 검증: 게이트 3종.

### T5 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-3이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 산출물: `docs/tasks/03/03-file-tools/T5-structure-check.md`의 라운드 보고, `docs/tasks/03/03-file-tools/T5-structure-check-table.md`의 구조 점검 표

### R5 저장소 전체 구조 점검
- 근거: 잔여 R1~R4 보정 완료 후 저장소 전체로 점검 범위를 넓힘(사용자 지시 2026-11-30).
- 범위: `crates/snap-core/src`, `crates/snap-cli/src`, `crates/snap-core/tests`, `crates/snap-core/Cargo.toml`, `docs/plans`, `docs/tasks`, `docs/reviews`, `docs/research` 전부를 PROJECT_RULES 개발 규칙 ①~⑰에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·변경 이유별 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋·푸시·병합, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다. 판정은 파일을 하나씩 직접 열어 낸다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`, Windows 로컬 + WSL Ubuntu).
- 산출물: `docs/tasks/03/03-file-tools/R5-full-structure-table.md`의 대상 목록·구조 점검 표·라운드 보고

## 테스트 계획
임시 폴더를 작업 폴더로 주입하고 네트워크 없이 확인한다. 사용자 설정 폴더 경로는 02의 `config_dir_in` 주입을 재사용한다.

## 잔여

T5 구조 점검 표(`docs/tasks/03/03-file-tools/T5-structure-check-table.md`)의 위반 7건(major 2·minor 5)을 같은 계획 잔여로 이관한다. 작업 문서: `docs/tasks/03/03-file-tools/R1-R4-structure-residual.md`.

### R1 타입 분리·`support` 나눔 (major 2)
- 상태: 완료 (R1~R4 반영 → 독립 리뷰 r1 미달 minor 2(로그·경로 설명) → 문서 정합 해소 2026-11-30)
- 범위: `crates/snap-core/src/tools/search.rs`의 `SearchLimits`·`SearchReport` 타입 2종을 `crates/snap-core/src/tools/search/types.rs`로 분리(`search/mod.rs`는 로직만). `crates/snap-core/src/tools/support.rs`를 `tools/support/arguments.rs`(인자·경로 해석)와 `tools/support/texts.rs`(실패·성공 문구 조립)로 나눔.
- 금지: 동작 변경, 공개 API 시그니처 변경.
- 확인: 타입 정의 파일과 로직 함수 파일이 분리됨, 각 파일 책임 하나.
- 검증: 게이트 3종.

### R2 시험 재료 합치기 (minor 1)
- 상태: 완료 (R1~R4 반영 → 독립 리뷰 r1 미달 minor 2 → 문서 정합 해소 2026-11-30)
- 범위: `tests/file/materials.rs`·`tests/search/materials.rs`·`tests/guard/materials/mod.rs`의 `AllowAll`·`config`·`approver`·`context_of`·`Workspace` 중복을 `tests/common/materials.rs` 공용 한곳으로 합치고 각 시험 트리에서 import. OS별 링크 창구는 `windows.rs`·`unix.rs` 유지.
- 금지: 시험 동작·단정 규칙 변경.
- 확인: 같은 지식 정본 하나, 시험 3트리가 같은 재료를 씀.
- 검증: 게이트 3종.

### R3 잘림·경로 안내 시험 (minor 3)
- 상태: 완료 (R1~R4 반영 → 독립 리뷰 r1 미달 minor 2 → 문서 정합 해소 2026-11-30)
- 범위: 차단 안내 문구에 경로가 실리지 않는 시험(`tests/guard/block/notice.rs`), `list_dir` 항목 상한 초과 잘림 안내 시험(`tests/search/list/limits.rs`), `glob` 경로 상한 초과 잘림 안내 시험(`tests/search/glob/limits.rs`) 추가.
- 금지: 제품 코드 동작 변경.
- 확인: 상한 초과 안내 수와 경로 미포함 단정.
- 검증: 게이트 3종.

### R5 저장소 자리 정리 (minor 1)
- 상태: 해소 (2026-12-04 확인. 대상 파일 `crates/snap-core/snap.jsonc`는 저장소에 존재하지 않는다. `Test-Path` False, `git ls-files`에도 없음. 03-3 잔여 R5~R14 처리 지시 반영 단계에서 정리됐고 문서 상태 줄만 "계획"으로 남아 있었다. 03-8 착수 전 점검에서 발견해 문서만 해소로 갱신. 코드 변경 없음)
- 범위: `crates/snap-core/snap.jsonc` 미추적 빈 파일을 저장소에 둘 자리가 아니므로 정리 대상으로 본다. 삭제 시 대상·이유·근거를 사용자에게 밝히고 허락을 받는다.
- 금지: 임의 삭제, 코드 변경.
- 확인: 제품 소스에 설정 파일이 섞이지 않음.
- 검증: 주석 전용 경량 게이트.

### R6 계획 세부 순번 폴더 이름 정렬 (minor 1)
- 상태: 완료 (세부 폴더 13종을 `01-tool-trait/` … `13-a-b-tools-3/`로 이름 바꿔 부모 이름 되풀 제거, 문서 연쇄 24종 갱신 2026-11-30)
- 상태: 완료 (R6 구현 2026-11-30. 세부 순번 폴더 13종을 `git mv`로 `01-tool-trait/` … `13-a-b-tools-3/` 이름으로 바꾸고, 문서 연쇄 참조를 전수 갱신했다)
- 범위: `docs/plans/03-agent-loop-tools/` 안의 세부 순번 폴더 이름을 `01-tool-trait/` … `13-a-b-tools-3/`로 바꾼다. 번호는 두 자리를 유지한다.
- 금지: 문서 내용 변경, 참조 없는 자리 만들기.
- 확인: 세부 순번 폴더 두 자리, 문서 연쇄 참조 갱신.
- 검증: 문서 연쇄 확인.

### R7 라운드 로그·리뷰 좌표 정렬 (minor 2)
- 상태: 완료 (2026-11-30. 같은 책임의 라운드 로그를 T-파일 하나에 라운드 절 하나로 합치고, `docs/reviews/02/`의 02-2 계열 이름을 라운드 좌표 한 번만 적는 형태로 정렬. 문서 연쇄 확인으로 닫음)
- 범위: `docs/tasks/02/06/T3-fix-stream-reset.md`·`T3-retry-wrapper.md`, `docs/tasks/02/07/T2-fix-kind-fallback-test.md`·`T2-fix2-kind-fallback-discriminate.md`·`T4-fix-discovery-secret.md`, `docs/tasks/02/07/unit-fix-discovery-window.md`의 라운드 로그 쪼개기와 `docs/reviews/02/02-2-r1-r1.md` 계열 라운드 좌표 표기를 한 파일·한 좌표로 정렬한다.
- 금지: 라운드 보고 내용 삭제.
- 확인: 라운드 절 하나, 라운드 좌표 중복 없음.
- 검증: 문서 연쇄 확인.
- 결과 경로: 라운드 로그는 `docs/tasks/02/06/T3-retry-wrapper.md`, `docs/tasks/02/07/T2-fix-kind-fallback-test.md`, `docs/tasks/02/07/T4-discovery.md` 한 개씩에 모았다. 리뷰 기록 이름은 `docs/reviews/02/02-2-r1-1.md`·`02-2-r1-2.md`·`02-2-r2-1.md`·`02-2-r2-2.md`·`02-2-r3-1.md`·`02-2-r3-2.md`·`02-2-r3-3.md`·`02-2-r3-4.md`·`02-2-r3-5.md`·`02-2-r4-1.md`·`02-2-r4-2.md`로 정렬했다.

### R9 `tests/agent` 본문 조립 중복 정리 (major 1)
- 상태: 완료 (독립 리뷰 PASS `docs/reviews/03/03-3-r8-r14-r1.md`. 게이트 3종 Windows·WSL Ubuntu 통과, 시험 565개 동수 2026-11-30)
- 범위: `crates/snap-core/tests/agent/broken_arguments.rs`의 시험 2종이 같은 추출 사슬(`requests().snapshot()` → 본문 JSON 해석 → `messages` 배열 → `role == "tool"` 메시지 → `content` 문자열)을 35줄씩 복제한 자리를 정리한다. `round_trip.rs`의 파일 지역 보조 `body_of`를 `loop_materials.rs`의 공용 보조로 옮겨 시험 2종과 `temperature.rs`가 함께 쓰게 한다. 두 시험은 결과를 받아 단정만 남긴다.
- 금지: 시험 단정·통과 개수 변경, 제품 코드 변경.
- 확인: 같은 사슬의 복제 0, `tests/agent` 트리의 본문 해석 보조 한곳, `broken_arguments.rs` 줄 수 감소.
- 근거: PROJECT_RULES 개발 규칙 "시험에도 같은 기준을 적용한다. 시험 파일은 변경 이유 기준으로 나눈다."와 "한 파일에 동작을 쌓지 않는다. 같은 변경 이유(책임)가 둘 이상이면 파일로 나눈다."에 대한 위반이다. 두 시험이 같은 추출 절차를 35줄씩 복제한 것은 변경 이유가 같은 동작을 두 파일에 쌓은 것이다.
- 검증: 게이트 3종 (Windows + WSL Ubuntu).

### R12 `tests` 100줄 초과 SRP 근거 기록 (minor 12)
- 상태: 완료 (12종 전부를 Read로 열어 책임 하나씩으로 판단해 유지. 근거 표 `docs/tasks/03/03-file-tools/R12-srp-basis.md` 2026-11-30. 유지 12종·분리 이관 0건)
- 범위: 100줄을 넘긴 시험 파일 12종의 SRP 검토 판단 근거를 기록한다. 대상: `tests/model_ops/reject.rs`(111줄), `tests/sse/lines.rs`(170줄), `tests/sse/delta/tool_calls.rs`(114줄), `tests/sse/delta/usage.rs`(105줄), `tests/sse/error/redact.rs`(180줄), `tests/retry/after/date.rs`(103줄), `tests/retry/decide/backoff.rs`(131줄), `tests/retry/decide/give_up.rs`(101줄), `tests/retry/decide/header.rs`(135줄), `tests/mock_server/connections.rs`(125줄), `tests/mock_server/fixtures.rs`(155줄), `tests/mock_server/checks/stream_stop.rs`(116줄). 파일마다 책임을 판단해 근거를 `docs/tasks/03/03-file-tools/R5d-tests-02-table.md`의 라운드 보고에 남긴다. 분리로 판단한 파일은 같은 계획 잔여로 별도 이관한다.
- 금지: 코드 변경, 시험 단정 변경.
- 확인: 12종 전부에 근거 한 줄씩 기록.
- 검증: 문서 연쇄 확인.

### R13 `tests/model/status.rs` 요구 분리 (minor 1)
- 상태: 완료 (독립 리뷰 PASS `docs/reviews/03/03-3-r8-r14-r1.md`. 게이트 3종 Windows·WSL Ubuntu 통과, 시험 565개 동수 2026-11-30)
- 범위: `crates/snap-core/tests/model/status.rs`의 머리 독스트링이 "02-6 재시도 규칙(재시도 후보만 재시도)과 오류 가리기를 함께 봄"으로 서로 다른 요구 두 개를 밝히고 있다. 재시도 규칙 시험과 오류 가리기 시험을 책임별 파일로 나눈다.
- 금지: 시험 단정·통과 개수 변경.
- 확인: 머리 독스트링에 변경 이유 하나, `cargo test` 통과.
- 검증: 게이트 3종 (Windows + WSL Ubuntu).

### R14 `example/paths.rs` 함수 1개 전용 파일 정리 (minor 1)
- 상태: 완료 (독립 리뷰 PASS `docs/reviews/03/03-3-r8-r14-r1.md`. 게이트 3종 Windows·WSL Ubuntu 통과, 시험 565개 동수 2026-11-30)
- 범위: `crates/snap-core/tests/example/paths.rs`의 `example_path` 함수 1개 전용 파일이다. 예시 시험 본문이 직접 쓰게 하거나 같은 묶음의 재료 파일에 합친다.
- 금지: 시험 로직·단정 변경, 시험 통과 개수 변경.
- 확인: 함수 1개 전용 파일 0, `cargo test` 통과.
- 검증: 게이트 3종 (Windows + WSL Ubuntu).

### R10 `tests/agent` 접두·단일 파일 폴더 정리 (minor 2)
- 상태: 완료 (독립 리뷰 PASS `docs/reviews/03/03-3-r8-r14-r1.md`. 게이트 3종 Windows·WSL Ubuntu 통과, 시험 565개 동수 2026-11-30)
- 범위: `crates/snap-core/tests/agent/unsupported_status.rs`·`unsupported_stop.rs`의 `unsupported` 접두 2종을 `agent/unsupported/` 하위 폴더로 묶는다. `crates/snap-core/tests/common/materials.rs`는 `tests/common`에 파일 한 종만 들어온 단일 파일 폴더이므로, 각 시험 트리가 이 재료를 직접 쓰게 배치 자리를 다시 본다.
- 금지: 시험 로직·단정 변경, 시험 통과 개수 변경.
- 확인: 같은 접두 파일이 한 폴더에 둘 이상 남지 않음, 파일 하나만 있는 폴더 0, `cargo test` 통과.
- 근거: `tests/common/materials.rs` 자리 판단은 `docs/tasks/03/03-file-tools/R10-common-materials.md`에 남겼다. 각 시험 트리 `main.rs`의 `#[path = "../common/materials.rs"]` 재사용이 위임 문안의 목표이고, 코드 이동은 메인 승인에 따르는 잔여로 이관한다.
- 잔여 보정 결과 (2026-11-30): 사용자 승인으로 `tests/shared.rs`로 올려 폴더를 없애는 이동을 시도했다. cargo가 `tests/shared.rs`를 독립 시험 타깃으로 잡아 WSL clippy가 `new_without_default`로 실패하고 0개 시험 타깃이 생겼다. 재료 파일은 시험 타깃이 아닌 폴더 안에 있어야 하는 cargo 구조라 사용자 승인으로 되돌렸다. `tests/common/materials.rs` 현행 유지가 정답이며 근거는 `R10-common-materials.md`에 있다.
- 검증: 게이트 3종 (Windows + WSL Ubuntu).

### R11 `cancel/materials.rs` 함수 1개 전용 파일 정리 (minor 1)
- 상태: 완료 (독립 리뷰 PASS `docs/reviews/03/03-3-r8-r14-r1.md`. 게이트 3종 Windows·WSL Ubuntu 통과, 시험 565개 동수 2026-11-30)
- 범위: `crates/snap-core/tests/client/cancel/materials.rs`의 `cancel_after` 함수가 함수 1개 전용 파일이다. 취소 시험 본문이 직접 쓰게 `cancel/stream.rs`로 합쳤다. 보정(사용자 승인 2026-11-30): 합친 뒤 `cancel/` 폴더가 파일 한 종만 담게 되어 "파일 하나를 폴더로 감싸지 않는다"에 걸렸다. `cancel/stream.rs`를 `tests/client/cancel_stream.rs`로 평면화하고 골격 파일 `cancel.rs`를 삭제했다. `main.rs`의 선언을 `mod cancel_stream;`으로, `retry_wrapper/cancel.rs`의 import를 `crate::cancel_stream::cancel_after`로 바꿨다.
- 금지: 시험 로직·단정 변경, 시험 통과 개수 변경.
- 확인: 함수 1개 전용 파일 0, `cargo test` 통과.
- 검증: 게이트 3종 (Windows + WSL Ubuntu).

### R8 `tests/client` 접두 하위 폴더 묶기 (minor 6)
- 상태: 완료 (독립 리뷰 PASS `docs/reviews/03/03-3-r8-r14-r1.md`. 게이트 3종 Windows·WSL Ubuntu 통과, 시험 565개 동수 2026-11-30)
- 범위: `crates/snap-core/tests/client/`의 접두 되풀 6개 묶음을 하위 폴더로 묶는다. `stream_contract`·`stream_echo`·`stream_open`·`stream_payload`·`stream_redact`·`stream_transport` 6종은 `client/stream/`로, `request.rs`·`request_body.rs`는 `client/request/`로, `restore.rs`·`restore_timings.rs`는 `client/restore/`로, `timeout.rs`·`timeout_connect.rs`는 `client/timeout/`로, `connect_kinds.rs`·`connect_redact.rs`는 `client/connect/`로, `retry_after.rs`는 `retry/` 폴더 안으로 옮긴다. 묶는 파일은 `mod.rs` 선언 골격으로 모이고, `main.rs`의 `mod` 선언과 `#[path]` 경로를 함께 갱신한다.
- 금지: 시험 로직·단정 변경, 시험 통과 개수 변경.
- 확인: 같은 접두 파일이 한 폴더에 둘 이상 남지 않음, `main.rs` 선언이 새 골격과 일치, `cargo test` 통과.
- 검증: 게이트 3종 (Windows + WSL Ubuntu).

### R4 `guard` 접두 하위 폴더 묶기 (minor 1)
- 상태: 완료 (R1~R4 반영 → 독립 리뷰 r1 미달 minor 2 → 문서 정합 해소 2026-11-30)
- 범위: `crates/snap-core/src/tools/guard.rs`·`src/tools/path_guard.rs`·`src/tools/secret_guard.rs`를 `src/tools/guard/` 하위 폴더로 묶는다. `guard.rs`는 `guard/mod.rs` 선언·재수출 골격으로, 검사 창구는 `guard/entry.rs`로, `path_guard.rs`는 `guard/path.rs`로, `secret_guard.rs`는 `guard/secret.rs`로 옮긴다.
- 금지: 로직 변경, 공개 API 시그니처 변경.
- 확인: 파일 이름에 접두 되풀 없음, `mod.rs`는 선언·재수출만, 호출부 import 갱신.
- 검증: 게이트 3종.

## DoD
AC 1~6 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.