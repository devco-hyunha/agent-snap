# 06-rich-ux (08): 디자인 토큰·대화 흐름 복구·리치 대화 UX·코어 제어 개방·작업 공간 완성

- 상태: 완료 (2026-12-29, 결정 111 반영, T1~T7·T-FIN·실브라우저 1·2차 검증 완료)
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 폴더 표기 참고: 결정 109의 단계 명칭은 `06-rich-ux`이며, `05-voice/`·`06-integration/`·예약 `07`(A2UI)과 순번 충돌을 피하려고 폴더명은 `08-rich-ux/`로 둔다.
- 선행: 06-1~06-4 완료, 유지보수 `stability-fix` 완료(`feature/agent-ui` 병합 완료 2026-12-28), `external-review-hardening` T1~T3 완료(결정 110).

## 목적

일반적인 코딩 에이전트와 최소한 동등한 대화 품질을 확보한다. **전송 즉시 사용자 메시지 표시·비블로킹 실시간 스트리밍·세션 이력 복원** 결함을 먼저 바로잡고, 디자인 토큰 체계·마크다운/코드블록·Thinking·도구 카드 병합/인라인 Diff·감시 배지·승인 4지를 붙이며, 코어에 구현된 모델 선택·Plan 모드·다국어(`ko`/`en`)·세션 이름·체크포인트 롤백을 UI로 개방한다.

## 근거(선행 계획 잔여 및 실코드 점검)

- **사용자 보고 결함(2026-12-28 실사용 확인)**:
  - "입력 후 전송하면 멈춰 있다가 AI 답변이 오면 내 내용은 출력되지 않고 AI 답변만 나열됨."
  - 실코드 원인 3건 확인:
    1. `crates/snap-core/src/server/stream/live_contract.rs`: `LiveEvent`에 사용자 메시지(`user_message`) 이벤트가 없고 `turn_run.rs`도 사용자 프롬프트를 라이브 보드에 발행하지 않음.
    2. `ui/src/state/prompt/prompt.ts`: `submit()`이 `await POST /sessions/{id}/turn`(턴 종료까지 서버 블로킹) 완료를 기다린 뒤에야 입력창을 비우고 `isRunning = true`와 `reconnectStream()`을 실행함. 낙관적 사용자 메시지 추가도 없음.
    3. `ui/src/app.tsx`: 세션 선택/새로고침 시 저장된 `turns`(`input`/`output`)를 불러와 채팅 창에 복원하는 경로가 없음.
- 결정 109(`docs/DECISIONS.md`): 07 실사용 데이터 수집 이전에 `06-rich-ux`를 수행한다.
- [stability-fix/tasks.md](../../maintenance/06/stability-fix/tasks.md) `## 잔여`: `browser-test.md` 실브라우저 LLM 대면 8건(`C3`·`C4`·`D3`·`D4`·`D5`·`E3`·`F1`·`F2`) 이관 검증.
- [2026-12-28-full-review-and-comparison.md](../../../reviews/2026-12-28-full-review-and-comparison.md) P1 항목 중 실제 미해소분(2026-12-28 `stability-fix` 병합 이후 코드 재대조 기준):
  - **이미 해소 확인(제외)**: `http.ts` `resolveRequestUrl()`, `prompt-input.tsx` `isImeKeyEvent`, `chat-view.tsx` `lastAfter` 자동 스크롤·`activeMatchIndex` 검색 스크롤/하이라이트·`padBottom` 위치·`ImageAttachment`, `approval-card.tsx` 포커스 트랩/`kind` 분기, `turn_run.rs` `watch_interrupt`·`prior_turns` 압축·`attach_server_monitor`·`plan_mode` 수신, `toolset.rs`/`toolset_mcp.rs` 확장 도구·MCP 등록, `session/routes.rs` JSONC 보존 저장 및 `body.project` 차단.
  - **실제 미해소(이번 계획 대상)**:
    1. 사용자 메시지 미출력 · 전송 시 블로킹/지연 스트림 · 세션 이력 미복원(신규 T2, 최우선).
    2. `ui/src/assets/styles/styles.css`: `@theme` 토큰 5개(`surface`·`ink`·`ink-muted`·`ink-soft`·`line`)뿐.
    3. `ui/src/components/chat/chat-view.tsx`: `RowText` 평문 렌더, `tool_call`/`tool_result` 행 분리, 역할(`user`/`assistant`/`system`) 시각 구분 부재.
    4. `crates/snap-core/src/server/stream/live_contract.rs`: `UserMessage`·`ReasoningText` 이벤트 부재, `tool_call`/`tool_result` 페이로드에 `target`·`status`·`diff` 정보 미연결.
    5. `crates/snap-core/src/locale/mod.rs`: `pub use ko::*` 고정(`config.language` 런타임 전환 미연결).
    6. `ui/src/components/session/session-list.tsx`·`GET /sessions`: 이름 대신 ID만 표시.
    7. `ui/src/components/settings/settings.tsx`: `queueDepth`와 메모리 전용 토글만 존재.
    8. 입력창 모델 전환·Build/Plan 모드 스위치·승인 4지·체크포인트 롤백 UI·멀티 프로젝트 전환 부재.
    9. `browser-test.md` 실브라우저 LLM 대면 8건 미실행.

