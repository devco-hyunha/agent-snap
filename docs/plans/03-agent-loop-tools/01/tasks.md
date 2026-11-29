# 03-1 작업 계획

- 상태: 완료 (T1 구현 완료·r1 미달(minor 3) 보정 후 r2 PASS 2026-11-29. 리뷰 기록 `docs/reviews/03/03-1-t1-r2.md`)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 Tool 트레이트·결과 타입·컨텍스트·등록 목록 설계
- 범위: `Tool` 트레이트 시그니처, 도구 결과 타입, 도구 컨텍스트 타입, 등록 목록, `executes_writes` 칸, 승인자 인터페이스 선언.
- 금지: 도구 7종 본문 구현, 승인자 기본 구현, 호출 형식 왕복.
- 확인: 트레이트 구현 가짜 도구로 왕복 확인, 등록 목록 이름 조회, 승인자 인터페이스 분리.
- 검증: 게이트 3종.

## 테스트 계획
네트워크 없이 가짜 도구·가짜 승인자로 확인한다. 임시 폴더를 작업 폴더로 주입한다.

## DoD
AC 1~5 충족, 게이트 3종 통과, `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료.