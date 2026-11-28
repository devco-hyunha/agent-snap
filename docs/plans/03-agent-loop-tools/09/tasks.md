# 03-9 작업 계획

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 백그라운드 전환 규칙
- 범위: 전환 조건 3종(600초 초과 예측·백그라운드 명시·사용자 지시), 전환 시 결과 표시.
- 금지: 자동 전환.
- 확인: 조건 3종만 전환, 자동 전환 금지.
- 검증: 게이트 3종.

### T2 주기 점검·wake
- 범위: 점검 시각 계산·등록, 점검 시 출력·종료 확인, 종료 + 완결 / 미종료 + 증가 판단, 종료 wake.
- 금지: wake를 쓰지 않는 순수 폴링.
- 확인: 점검 등록, 판단 2경로, wake 즉시 발생.
- 검증: 게이트 3종.

## 테스트 계획
가짜 시간·가짜 출력으로 네트워크 없이 확인한다. 실제 오래 도는 명령을 쓰지 않는다.

## DoD
AC 1~7 충족, 게이트 3종 통과, `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료. Windows·Linux 동등 확인.