## 리서치 및 설계 근거

- 본 초안은 기존 06-1 분석 산출물(`.local/research/06-analysis/`), Tauri 2 + SolidJS 2 스택 조사(`.local/research/2026-12-23-tauri-solidjs-stack.md`), 전체 비교 리뷰(`docs/reviews/2026-12-28-full-review-and-comparison.md`)와 실코드 점검(2026-12-28)을 1차 근거로 삼는다.
- **리서치 완료(결정 111, 2026-12-28)**: `.local/research/2026-12-28-06-rich-ux-decisions.md` 및 `docs/RESEARCH.md` 기록 완료. `turn_async` `202 Accepted` + `client_message_id`, `marked`(MIT) + `DOMPurify`(Apache-2.0) + `highlight.js/lib/core`(BSD-3-Clause), 승인 4지 + `Deny > Ask > Allow`, 체크포인트 2플래그 3모드 + 입력창 복원, 단일 서버 + 세션별 `workspace_root` 고정으로 확정.

## 범위(In)

1. **T1 디자인 토큰·공통 프리미티브·모달 접근성**:
   - `ui/src/assets/styles/styles.css` `@theme` 토큰 확장(배경 계층·테두리·상태색·간격·반경·글꼴 크기).
   - `@kobalte/core` 2.1.2 기반 공통 버튼·배지·다이얼로그 패턴 정돈.
   - 설정·커맨드 팔레트 모달 ARIA(`role="dialog"`, `aria-modal`, `aria-label`)·`Esc` 닫기·포커스 복귀.
2. **T2 대화 기본 흐름 복구 (최우선 사용자 보고 결함)**:
   - 서버 `LiveEvent::UserMessage { text, attachments }` 추가(`live_contract.rs`) 및 `turn_run.rs` 턴 시작 시 즉시 라이브 보드 발행.
   - **전송 즉시 반영(비블로킹)**: 프론트 `submit()`이 입력창을 즉시 비우고 낙관적 사용자 메시지 표시 + `isRunning = true`(응답 대기 인디케이터·중단 버튼 즉시 활성화) + 열린 SSE 스트림 유지 상태로 요청 전송(전송 완료 시 `reconnectStream()`으로 행을 날리는 구조 제거). 서버 턴 엔드포인트는 기존 동기 완료 호환 또는 즉시 수락(`202 Accepted` + 백그라운드 실행) 방식을 승인 시 확정.
   - 실패 시 낙관적 메시지 오류/재시도 상태 표시 및 원문 복원.
   - **역할 시각 구분**: `user`(별도 배경/정렬·첨부 썸네일·복사) / `assistant` / `system` 메시지 레이아웃 명확화.
   - **세션 이력 복원**: 기존 세션 선택·새로고침 시 저장된 `turns`(`input`/`output`)를 채팅 창에 복원하고 실시간 스트림과 중복 없이 이어 붙임.
3. **T3 리치 대화 렌더·Thinking·감시 배지**:
   - 마크다운 렌더 + 코드블록 문법 강조·복사·접기(XSS 안전 처리 필수).
   - 서버 `LiveEvent::ReasoningText` 추가(하위 호환) 및 프론트 Thinking 접이식 블록 렌더.
   - `monitor_detected` 이벤트를 일반 텍스트 대신 감시·교정 배지/카드로 표시.
