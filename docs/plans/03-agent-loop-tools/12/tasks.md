# 03-13 작업 계획 (배치 골격 3차)

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 심볼 도구
- 근거: 연구 기록 '03-13 심볼 탐색 라이브러리' 절.
- 범위: 기호 위치 탐색 도구, 경계·크기 규칙, 기존 라이브러리 채택.
- 금지: 자체 파서 개발.
- 확인: 위치 탐색, 상한 초과 잘림.
- 검증: 게이트 3종.

### T2 훅
- 범위: 도구 실행 전·후 지점, 승인 게이트 결합, 훅 설정 자리.
- 금지: 무승인 훅 실행, 훅 언어 확장.
- 확인: 전·후 실행, 게이트 통과.
- 검증: 게이트 3종.

### T3 MCP 확장
- 범위: 외부 도구 서버의 도구를 `Tool` 트레이트 등록으로 연결, 승인 규칙 결합.
- 금지: MCP 서버 구현.
- 확인: 등록 참여, 쓰기·명령 승인, 경계·차단 적용.
- 검증: 게이트 3종.

### T4 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-13이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).

## 테스트 계획
가짜 MCP 서버 재료로 네트워크 없이 확인한다.

## DoD
AC 1~6 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.