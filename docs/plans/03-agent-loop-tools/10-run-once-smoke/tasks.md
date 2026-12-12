# 03-10 작업 계획 (배치 골격 1차)

- 상태: 완료 (`feature/agent` 병합 완료(2026-12-07). 착수 승인 2026-12-07, 브랜치 `feature/agent-batch-skeleton`). T1·T2·T3·T4 완료(리뷰 PASS), 잔여 1 완료(2026-12-07). 플랜 전체 완료.
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 계획 모드
- 범위: 읽기·검색만 허용 모드, 쓰기·명령 닫기, 거부 문구(locale).
- 금지: 쓰기 개방, 승인 규칙과 결합.
- 확인: 모드에서 쓰기·명령 거부, 읽기·검색 통과.
- 검증: 게이트 3종.
- 상태: 완료 (2026-12-07, 리뷰 PASS `docs/reviews/03/03-10-t1.md`). 커밋은 플랜 전체 완료 시 한 번.

### T2 승인 규칙 골격(L1)
- 근거: 연구 기록 '03-10 승인 규칙 테이블 설계' 절.
- 범위: 규칙 테이블 3열(`action`·`resource`·`effect`) 골격, `deny → ask → allow` 판정 순서, L1 판정, 동작 단위 기준, 상태 저장 구조 확장.
- 금지: 패턴 자동 허용, 세션 동안 허용, L2·L3 판정 구현(06 배치 항목).
- 확인: L1 확인 판정, 규칙 테이블 판정 순서, 동작 단위 판별, L2·L3 상수 선언.
- 검증: 게이트 3종.
- 상태: 완료 (2026-12-07, 리뷰 PASS `docs/reviews/03/03-10-t2.md`). 커밋은 플랜 전체 완료 시 한 번.

### T3 ask_user
- 범위: 질문 생성·기록·대기, 도구 등록 참여.
- 금지: 임의 진행.
- 확인: 질문 생성, 배치 기록·대기.
- 검증: 게이트 3종.
- 상태: 완료 (2026-12-07, 리뷰 PASS `docs/reviews/03/03-10-t3.md`). 커밋은 플랜 전체 완료 시 한 번.

### T4 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-10이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 상태: 완료 (2026-12-07, 대상 59개 전수 표 산출물 `docs/tasks/03/10-plan-mode/T4-structure-check.md`, 위반 1건은 아래 `## 잔여` 이관).

## 잔여
없음. (잔여 1 `tests/plan_mode/reject.rs` 분리는 2026-12-07 완료. "상태 왕복"을 `state_round_trip.rs`로 분리, "거부·통과"는 `reject.rs`에 그대로.)

## 테스트 계획
가짜 승인자·가짜 입력으로 네트워크 없이 확인한다.

## DoD
AC 1~6 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.