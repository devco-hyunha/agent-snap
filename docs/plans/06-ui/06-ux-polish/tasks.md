# 06-ux-polish: 작업 목록

- 상태: 완료 (2026-12-29, T1~T6·T-FIN 완료)
- 상위: [plan.md](plan.md)
- 명세: [spec.md](spec.md)

## T1: 세션 자동 제목 · 컨텍스트 메뉴 · 상태 배지 · 아카이브 복원 · 우측 5탭 유지

- 범위: 첫 턴 기반 세션 자동 제목(빈 세션 `"새 대화"`, 원시 ID 노출 제거), `@kobalte/core/context-menu` 세션 우클릭 메뉴(이름 변경·ID 복사·고정·복제·아카이브), 인라인 편집(`window.prompt`/`window.confirm` 전면 제거), 세션 상태 배지(`idle`·`running`·`waiting_approval`·`error`), 아카이브 조회·복원 API/UI 및 아카이브 직후 1클릭 되돌리기 토스트, 우측 5탭 260px 밀도 및 숨김 유지.
- 검증: Rust·프론트 게이트 + 단위/통합 시험 + 실브라우저 확인.

## T2: `/` 슬래시 실실행 · `+ 컨텍스트` · `@파일` 칩/본문 주입 · 이미지 표시 · 테마

- 범위: `/` 슬래시 자동완성 및 실실행(`/compact` `POST /sessions/{id}/compact`, `/plan`, `/build`, `/models`, `/clear`, `/help`), 툴바 `+ 컨텍스트` 피커(재귀 파일·이미지 선택), `@파일` 재귀 검색·컨텍스트 칩·서버 본문 안전 주입(`context_files`), 사용자 첨부 이미지 썸네일 대화 표시, 입력창 자동 확장·빈 Enter 큐 즉시 전달, `[data-theme="light"]` 토큰 세트 및 글꼴 크기 설정.
- 검증: Rust·프론트 게이트 + 단위 시험 + 실브라우저 확인.

## T3: 메시지 액션 · 메시지별 분기 · 큐 개별 카드 · 실제 토큰 게이지

- 범위: 답변 복사/재생성·사용자 메시지 편집 재전송·타임스탬프·각 턴 `여기서 분기`(`max_turns`), 큐 대기 개별 카드 목록(항목별 인라인 수정·취소·즉시 전달), 서버 실측 `prompt_tokens`/`context_window` 노출 및 80%/90% 경고 게이지·원클릭 압축 실동작.
- 검증: Rust·프론트 게이트 + 단위 시험 + 실브라우저 확인.

## T4: 도구 상세 스트림 · 승인 4지 영속 · 카드 4종 · 체크포인트 타임라인

- 범위: `LiveEvent::ToolCallDetailed`/`ToolResultDetailed`(`call_id`·`target`·`is_error`·`duration_ms`·`result`·`diff`) 실데이터 배선, `allow_session` 캐시·`allow_pattern` 안전 검증 및 `.snap/approval-patterns.json` 영속·`deny` `note` 모델 전달, `ApprovalCard` 4종 `kind`(도구·계획·질문·비밀) 분기, 체크포인트 목록 UI(`GET /sessions/{id}/checkpoints`) 및 3모드 복원.
- 검증: Rust·프론트 게이트 + 통합/단위 시험.

## T5: 우측 패널 실사용성 (`Ctrl+P` · 파일 본문 검색 · Diff 새로고침/코멘트 · PTY `cwd` · `Host` 검증)

- 범위: 파일 뷰어 문법 강조·줄 번호·본문 내 텍스트 검색·새로고침, `Ctrl+P` 빠른 열기 모달(`GET /files?recursive=true`), Diff 파일 되돌리기·인라인 코멘트 조회/채팅 전송·새로고침, 터미널 PTY 작업 폴더(`cwd`) 지정, HTTP 루프백 `Host` 헤더 검증(DNS 리바인딩 방어).
- 검증: Rust·프론트 게이트 + 단위 시험 + 실브라우저 확인.

## T6: 실브라우저 검증 · 저장소 전체 주석 하네스 교정 · 전체 게이트

- 범위: 신규 UX 전 항목 실브라우저 확인(콘솔·HTTP 오류 0건), 저장소 전체(`crates/`·`ui/src/`) 서술형 주석 명사형 일괄 교정 및 인라인 타입 분리, Windows·WSL 게이트 3종 + `cargo deny check` + 프론트 게이트.

## T-FIN: 구조 점검

- 범위: 커밋되지 않은 전체 작업 파일 전수 구조 점검 표 작성(`docs/tasks/06/06-ux-polish/T-FIN-structure-check.md`, 위반 0건) 및 독립 리뷰 PASS.

## 잔여

- 선행 보강 3건(CORS·포트 정합, Dev 토큰 처리, 타 코딩 에이전트 동등성 대조표 `docs/plans/06-ui/parity-checklist.md`·문서 충돌 5건 정합)은 [`07-core-runtime-wiring/plan.md`](../07-core-runtime-wiring/plan.md)의 `## 근거(선행 계획 잔여)`로 인계해 07 T-FIN 전수 검증에 함께 반영한다.
