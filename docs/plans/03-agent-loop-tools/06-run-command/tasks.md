# 03-6 작업 계획

- 상태: 완료 (T1 r5 PASS, T2 완료, T3 해소, 작업 단위 전체 리뷰 PASS. PR #24로 `feature/agent` 병합 완료 2026-12-02. 경계·stdin은 유지보수 `03-boundary-read-fix` T2·결정 40·단위 PASS·T11 PASS·`feature/agent` 병합 완료(2026-12-02))
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 run_command·승인자
- 근거: 연구 기록 '03-6 승인 화면 표시' 절.
- 범위: `run_command` 도구 본문, 승인자 기본 구현(L1), 실행·승인 deadline, 동작 단위 승인 표시, 상수·locale 배치.
- 승인 응답 값 5종(`Approved`·`Rejected`·`Expired`·`Missing`·`Cancelled`)을 `Approval`에 두고, `Expired`·`Missing`·`Cancelled`는 거부로만 취급한다.
- 설정 `Config`에 `agent` 섹션을 추가하고 `run_command_deadline`·`approval_deadline`를 초 단위로 읽는다 (02 설정 읽기 규칙 준수).
- 승인 대기는 `tokio::select!`로 승인자 응답·승인 deadline·취소를 함께 듣는다.
- 승인 표식은 호출 단위로 소비한다. 승인된 호출 하나만 실행하고 같은 판의 다음 호출은 다시 승인자를 탄다. 승인된 호출이 끝나면 표식을 제거한다.
- 금지: 프로세스 트리 종료(03-7), 백그라운드 전환·주기 확인(03-9), 콘솔(04), L2·L3.
- 확인: 미승인 미실행, 승인 만료 거부, 실행 만료 백그라운드 표시, 문구 배치.
- 검증: 게이트 3종.
- 이관: `run_command` 도구 등록 지점은 03-5의 `snap-cli`가 빈 실행 파일(`fn main() {}`)이라 없다. 등록은 04-1 잔여로 이관한다(04-1 CLI 도구 등록 목록에 `run_command` 포함).

### T2 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-6이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 산출물: `docs/tasks/03/06-run-command/T2-structure-check.md`의 구조 점검 표
- 상태: 완료 (2026-12-02 전수 표 채움, `cargo fmt --check` 통과, 위반 2건 잔여 이관 → T3에서 해소, T3 신규 5종 열 추가)

### T3 잔여 2건 보정 (승인 판별 분리·시험 재료 분리)
- 범위: 잔여 2건을 코드에 반영한다. 승인 판별·조립 4함수를 `crates/snap-core/src/tools/approval/call.rs`로 옮기고, `tests/run_command/materials.rs`를 승인자 재료와 폴더·설정 재료로 나눈다.
- 금지: 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경, 커밋·푸시·병합.
- 확인: `agent/tool/run.rs`는 `run_call`만 남고, `run_command` 시험 29종 그대로 통과.
- 검증: 게이트 3종 (Windows 로컬·WSL Ubuntu).
- 산출물: `docs/tasks/03/06-run-command/T3-residual-fix.md` 라운드 보고
- 상태: 완료 (2026-12-02 이동·분리 반영, 독립 리뷰 r1 minor 2건 해소, 게이트 3종 Windows·WSL 통과, 잔여 2건 해소. 골격은 저장소 관례대로 `materials/mod.rs`로 통일하고 `materials.rs`는 삭제)

## 잔여

- `crates/snap-core/src/agent/tool/run.rs`: 도구 호출 실행(`run_call`)과 승인 판별·조립(`approval_of`·`reason_of`·`approval_action`·`command_fields`)을 한 파일에 둠. 승인 판별 4함수를 `tools/approval/`로 옮기는 분리를 검토할 것 (T2 구조 점검 2026-12-02, 책임 둘 이상 몰린 파일). → 완료 (T3 2026-12-02: 4함수를 `crates/snap-core/src/tools/approval/call.rs`로 옮기고 `agent/tool/run.rs`는 `run_call`만 남김. 상세 `docs/tasks/03/06-run-command/T3-residual-fix.md`)
- `crates/snap-core/tests/run_command/materials.rs`(208줄): 가짜 승인자 5종과 작업 폴더·설정·컨텍스트 재료와 명령 재료를 한 파일에 둠. 승인자 재료와 폴더·설정 재료로 나누는 분리를 검토할 것 (T2 구조 점검 2026-12-02, 100줄 초과·책임 셋). → 완료 (T3 2026-12-02: `materials/approver.rs`·`materials/setup.rs`로 나누고 골격 `materials.rs`는 선언·재수출만 둠. 셸 명령 재료 `STDERR_COMMAND`는 `commands/mod.rs`로 옮김. 상세 `docs/tasks/03/06-run-command/T3-residual-fix.md`)
- 미비로 남긴 자리(잔여로 두지 않음): `crates/snap-core/src/agent/loop_record.rs`의 상한 판별 `at_round_limit`, `crates/snap-core/src/tools/context.rs`의 승인 표식 4함수.

## 테스트 계획
가짜 승인자를 주입하고 네트워크 없이 확인한다. 실제 명령 실행이 필요한 시험은 짧은 표준 명령만 쓰고 임시 스크립트를 만들지 않는다.

## DoD
AC 1~11 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.

## 유지보수 연결
- 경계·stdin 보정: `docs/plans/maintenance/03-boundary-read-fix/plan.md` T2, 결정 40.
- 문서 정합: 같은 유지보수 T6.