4. **T4 도구 카드 실시간 병합·인라인 Diff·승인 4지**:
   - `tool_call`/`tool_result` 스트림 페이로드에 `call_id`·`target`·`status`·`result`(요약/diff) 필드 보강.
   - `ChatView`/`merge`에서 동일 도구 호출 카드를 `loading → completed/error`로 병합하고 수정 파일 인라인 Diff 미리보기 표시.
   - 승인 4지 UI(한 번 허용 · 세션 허용 · 패턴 저장 · 지시와 함께 거부) 및 서버 승인 회신 계약 하위 호환 확장.
5. **T5 코어 제어 개방 API·UI**:
   - 모델 목록 조회 API(`GET /models` 등) 및 입력창 모델 즉석 전환 선택기(기존 `TurnRequestBody.model` 연결).
   - Build / Plan 모드 스위치 UI(기존 `TurnRequestBody.plan_mode` 연결).
   - `config.language` 런타임 전환(`ko`/`en`) API·로케일 조회 경로 및 UI 언어 스위치.
6. **T6 작업 공간 완성**:
   - `GET /sessions` 메타데이터(이름·최종 갱신 시각) 반환(기존 `session_ids` 하위 호환 유지) 및 `SessionList` 이름 표시.
   - 멀티 프로젝트/워크스페이스 전환 진입점(보안 경계: 임의 경로 신뢰 금지, 허용 목록/폴더 선택 경유).
   - 체크포인트 목록·되돌리기 API 및 UI(1차 범위는 승인 시 확정).
7. **T7 이관 검증 및 전체 게이트**:
   - `docs/plans/06-ui/browser-test.md` 미실행 8건(`C3`·`C4`·`D3`·`D4`·`D5`·`E3`·`F1`·`F2`) 및 신규 대화 흐름/리치 UX 시나리오 실브라우저 검증.
   - Rust 게이트 3종(Windows·WSL 각 1회)·`cargo deny check`·프론트 게이트(`pnpm exec tsc --noEmit`, `pnpm lint`, 단위 테스트).
8. **T-FIN 구조 점검**:
   - 커밋되지 않은 전체 작업 파일 전수 구조 점검 표 작성.

## 비범위(Out)

- 음성 입력 구현(06-5 범위).
- `snap ui` CLI 통합·Tauri 종료 정리·슬립 방지 서버 영속화·번들 크기 실측(06-6 범위).
- A2UI 동적 응답 카드(06-7 범위, 결정 95).
- 서브에이전트·모델 라우팅·Git Worktree·스킬/MCP 관리 UI(4단계 범위).
- OS 레벨 실행 샌드박스(`bubblewrap`·AppContainer·Seatbelt) 및 M2 판정 모델(07~10).
- `snap chat` CLI 배선 잔여 개편(본 UI 중심 계획 범위 밖, 별도 유지보수로 분리).

## 설계 요약

- **서버 하위 호환**: 기존 06-2 엔드포인트와 `LiveEvent` 이벤트 이름·커서(`after`) 계약을 깨지 않고 필드·이벤트를 추가만 한다.
- **프론트 규칙 준수**: `@kobalte/core` 2.1.2 + Tailwind v4 `@theme` 토큰만 쓴다(`solid-ui` 미사용, 결정 101). 하드코딩 색상·표시 문구 금지(`ui/src/constants/locale/{ko,en}/`).
- **보안 경계**: 마크다운 HTML은 반드시 새니타이즈하거나 비HTML AST 렌더로 처리한다. 멀티 프로젝트 전환은 임의 경로 문자열을 그대로 신뢰하지 않는다.
- **금지**: 테스트 밖 `unwrap`/`expect`, 기존 `LiveEvent` 계약 파괴, 승인 없는 신규 의존성 대량 추가, `06-5`/`06-6`/`06-7`/4단계 선구현.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙(승인 전 코드 금지) | 기획·점검 표 확인 전 코드 미작성 | 확인 (2026-12-28) | 해당 없음 |
| `harness/PROJECT_RULES.md` | 개발 규칙(100줄 트리거·타입 분리·로케일·OS 양쪽 게이트·결정 4 라이선스) | `marked`(MIT)·`DOMPurify`(Apache-2.0)·`highlight.js/lib/core`(BSD-3-Clause) 전부 결정 4 허용 목록 확인 | 확인 (2026-12-28) | 결정 4·111 |
| `docs/DECISIONS.md` | 결정 94·95·101·105·107·108·109·110·111 | 폴더명 `08-rich-ux/`(순번 충돌 회피), `@kobalte/core`+Tailwind v4 유지 | 확인 (2026-12-28) | 결정 109·111 |
| 사용자 피드백(2026-12-28) | 전송 후 멈춤·내 메시지 미출력 결함 | T2(사용자 메시지 이벤트·즉시 반영 비블로킹 전송·역할 구분·세션 이력 복원) 최우선 편입 | 확인 (2026-12-28) | 결정 111 |
| `crates/snap-core/`·`ui/src/` 실코드 대조(2026-12-28) | `live_contract.rs`·`turn_run.rs`·`turn.rs`·`prompt.ts`·`app.tsx`·`chat-view.tsx`·`styles.css`·`locale/mod.rs` | `stability-fix` 반영분 제외, T2 원인 3건 및 미해소 UX 항목만 범위화 | 확인 (2026-12-28) | 결정 111 |
| 설계 결정 5건(타 에이전트 비교) | `turn_async` `202` / `marked`+`DOMPurify`+`highlight.js/lib/core` / 승인 4지 / 체크포인트 2플래그 3모드 / 단일 서버 `workspace_root` | 사용자 승인 및 결정 111 기록 완료 | 확인 (2026-12-28) | 결정 111 |

