# 03-9 작업 계획

- 상태: 완료 (착수 승인 2026-12-06. 점검 항목 표 확인·결정 50·51 채택 2026-12-06. T1 리뷰 완료(`docs/reviews/03/03-9-t1-r1.md`), T2 리뷰 완료(`docs/reviews/03/03-9-t2-r1-r4.md`), T3 표 산출·잔여 이관, T4 잔여 해소, T5 재검토 분리 완료. 단위 종합 리뷰 PASS(`docs/reviews/03/03-9-unit-r1.md`, 2026-12-06). `feature/agent-timeout-background` 병합 완료 2026-12-06)
- 선행 계획 잔여: 03-7 `tasks.md`의 `## 잔여` 절을 받는다. Linux 부모 종료 정리는 결정 50(전용 감시 스레드 + `PR_SET_PDEATHSIG`)으로, 정지·재개는 결정 51(확장 없음)로 확정돼 있다. 상세는 03-9 `plan.md`의 `## 근거(선행 계획 잔여)` 절.
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 백그라운드 전환 규칙
- 범위: 전환 조건 3종(600초 초과 예측·백그라운드 명시·사용자 지시), 전환 시 결과 표시, 백그라운드 상태 목록·타입(결정 34 3구분). 부모 종료 정리 구현(결정 50: 전용 감시 스레드 + `PR_SET_PDEATHSIG`, Windows는 핸들 드롭 계승). 전용 스레드 수명 관리 설계도 함께 정한다.
- 금지: 자동 전환. 정지·재개 확장(결정 51).
- 확인: 조건 3종만 전환, 자동 전환 금지, 상태 3구분, Linux 종료 정리 경로(결정 50).
- 검증: 게이트 3종.

### T2 주기 점검·wake
- 범위: 점검 시각 계산·등록, 점검 시 출력·종료 확인, 종료 + 완결 / 미종료 + 증가 판단, 종료 wake.
- 금지: wake를 쓰지 않는 순수 폴링.
- 확인: 점검 등록, 판단 2경로, wake 즉시 발생.
- 검증: 게이트 3종.

### T3 구조 점검 (미커밋 작업 파일 전수)
- 상태: 완료 (r1 표 산출, 잔여 M-1~M-4는 T4에서 해소)
- 범위: 03-9가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).

## 잔여

T3 표 잔여 M-1~M-4를 T4(`docs/tasks/03/09-background/T4-residual-fixes.md`)에서 해소했다. 남지 않는 항목은 없다.

