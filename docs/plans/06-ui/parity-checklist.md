# 06-ui 타 코딩 에이전트 동등성 대조표 (정본)

- 기준일: 2027-01-02 (완료 기획 `01`~`06-6`, 예정 로드맵 `07`~`12`, 실제 코드 전수 대조)
- 비교 기준: Cursor · Claude Code · Windsurf · OpenCode · Codex
- 운영 규칙: 새 세부 기획이나 착수 전 점검 시 이 표에서 해당 단계에 배정된 항목을 빠짐없이 확인하고, 완료 시 상태를 `완료`로 갱신한다.

## 1. 코어 런타임 · 프로토콜 · 도구

| ID | 항목 | 상태 | 배정 계획 |
|---|---|---|---|
| P-CORE-01 | OpenAI `tool_calls` · `tool_call_id` 프로토콜 정식 직렬화 | 완료 | `07-core-runtime-wiring` |
| P-CORE-02 | `ModelConfig` 전 필드(`tool_call_form`·`sampling`·`max_tool_rounds`·`reasoning`·`extra`) 실전달 | 완료 | `07-core-runtime-wiring` |
| P-CORE-03 | `snap run` 단발 실행 `request.model_id` 대입 버그 수정 | 완료 | `07-core-runtime-wiring` |
| P-CORE-04 | `run_command` 실패 시에도 8,192자 출력 상한(결정 28) 적용 | 완료 | `07-core-runtime-wiring` |
| P-CORE-05 | 도구 인자 `Tool::schema()` 기반 JSON 스키마 일괄 검증 | 완료 | `07-core-runtime-wiring` |
| P-CORE-06 | MCP `stdio` `args`·`env` 및 원격 `headers` 지원 + `export`·프로젝트 선언 로드 | 완료 | `07-core-runtime-wiring` |
| P-CORE-07 | 승인 규칙 `resource`가 명령 문자열·파일 경로까지 매칭 | 완료 | `07-core-runtime-wiring` |
| P-CORE-08 | `edit_file` 다중 편집·`replace_all`·들여쓰기 완화 매칭·mtime 검사·diff 미리보기 + `delete_file`·`move_file` | 완료 | `07-core-runtime-wiring` |
| P-CORE-09 | `grep` 옵션(`-i`·glob/타입 필터·문맥 줄·파일명만 출력) 및 `glob` mtime 정렬 | 완료 | `07-core-runtime-wiring` |
| P-CORE-10 | LSP 세션 단위 재사용 + 편집 직후 자동 진단 피드백(Diagnostics-on-Edit) | 완료 | `07-core-runtime-wiring` |
| P-CORE-11 | 다종 `@` 컨텍스트 서버 주입 API(`@folder`·`@diff`·`@symbol`·`@terminal`·`@url`·`@rules`·`@session`) | 부분(파일만) | `08-context-memory-engine` |
| P-CORE-12 | Prompt Caching 헤더/필드 및 턴 비용·예산 상한 추적 | 미구현 | `08-context-memory-engine` |
| P-CORE-13 | `snap-core` 런타임 `config.language` ↔ `locale/` 전환 | 미구현 | `09-integration` |
| P-CORE-14 | 구조화 Git 도구(`git_status`/`diff`/`log`/`commit`/`branch`)·Todo/Task 도구 | 미구현 | `12-next-gen` (12a) |
| P-CORE-15 | 서브에이전트 생성/위임·한 턴 읽기 전용 병렬 도구 실행·백그라운드 조회/로그/종료·`run_command` 실시간 스트리밍 | 미구현 | `12-next-gen` (12a) |
| P-CORE-16 | MCP Resources·Prompts·Roots·동적 갱신 + 셸 명령 훅·matcher·`.snap/hooks.json` + 스킬/커스텀 `/` 런타임 | 미구현 | `12-next-gen` (12b) |
| P-CORE-17 | Git Worktree 격리·모델 라우팅·OS 실행 샌드박스 | 미구현 | `12-next-gen` (12c) |

## 2. 입력창 · 컨텍스트 · 대화 · 승인 · 우측 5탭 · 설정 (UI/서버)

