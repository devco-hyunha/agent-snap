# 03-4 작업 계획

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 2안 폴백 경로
- 근거: 연구 기록 '03-2·03-4 도구 호출 형식과 제약 생성' 절.
- 범위: 2안 조립, 복원 래더 6단계, 전환 규칙(선언 우선·`auto` 감지·2회 연속), `tool_call_form` 설정 칸(읽기·저장·기본값·예시 파일).
- 금지: 1안 재작성, 다중 호출 파싱, 스키마 압축.
- 확인: 래더 단계별 동작, 전환 판별, 설정 칸 왕복.
- 검증: 게이트 3종.

## 테스트 계획
모의 서버 재료로 네트워크 없이 확인한다. `tool_call_id` 재투입 함정은 06 실측 전까지 기록만 남긴다.

## DoD
AC 1~5 충족, 게이트 3종 통과, `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료.