- M-1(major) 해소: `src/tools/background/session.rs`의 `SessionList` 트레이트(구현체·호출부 0건)를 파일째 제거했다. 등록·열람은 `list.rs`의 `register_with_session`·`with_session_mut`가 이미 맡고 있어 제품 동작은 불변(시험 전건 통과로 확인). 파일 삭제는 `.local/delete-pending.md` 경로를 탔다(2026-12-06).
- M-2(minor) 해소: 100줄 트리거 5곳(`src/agent/run.rs`·`src/config/types.rs`·`src/tools/context.rs`·`src/tools/spawn/wait.rs`·`src/tools/run_command/mod.rs`)을 본문으로 재검토했고, 전부 「남기는 예」에 걸리지 않는 유지 판정이다(변경 이유가 하나). 유지 사유: `run.rs`=왕복·전송 대기가 루프 흐름 한 이유, `types.rs`=필드만 담는 데이터 타입 + `Default` 동거 허용, `context.rs`=주입 조립 3생성자가 같은 변경 이유(주입 칸 확장)·승인 표식 접근이 같은 표식 상태를 씀, `wait.rs`=읽기·조립이 대기 결과 처리 한 이유, `run_command/mod.rs`=표시·조립이 도구 계약 한 이유. 분리는 제품 동작을 바꾸는 쪽이라 건드리지 않았다.
- M-3(minor) 해소: `tests/process_tree/tree.rs`의 `run_deadline_expiry_leaves_no_child_or_grandchild`를 기대값(등록 상태 유지·자식 살림)에 맞게 `run_deadline_expiry_keeps_tree_registered_and_alive`로 이름을 고쳤다. `tests/background/wake.rs`의 `START` 중복 사본을 지우고 재료 정본 `materials/clock.rs`(재수출 `materials/mod.rs`)를 쓰게 했다.
- M-4(minor) 해소: 죽은 코드 5종을 지웠다. 「사용 예정」 근거는 문서에 없었다(03-9 계획·spec·결정 문서에 미사용 문구 예약 기록 0건). 네종(`WAKE_STILL_RUNNING`·`WAKE_ENDED`·`WAKE_ENDED_UNKNOWN`·`WAKE_LIST_EMPTY`, ko·en)을 `locale/{ko,en}/run.rs`에서 제거하고, `decision.rs`의 `is_requested`(호출 0건)를 함께 제거했다.
- 재검토 분리(메인 재검토 「하위 책임으로 나눌 수 있다」 3곳, T5 `docs/tasks/03/09-background/T5-split-review.md`): 100줄 트리거에서 잠금 한 곳성이 아니라 성격별 세 갈래로 나뉨을 확인하고 파일로 나눴다. 제품 동작·시험 기대값·시험 개수는 불변이다.
  - `src/tools/background/list.rs` → `list/` 폴더: 골격 `mod.rs`(잠금 필드·행 구조·`unsafe impl Send` 3종·`EntryUpdate`), 등록 `register.rs`(`register`·`register_with_session`), 열람 `read.rs`(`snapshot`·`len`·`is_empty`·`due_indexes`), 갱신 `update.rs`(`set_state`·`update_entry`·`with_session_mut`).
  - `tests/background_state.rs` → `background_state/` 묶음: 골격 `main.rs`, 전환 조건 3종·3구분 `conditions.rs`(재료 5함수 포함), 목록 보존·되살림 `keep.rs`.
  - `tests/execute/materials.rs` → `materials/` 폴더(03-6 T3 선례): 골격 `mod.rs`(선언·재수출), 스크립트 실행 호출 `calls.rs`(`run`·`run_with_timeout`·`run_with_limits`), 설정·폴더 조립 `setup.rs`(`config`·`config_with`·`working_dir_with_file`·`ApproveAll`·`Kit`). 호출부 `use` 경로는 골격 재수출이라 그대로다.
  - 평면 사본 3종(`src/tools/background/list.rs`·`tests/background_state.rs`·`tests/execute/materials.rs`)은 `.local/delete-pending.md`에 등록한 뒤 삭제했다.
  - 검증: 게이트 3종 Windows 종료 코드 0(로그 `.local/gate/t5-win-fmt.log`·`t5-win-clippy.log`·`t5-win-test.log`), WSL 종료 코드 0(로그 `.local/gate/t5-wsl-gate.log`·`t5-wsl-test.log`·`t5-wsl-test-full.log`), 시험 통과 731건·실패 0건(양쪽). 독립 리뷰 재실행 로그는 `.local/gate/t5-rev-test-win.log`·`t5-rev-test-wsl.log`(양쪽 종료 코드 0).
- 구조 점검 재실시(r2, 2026-12-06): T5 분리 후 현재 구조로 미커밋 82건 전수 재점검. 점검 항목 10종 위반 0건, 100줄 트리거 13종 전부 분리 판단 근거 표에 기록. 새 잔여 2건은 판단 기록만 남김(코드 수정 없음):
  - R-1(minor): `src/tools/run_command/mod.rs`의 「결과 표시」(`status_text`) 분리 여부 재검토 — r1에서도 「근거 약함」으로 표기됨.
  - R-2(minor): `src/tools/background/list/update.rs`의 「재확인 창구」(`with_session_mut`) 분리 여부 — `read.rs`로 옮기면 잠금 사용 창구가 파일 둘로 갈려 지금은 유지가 합리적.
  - 표: `docs/tasks/03/09-background/T3-structure-check.md` «구조 점검 표 (r2)».

## 테스트 계획
가짜 시간·가짜 출력으로 네트워크 없이 확인한다. 실제 오래 도는 명령을 쓰지 않는다.

## 문서 연쇄 반영 목록

- `docs/PLAN.md`: 03 행에 03-9 완료 문구 반영(2026-12-06).
- `docs/plans/03-agent-loop-tools.md`: 상태 줄에 03-9 완료·작업 단위 종합 리뷰 PASS 반영.
- `docs/DECISIONS.md`: 결정 50·51 행(채택 2026-12-06)과 결정 45·46의 «다시 볼 점» 해소 표시.
- `docs/RESEARCH.md`: 03-9 정지·재개 확장 검토 행(적용 위치·결정 50·51).
- `docs/research/03-agent-loop-tools.md`: 03-9 절 「정지·재개 확장 검토」 기록.
- `docs/plans/03-agent-loop-tools/09-timeout-background/`: plan·spec·tasks 상태 갱신, `## 잔여` 절에 T3 잔여·T5 분리·구조 점검 재실시(r2) 반영.
- `docs/tasks/03/09-background/`: T1~T5 상태 완료, 라운드 보고 기록.
- `docs/reviews/03/`: 03-9-t1-r1·03-9-t2-r1-r4·03-9-unit-r1 리뷰 기록.
- `harness/PROJECT_RULES.md`: 「파일 삭제 규칙」 휴지통 방식 교체, 「서브 실패 대응」 절 추가, 「위임 프롬프트 오버레이 포인터」 규칙 추가.

## DoD
spec AC 1~9 충족(정본, plan에 요약), 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.