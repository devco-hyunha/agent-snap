# 유지보수: 코어 런타임 프롬프트 · 설정 · 도구 · 감시 배선 복구 — 작업 목록

- 상태: 계획 (승인 대기)
- 상위: [plan.md](plan.md)

## T1: 런타임 시스템 프롬프트 개편 · `prompts/`·`rules/` 외부 파일 · `AGENTS.md` 계층 배선
- 18종 분석 기반 Build/Plan 모드별 시스템 프롬프트, 바이트 예산, 첫 턴 동결, Harness² 외부 파일 로더, `project/hierarchy.rs` 서버 배선.

## T2: 모델 설정(`tool_call_form`/`sampling`) · `/settings` 경로·런타임 반영 · 사이드 채팅 비동기화
- `LoopRequest` 설정 전달, `config_dir` 정본 저장·런타임 반영, 사이드 채팅 `prepare_async()` 및 모델 반영.

## T3: `read_file` 이미지(D84) · `ask_user` 실질의 · 선택 도구 토글 · `execute` 개방(D68)
- 매직 바이트 이미지 블록, `ask_user` 대기/회신, 심볼·웹·`execute` 설정 토글 및 쓰기·명령 도구 개방.

## T4: LSP 세션 재사용(D57) · MCP `export`(D64) · 체크포인트 격리 및 git 선택 복원(D31·D111)
- 세션 단위 LSP 캐시·종료 정리, MCP 프로젝트 공유 export/로드, 전역 static 체크포인트 제거 및 그림자 git 선택 복원.

## T5: 감시·교정 루프(05 AC 6 + 논문군) · 훅 5종 및 재귀 방지(D55)
- `ToolRepeatMonitor` 턴 수명 유지, `detect-only` 발행, 교정 SSE 구분, 작성 문서 자동 감시, 반복 교정 전략(`repetition_penalty`·CUSUM 등), 훅 5종 완성.

## T-FIN: 양쪽 OS 게이트 · 구조 점검 · 독립 리뷰 PASS
- Windows·WSL Rust 게이트 3종 + `cargo deny check` + 프론트 게이트 + 전수 구조 점검 표 + 독립 리뷰 PASS.