## 리스크

- `submit()` 낙관적 사용자 메시지와 서버 `LiveEvent::UserMessage`가 중복 표시될 위험 → 클라이언트 임시 식별자(`client_id`) 또는 직전 미확정 사용자 행 치환 규칙으로 중복 0건 보장.
- `POST /sessions/{id}/turn`을 `202 Accepted` 백그라운드 실행으로 바꿀 경우 기존 동기 턴 응답을 기대하는 통합 테스트·클라이언트 영향 → 하위 호환(옵션 쿼리/별도 계약 또는 프론트 비블로킹 호출 유지) 선택 후 진행.
- 외부 마크다운·하이라이트 의존 추가 시 XSS 및 번들 증가 위험 → AST 기반 렌더 또는 검증된 새니타이저, 결정 4 라이선스 대조로 통제.
- `LiveEvent` 및 `GET /sessions`·`POST /sessions/{id}/approval` 확장 시 기존 파서 불일치 → 선택 필드·하위 호환 기본값 유지.
- `locale/mod.rs` 런타임 전환은 기존 `&'static str` 상수 시그니처와 넓게 결합될 수 있음 → T5 착수 전 영향 범위를 점검하고 단계 전환.
- 멀티 프로젝트 전환 시 동시 턴 실행 경합 위험 → 활성 턴 없을 때만 전환 또는 프로젝트 ID 기반 레지스트리 적용.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | 디자인 토큰 확장·공통 프리미티브·모달 ARIA/Esc/포커스 트랩 | 기능 로직 변경 | `styles.css`·공통 UI·모달 보강 | `pnpm exec tsc --noEmit`, `pnpm lint`, UI 단위 테스트 |
| T2 | 사용자 메시지(`UserMessage`)·즉시 비블로킹 전송·실시간 스트림 유지·역할 구분·세션 이력 복원 | 낙관/서버 메시지 중복 표시, 기존 `LiveEvent` 파괴 | `live_contract.rs`·`turn_run.rs`·`prompt.ts`·`app.tsx`·`chat-view.tsx` 개선 | Rust/프론트 게이트 + 단위/통합 시험 |
| T3 | 마크다운·코드블록 강조/복사·접기 + `ReasoningText` + 감시 배지 | Raw HTML 무검증 삽입 | `live_contract.rs` 확장 + 마크다운/Thinking/감시 컴포넌트 | Rust/프론트 게이트 + 단위 시험 |
| T4 | 도구 카드 단일 병합·인라인 Diff 미리보기 + 승인 4지 UI/API | 기존 `tool_call`/승인 계약 파괴 | 스트림 페이로드·`ToolCard`·`ApprovalCard` 확장 | Rust/프론트 게이트 + 단위 시험 |
| T5 | 모델 목록 API·모델 전환 UI + Build/Plan 스위치 + 언어 전환 | 설정 주석 파손 | `/models`·모드 UI·언어 전환 | Rust/프론트 게이트 + 단위 시험 |
| T6 | 세션 이름 표시 + 멀티 프로젝트 전환 + 체크포인트 롤백 UI/API | 임의 경로 신뢰 | 세션 메타·프로젝트 스위처·체크포인트 UI | Rust/프론트 게이트 + 단위 시험 |
| T7 | `browser-test.md` 이관 8건 + 신규 대화 흐름/리치 UX 실브라우저 검증 + OS 양쪽/프론트 게이트 | 실패 항목 생략 | 갱신된 `browser-test.md` + 게이트 로그 | Windows/WSL 게이트 3종 + `cargo deny check` + 프론트 게이트 |
| T-FIN | 구조 점검 | 대상 축소 | `T-FIN-structure-check.md` | 전수 표(위반 0건) |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/06/08-rich-ux/T1-tokens-primitives.md` | 디자인 토큰·공통 프리미티브·모달 접근성 | 완료 |
| `docs/tasks/06/08-rich-ux/T2-chat-flow-fix.md` | 사용자 메시지·즉시 비블로킹 전송·역할 구분·세션 이력 복원 | 완료 |
| `docs/tasks/06/08-rich-ux/T3-rich-chat-render.md` | 마크다운·Thinking·감시 배지 | 완료 |
| `docs/tasks/06/08-rich-ux/T4-tool-diff-approval.md` | 도구 카드 병합·인라인 Diff·승인 4지 | 완료 |
| `docs/tasks/06/08-rich-ux/T5-controls-and-locale.md` | 모델 전환·Build/Plan 스위치·언어 전환 | 완료 |
| `docs/tasks/06/08-rich-ux/T6-workspace-features.md` | 세션 이름·멀티 프로젝트·체크포인트 롤백 | 완료 |
| `docs/tasks/06/08-rich-ux/T7-verify-e2e.md` | 이관 8건 및 신규 시나리오 검증·게이트 | 완료(자동 게이트 전수 통과·실LLM 대면 이관) |
| `docs/tasks/06/08-rich-ux/T-FIN-structure-check.md` | 구조 점검 | 완료 |

## AC

1. **디자인 토큰·접근성**: `styles.css` `@theme` 토큰이 배경 계층·상태색·간격·반경·타이포를 정의하고, 설정·커맨드 팔레트 모달이 ARIA·`Esc` 닫기·포커스 복귀를 지원한다.
2. **대화 기본 흐름**: 입력 전송 즉시 입력창이 비워지고 **사용자 메시지가 중복 없이 채팅 창에 표시**되며, 실행 대기/스트리밍 중 멈춤 없이 실시간 델타가 흐르고(중단 버튼 즉시 활성), 기존 세션 전환·새로고침 시 저장된 `turns`(`input`/`output`)가 복원된다.
3. **리치 대화 렌더**: 어시스턴트 응답의 마크다운과 코드블록이 강조·복사·접기 되며(XSS 안전), Thinking 블록이 접이식으로 표시되고, `monitor_detected`가 배지/카드로 구분된다.
4. **도구·Diff·승인 4지**: 동일 도구 호출이 단일 카드로 `loading → completed/error` 전이하고 수정 diff를 미리 보여 주며, 승인 카드가 4지 선택을 하위 호환 계약으로 회신한다.
5. **코어 제어 개방**: 입력창에서 모델 전환과 Build/Plan 모드 전환이 동작하며, 언어 설정(`ko`/`en`) 변경이 UI·응답 안내에 반영된다.
6. **작업 공간 완성**: 세션 목록에 세션 이름이 표시되고, 승인된 보안 방식의 멀티 프로젝트 전환과 체크포인트 롤백 UI가 동작한다.
7. **전체 검증**: `browser-test.md` 이관 8건과 신규 시나리오가 검증 기록으로 남고, Windows·WSL 게이트 3종·`cargo deny check`·프론트 게이트·T-FIN 구조 점검이 모두 PASS한다.

## 문서 영향 (연쇄 반영 목록)

- `docs/PLAN.md`
- `docs/plans/06-ui.md`
- `docs/plans/06-ui/browser-test.md`
- `docs/DECISIONS.md` (설계 결정 확정 시 신규 번호 추가)
- `docs/RESEARCH.md` (마크다운·하이라이트 후보 열람 근거 추가 시)

## DoD

- AC 1~7 모두 충족.
- Windows·WSL 게이트 3종, `cargo deny check`, 프론트 게이트 통과.
- T-FIN 구조 점검 표 작성 및 위반 0건.
- 독립 리뷰 PASS.