| ID | 항목 | 상태 | 배정 계획 |
|---|---|---|---|
| P-UI-01 | `+ 컨텍스트` 팝업 & `@` 멘션 7종(파일·폴더·Diff·심볼·터미널·규칙·URL·세션) + 중간 커서 인식 | 부분(파일·이미지만) | `maintenance/06/ux-parity` |
| P-UI-02 | `/` 슬래시 목록 정합(`/models` 노출)·확장 명령·커스텀 명령 | 부분 | `maintenance/06/ux-parity` |
| P-UI-03 | 입력 히스토리(`↑`/`↓`) · 일반 파일/코드 드래그·붙여넣기 · 코드/터미널 선택 영역 첨부(`@file:L1-L20`) | 미구현/부분 | `maintenance/06/ux-parity` |
| P-UI-04 | 키보드 단축키 확장(`Ctrl+N`, `Ctrl+,`, `Esc` 중단, 탭 전환) 및 단축키 안내/설정 | 부분(5종만) | `maintenance/06/ux-parity` |
| P-UI-05 | 코드블록 파일 적용·터미널 실행 · 도구 카드 긴 결과 접기·구조화 인자 · Thinking 스트리밍 상태/소요 시간 | 부분 | `maintenance/06/ux-parity` |
| P-UI-06 | 메시지 실제 턴 되감기 편집·재생성 · 오류 상세/SSE 재연결 배너 · 대화 내보내기(MD/JSON) | 부분/미구현 | `maintenance/06/ux-parity` |
| P-UI-07 | 승인 패턴 규칙 조회·삭제 UI/API · 체크포인트 Diff 미리보기 | 미구현 | `maintenance/06/ux-parity` |
| P-UI-08 | 파일 탭 편집/저장·파일 CRUD·전역 텍스트 검색(grep)·컨텍스트 추가 | 부분(읽기 전용) | `maintenance/06/ux-parity` |
| P-UI-09 | 변경(Diff) 탭 스테이징·Hunk 단위 되돌리기·커밋 UI/API | 부분(파일 되돌리기만) | `maintenance/06/ux-parity` |
| P-UI-10 | 사이드 채팅 마크다운·스트리밍·메인 승격 + 터미널 출력 컨텍스트 첨부 | 부분 | `maintenance/06/ux-parity` |
| P-UI-11 | 세션 목록 검색·필터 | 부분 | `maintenance/06/ux-parity` |
| P-UI-12 | 설정 UI 완성(모델·엔드포인트·API 키·규칙·단축키) | 부분(큐·테마·글꼴만) | `maintenance/06/ux-parity` |
| P-UI-13 | `ask_user` 질문형 서버 대기/회신 · 체크포인트 선택 턴 복원 · 도구/감시 토글 | 완료 | `07-core-runtime-wiring` |
| P-UI-14 | 멀티 워크스페이스 전환 UI + 터미널 멀티탭 | 미구현/부분 | `09-integration` |
| P-UI-15 | 브라우저 탭 스크린샷·요소 선택·내비게이션·`Take control` | 부분(iframe만) | `12-next-gen` (12d) |
| P-UI-16 | MCP · 스킬 · 훅 관리 UI | 미구현 | `12-next-gen` (12b) |

## 3. 데스크톱 앱(`snap-app`) · 통합 · 음성 · A2UI · 배포

| ID | 항목 | 상태 | 배정 계획 |
|---|---|---|---|
| P-APP-01 | `snap ui` CLI 런처 + Tauri 내장 Axum 통합 + 작업 폴더 전달 + 종료 정리(graceful shutdown·PTY 회수) | 미구현 | `09-integration` |
| P-APP-02 | 기동 실패 안내 UX(무음 종료 제거·온보딩) + 포트 충돌 폴백/단일 인스턴스 | 미구현 | `09-integration` |
| P-APP-03 | 네이티브 다이얼로그(폴더·파일·저장) + 창 상태 저장 + 알림 트레이(결정 98) + OS 알림(승인/완료) | 미구현 | `09-integration` |
| P-APP-04 | 네이티브 메뉴·줌·DevTools 토글 + CSP 최소 허용 적용 + 외부 링크 OS 브라우저 위임 + 로컬 CA 안내 | 미구현 | `09-integration` |
| P-APP-05 | `browser-test.md` 이관 LLM 대면 8건 + `J3` + 번들/초기 로딩 실측 | 미구현 | `09-integration` |
| P-APP-06 | 음성 입력(WebView2 `navigator.gpu` 실측·마이크 권한·286MB 모델 전달·Push-to-talk·사전 편집 UI) | 미구현 | `10-voice` |
| P-APP-07 | A2UI 부분 적용(로컬 LLM 스모크 기준·XSS/화이트리스트 보안 경계 포함) | 미구현 | `11-a2ui` |
| P-APP-08 | 데스크톱 패키징(MSI/NSIS/AppImage/deb)·코드 서명·자동 업데이트 + `wry` 자식 웹뷰 2차 | 미구현 | `12-next-gen` (12d) |
