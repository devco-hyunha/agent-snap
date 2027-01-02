# ux-parity 작업 목록 (Tasks)

- 상위 계획: [plan.md](plan.md) · 상세 명세: [spec.md](spec.md)

## 단계별 작업

### 1단계 (T1): 입력창 · 다종 `@` · `/` · 히스토리 · 단축키 (`P-UI-01`~`P-UI-04`)
- 백엔드 `GET /commands`(결정 116 우선순위: 프로젝트 → 사용자 → 내장 폴백) 추가.
- 프론트 `+ 컨텍스트` / `@` 8종 팝업 + 중간 커서 자동완성 + `TurnRequestBody.context_items` 전송 연결.
- `/` 팝업 `/models` 복구 + `/new`·`/undo`·`/diff`·`/export`·커스텀 명령 연동.
- 입력 히스토리(`↑`/`↓`), 일반 파일/스니펫 드롭·붙여넣기, 전역 단축키 확장(`Ctrl+N`, `Ctrl+,`, `Esc` 중단, `Ctrl+1~5`) + `check-is-input.ts` `isContentEditable` 보강 + 단축키 안내 모달.
- 확인: Rust 게이트 3종, `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test`.

### 2단계 (T2): 대화 · 실제 턴 되감기 · 배너 · 승인 패턴 · 체크포인트 Diff (`P-UI-05`~`P-UI-07`)
- 백엔드 `CHECKPOINT_RESTORE_ROUTE_PATH` `turn_index` 지원(결정 124), `CHECKPOINT_DIFF_ROUTE_PATH`, `GET/DELETE /approval/patterns`(결정 30 정합: `config_dir` 기준·`BLOCKED_FILE_NAMES` 반영·원자 저장) 추가.
- 프론트 코드블록 `파일 적용`/`터미널 실행`, 도구 카드 접기·구조화 인자·파일 이동, Thinking 스트림·실시간 경과 시간·자동 접기.
- 메시지 편집/재생성 실제 턴 되감기(대화만 기본+코드 체크박스), 오류/SSE 재연결 배너, 대화 내보내기(MD/JSON), 승인 패턴 관리 및 체크포인트 Diff 미리보기 UI.
- 확인: Rust 게이트 3종, `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test`.

### 3단계 (T3): 우측 패널 실사용성 완성 (`P-UI-08`~`P-UI-10`)
- 백엔드 `server/files/` + `routes/files_ops.rs` 파일 쓰기(`mtime` 충돌 검사)·CRUD·전역 grep API(`resolve_project_path` 가드), 변경 탭 Git `stage`/`unstage`/`revert-hunk`/`commit` API(결정 122) 추가.
- 프론트 CodeMirror 6 바닐라 직접 마운트 편집기(결정 123, 언어 동적 `import()`, `truncated` `readOnly`), 파일 CRUD·전역 grep UI, 선택 영역 `@file:L1-L20` 첨부.
- 변경 탭 스테이징·Hunk 되돌리기·커밋 UI, 터미널 출력 `@terminal` 첨부, 사이드 채팅 `MarkdownContent` 컴포넌트 재사용·스트리밍·메인 승격.
- 확인: Rust 게이트 3종, `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test`.

### 4단계 (T4): 세션 검색 · 설정 UI 완성 (`P-UI-11`~`P-UI-12`)
- 백엔드 `GET /settings/config`(키 마스킹·원문 비노출), 엔드포인트/모델 CRUD, `PUT/DELETE /settings/keys/{endpoint}`(결정 121), `GET/POST /settings/rules`(`resolve_project_path` 가드) 추가.
- 프론트 세션 목록 실시간 검색·상태 필터, 설정 모달(일반·모델/엔드포인트·API 키·규칙·승인 패턴·단축키) 완성.
- 확인: Rust 게이트 3종, `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test`.

### 마감 (T-FIN): 양쪽 OS 게이트 순차 실행 · 전수 구조 점검 · 독립 리뷰
- Windows Rust 게이트 4종 → WSL Rust 게이트 3종 순차 실행(동시 실행 금지) + `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test`.
- 전체 변경 파일 100줄 트리거·타입/로직 분리·주석 규칙·프론트 컨벤션 전수 구조 점검 표 작성.
- 독립 리뷰 PASS 및 `parity-checklist.md`·`06-ui.md`·`PLAN.md` 연쇄 갱신.
- 확인: Windows 4종·WSL 3종·UI 게이트 종료 코드 0, 독립 리뷰 PASS.

## 잔여

- (완료 시 인계 항목 기록; 현재 예정 잔여는 `09-integration`으로 이관된 멀티 워크스페이스·터미널 멀티탭·`webkit2gtk` 구버전 IME 실측)
