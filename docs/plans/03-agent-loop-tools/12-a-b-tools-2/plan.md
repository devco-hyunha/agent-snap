# 03-13 배치 골격 3차: 심볼 도구·훅·MCP: 상세 기획

- 상태: 계획
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [11](../11-a-b-tools/plan.md)(03-12)

## 목적

심볼 단위 코드 탐색 도구, 도구 실행 전후 훅, 외부 도구 서버(MCP) 확장을 붙인다.

## 범위(In)

- 심볼 도구 7종(결정 32). 파일 경계 규칙(03-3)과 결과 크기 상수를 함께 쓴다.
  - `find_symbol`: 이름으로 심볼 위치를 찾는다.
  - `file_symbols`: 파일 안 심볼 개요 목록을 낸다.
  - `find_refs`: 심볼의 참조 지점 목록을 낸다.
  - `find_declaration`: 심볼의 선언 위치를 낸다.
  - `replace_symbol`: 심볼 단위로 코드를 교체한다(승인 게이트 통과, 체크포인트(03-11)와 연동).
  - `rename_symbol`: 심볼 이름을 바꾼다(교체와 같은 승인 게이트).
  - `file_diagnostics`: 파일의 진단 목록(컴파일·정적 진단)을 낸다.
- 훅: 도구 실행 전·후에 끼우는 지점. 훅은 승인 규칙(03-11)과 같은 게이트를 지난다. 훅 설정은 프로젝트 규칙 파일(AGENTS.md 자리)에 둔다.
- MCP 확장: 외부 도구 서버의 도구를 `Tool` 트레이트(03-1) 등록으로 붙인다. MCP 도구는 이름·설명·인자 스키마를 등록하고, 쓰기·명령 동작은 승인 규칙을 지난다.

## 비범위(Out)

- 심볼 파서 자체 개발: 기존 라이브러리 채택.
- 훅 스크립트 언어 확장: 03-8 엔진 재사용 범위만.
- MCP 서버 자체 구현: 범위 밖.

## 설계 근거

- opencode·Codex 도구 설계 참고: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-1 도구 인터페이스와 작은 모델 논문' 절의 '에이전트 도구 설계 참고' 항목.
- 훅·MCP 확장 지점: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-13 훅·MCP 확장 지점' 절. 훅은 이벤트→필터→핸들러 3중 구조와 최소 이벤트 5종, MCP는 stdio·remote 선언과 서버별 승인 모드를 근거로 쓴다.
- 결정 24: MCP 도구도 동작 단위 승인 대상.
- 결정 25: MCP 도구는 형식 1안 등록 경로와 같은 등록 구조를 쓴다.
- 심볼 탐색 라이브러리(tree-sitter 0.27.2 MIT·MSRV 1.90, 언어별 파서 23종. 하이라트 전용·Rust 전용 후보는 기각): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-13 심볼 탐색 라이브러리' 절.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 심볼 도구 | 기호 위치 탐색 도구, 경계·크기 규칙 | 자체 파서 개발 | 심볼 도구 + 시험 | cargo fmt/clippy/test | 03-3 |
| T2 훅 | 실행 전·후 지점, 승인 게이트 결합 | 무승인 훅 실행 | 훅 지점 + 시험 | cargo fmt/clippy/test | 03-11 |
| T3 MCP 확장 | 외부 도구 등록, 승인 규칙 결합 | 서버 구현 | MCP 등록 + 시험 | cargo fmt/clippy/test | 03-1·03-11 |
| T4 구조 점검 (미커밋 작업 파일 전수) | 03-13이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1~T3 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/12-symbol-hooks/T1-symbol-tools.md` | 심볼 도구 | 계획 |
| `docs/tasks/03/12-symbol-hooks/T2-hooks.md` | 훅 | 계획 |
| `docs/tasks/03/12-symbol-hooks/T3-mcp.md` | MCP 확장 | 계획 |
| `docs/tasks/03/12-symbol-hooks/T4-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 계획 |

## AC

1. 심볼 도구 7종(`find_symbol`·`file_symbols`·`find_refs`·`find_declaration`·`replace_symbol`·`rename_symbol`·`file_diagnostics`)이 각 동작을 하고, 결과 크기가 상수를 넘으면 잘라 전달한다. 교체·이름 바꾸기는 승인 게이트를 지나고 체크포인트와 연동됨을 테스트로 확인한다(결정 32).
2. 훅이 도구 실행 전·후에 실행되고, 훅 동작은 승인 규칙을 지난다.
3. MCP 도구가 `Tool` 트레이트 등록으로 루프에 참여한다.
4. MCP 도구의 쓰기·명령 동작이 승인 규칙을 지난다.
5. 경계 규칙·비밀 파일 차단이 심볼·MCP 결과에도 적용된다.
6. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), Windows·Linux 동등 확인, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
