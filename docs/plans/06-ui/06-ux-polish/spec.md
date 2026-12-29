# 06-ux-polish: 상세 명세

- 상태: 완료 (2026-12-29)
- 상위: [plan.md](plan.md)

## 1. 세션 컨텍스트 메뉴 · 자동 제목 · 상태 배지 · 아카이브 · 5탭 유지 (T1)

- **자동 제목 (ID 노출 제거)**: 빈 세션은 `"새 대화"`로 표시하고, 첫 사용자 메시지 저장 시 첫 질문 앞부분을 `.meta.json` 자동 제목으로 기록한다(수동 변경 이름은 덮어쓰지 않음).
- **컨텍스트 메뉴**: `@kobalte/core/context-menu`로 세션 행 우클릭 메뉴 제공(이름 변경 · ID 복사 · 상단 고정/해제 · 세션 복제 · 아카이브).
- **인라인 이름 편집**: 메뉴에서 이름 변경 선택 시 해당 행에서 바로 `<input>` 편집(Enter 저장, Esc 취소). `window.prompt`/`window.confirm` 호출은 모달 또는 인라인 UI로 전면 교체.
- **세션 메타데이터**: `GET /sessions` 각 항목에 `updated_at`, `status`(`idle`·`running`·`waiting_approval`·`error`) 선택 필드 추가(하위 호환 유지) 및 행 상태 배지 표시.
- **아카이브 복원**: `GET /sessions/archived` 및 `POST /sessions/{id}/restore` 추가. 아카이브 직후 토스트에 1클릭 되돌리기 버튼 제공.
- **우측 5탭 유지**: `<Show>` 언마운트 대신 `hidden` 클래스 토글로 마운트 유지(최초 진입 시 지연 마운트 가능). 260px 폭에서 5탭이 한 줄에 들어가도록 짧은 라벨 적용.

## 2. `/` 슬래시 · `@파일` · `+ 컨텍스트` · 이미지 표시 · 입력창 · 테마 (T2)

- **슬래시 팝업·실실행**: 입력창 맨 앞 `/` 입력 시 키보드(↑/↓/Enter/Esc)로 선택·실행 가능한 커맨드(`/compact`·`/plan`·`/build`·`/models`·`/clear`·`/help`). `/compact`는 `POST /sessions/{id}/compact` 정본 경로를 호출해 LLM 일반 메시지로 새지 않게 처리.
- **`+ 컨텍스트` 피커 & `@파일` 멘션**: `GET /files?recursive=true`로 프로젝트 하위 파일까지 검색, 툴바 `+ 컨텍스트` 버튼(파일·이미지 선택) 또는 `@파일` 선택 시 입력창 상단에 컨텍스트 칩 표시, 턴 전송 시 `context_files`를 서버가 안전 검증·상한 적용 후 프롬프트에 본문 주입.
- **첨부 이미지 표시**: 사용자 메시지에 첨부한 이미지 썸네일을 대화 말풍선 안에 실제 렌더링.
- **입력창·큐 Enter 보정**: 내용 줄 수에 따라 `textarea` 높이 자동 확장(최대 높이 상한 후 내부 스크롤). 바쁜 세션에서 Enter 큐 전송 시 `e.preventDefault()` 보장해 `"\n"` 잔존 방지. 큐가 있을 때 빈 입력에서 Enter 시 `POST /sessions/{id}/queue/flush`로 즉시 전달.
- **테마·글꼴 크기**: `styles.css`에 `[data-theme="light"]` 토큰 오버라이드 세트 추가, 설정 모달에서 다크/라이트·글꼴 크기(`sm`/`md`/`lg`) 전환 및 `localStorage` 저장.

## 3. 메시지 액션 · 메시지별 분기 · 큐 개별 카드 · 실제 토큰 게이지 (T3)

- **메시지 액션 & 분기**: 어시스턴트 행에 시각·복사·재생성·`여기서 분기` 버튼, 사용자 행에 시각·복사·편집 후 재전송·`여기서 분기` 버튼 표시(`POST /sessions/{id}/fork` + `max_turns`).
- **큐 대기 개별 카드**: `queueCount > 0`일 때 입력창 위에 대기 항목별 내용 카드 목록 표시(각 항목별 인라인 수정·취소·즉시 전달 버튼, `PUT/DELETE /sessions/{id}/queue/{index}` 연결).
- **컨텍스트 게이지**: 세션 이어가기 응답(`POST /session/{id}/continue`)에 실제 누적 `prompt_tokens`와 `context_window` 노출. UI에 사용률(%) 바·임계(80%+ 경고, 90%+ 위험)·원클릭 `POST /sessions/{id}/compact` 버튼 표시.

## 4. 도구 상세 스트림 · 승인 4지 영속 · 카드 4종 · 체크포인트 타임라인 (T4)

- **도구 상세 스트림**: `LiveEvent::ToolCallDetailed` / `LiveEvent::ToolResultDetailed`에 `call_id`, `target`, `is_error`, `duration_ms`, `result`, `diff` 실데이터 배선.
- **승인 4지 서버 완성 & 카드 4종**:
  - `allow_session`: 세션 ID별 인메모리 허용 집합 기록.
  - `allow_pattern`: 서버 측 안전 검증(`is_safe_approval_pattern`) 통과 시 `.snap/approval-patterns.json` 영속 저장(`Deny > Ask > Allow` 우선순위 유지).
  - `deny` + `note`: 거부 시 사용자 `note`를 도구 거부 오류 메시지에 포함해 모델에 전달.
  - `ApprovalCard` `kind` 4계열(도구·`plan`·`question`·`secret`) 분기 지원(결정 90).
- **체크포인트 타임라인·복원**: `GET /sessions/{id}/checkpoints`를 입력창 툴바 타임라인 셀렉터에 연결해 시점 목록 조회 및 3모드 복원.

## 5. 우측 패널 실사용성 · 서버 보안 (T5)

- **파일 뷰어**: `highlight.js/lib/core`로 확장자별 문법 강조, 줄 번호, 파일 본문 내 텍스트 검색(매치 수·하이라이트), 새로고침 버튼.
- **빠른 파일 열기 (`Ctrl+P`)**: `ModalShell` 기반 재귀 파일 경로 퍼지 필터 모달 → 선택 시 우측 파일 탭 열고 해당 파일 표시.
- **변경사항(Diff) 액션**: 파일 단위 `git checkout -- <path>` 되돌리기 API(`POST /diff/revert`), 인라인 코멘트 조회(`GET /diff/comments`)·채팅 전송, 새로고침 버튼.
- **터미널 PTY `cwd` & HTTP `Host` 검증**: PTY 스폰 시 작업 폴더(`state.project`)를 `cwd`로 지정하고, 모든 HTTP 요청에 루프백 `Host` 헤더 검증 미들웨어(DNS 리바인딩 방어, 결정 75) 적용.
