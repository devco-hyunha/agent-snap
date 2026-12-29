# 06-rich-ux (08): 작업 목록

- 상태: 완료 (2026-12-29, T1~T7·T-FIN 완료)
- 상위: [plan.md](plan.md)
- 명세: [spec.md](spec.md)
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절.

## T1: 디자인 토큰 확장 · 공통 프리미티브 · 모달 접근성

- 근거: `plan.md` 범위 1번, `spec.md` 1절·7절.
- 범위: `ui/src/assets/styles/styles.css` `@theme` 확장(`--color-surface-user` 포함), 원시 색상 클래스 토큰화, `Settings`·`CommandPalette` 모달 ARIA·`Esc` 닫기·포커스 복귀, `Settings`의 06-5/06-6 미영속 안내 문구 보강.
- 금지: 기능 동작 변경, `solid-ui` 도입(결정 101).
- 확인: 원시 색상 하드코딩 제거, 모달 ARIA·`Esc`·포커스 복귀 동작, `ko`/`en` 로케일 동시 반영.
- 검증: `pnpm exec tsc --noEmit`, `pnpm lint`, UI 단위 테스트 통과 및 리뷰 PASS.

## T2: 대화 기본 흐름 복구 (사용자 메시지 · 즉시 전송 · 스트림 유지 · 이력 복원)

- 근거: `plan.md` 범위 2번, `spec.md` 2절, 사용자 보고 결함(2026-12-28).
- 범위: 서버 `LiveEvent::UserMessage` 추가 및 `turn_run.rs` 턴 시작 시 발행, 프론트 `submit()` 즉시 입력 비우기·낙관적 사용자 메시지·`isRunning=true` 전환·실시간 SSE 유지(`reconnectStream` 초기화 제거), `client_id` 중복 방지, 실패 표시·원문 복구, `user`/`assistant`/`system` 역할 시각 구분, 세션 선택·새로고침 시 저장된 `turns`(`input`/`output`) 복원.
- 금지: 낙관/서버 메시지 중복 표시, 기존 `LiveEvent` 이름·커서 계약 파괴.
- 확인: 입력 전송 즉시 내 메시지가 채팅 창에 표시되고 중단 버튼·대기 표시가 켜지며, 델타가 실시간으로 이어지고, 세션 전환·새로고침 시 과거 대화가 복원된다.
- 검증: Windows·WSL 게이트 3종, 프론트 게이트 통과 및 리뷰 PASS.

## T3: 리치 대화 렌더 · Thinking 블록 · 감시 배지

- 근거: `plan.md` 범위 3번, `spec.md` 3절.
- 범위: 마크다운·코드블록 강조/복사/접기(승인된 방식, XSS 안전), `LiveEvent::ReasoningText` 서버 추가·수신 배선, Thinking 접이식 블록, `monitor_detected` 배지/카드.
- 금지: 새니타이즈 없는 HTML 삽입, 기존 `LiveEvent` 이름·커서 계약 파괴.
- 확인: 마크다운·코드블록 정상 표시 및 `javascript:`/`<script>` 무력화, Thinking 스트리밍 접기/펼치기, 감시 이벤트 배지 표시.
- 검증: Windows·WSL 게이트 3종, 프론트 게이트 통과 및 리뷰 PASS.

## T4: 도구 카드 단일 병합 · 인라인 Diff · 승인 4지

- 근거: `plan.md` 범위 4번, `spec.md` 4절.
- 범위: `tool_call`/`tool_result` 선택 필드(`call_id`·`target`·`status`·`summary`·`diff`) 보강, 단일 카드 상태 병합·인라인 Diff 미리보기, 승인 4지 UI·서버 회신 하위 호환 확장.
- 금지: 기존 `allow`/`deny` 계약 파괴, 승인 카드 포커스 트랩/`Esc` 회귀.
- 확인: 동일 도구 호출이 1개 카드에서 전이하고 diff가 보이며, 4지 회신이 서버 규칙에 반영되고 기존 2지 요청도 통과한다.
- 검증: Windows·WSL 게이트 3종, 프론트 게이트 통과 및 리뷰 PASS.

## T5: 코어 제어 개방 (모델 전환 · Build/Plan · 언어 전환)

- 근거: `plan.md` 범위 5번, `spec.md` 5절.
- 범위: 모델 목록 조회 API(비밀·주소 비노출) 및 입력창 모델 전환 UI, Build/Plan 모드 스위치(`TurnRequestBody.plan_mode` 연결), `ko`/`en` 언어 전환 API·UI.
- 금지: API 키·엔드포인트 주소 원문 노출, `snap.jsonc` 주석 파손.
- 확인: 모델 목록에 비밀 정보 0건, 선택 모델·Plan 모드가 턴 요청에 반영, 언어 전환 시 UI·지원 범위 문구 반영.
- 검증: Windows·WSL 게이트 3종, 프론트 게이트 통과 및 리뷰 PASS.

## T6: 작업 공간 완성 (세션 이름 · 멀티 프로젝트 · 체크포인트 롤백)

- 근거: `plan.md` 범위 6번, `spec.md` 6절.
- 범위: `GET /sessions` 메타데이터 병기(`session_ids` 유지) 및 `SessionList` 이름 표시, 보안 경계가 잡힌 멀티 프로젝트 전환, 승인 범위 내 체크포인트 목록·되돌리기 API/UI.
- 금지: 임의 프로젝트 경로 신뢰, 활성 턴 중 비보호 상태 전환.
- 확인: 세션 목록에 이름이 표시되고, 허용된 프로젝트 전환과 체크포인트 목록/되돌리기 확인 다이얼로그가 동작한다.
- 검증: Windows·WSL 게이트 3종, 프론트 게이트 통과 및 리뷰 PASS.

## T7: 이관 시나리오 · 신규 UX 실브라우저 검증 및 전체 게이트

- 근거: `plan.md` 범위 7번, `stability-fix/tasks.md` `## 잔여`.
- 범위: `docs/plans/06-ui/browser-test.md` 미실행 8건(`C3`·`C4`·`D3`·`D4`·`D5`·`E3`·`F1`·`F2`) 및 신규 대화 흐름(내 메시지 즉시 표시·실시간 스트림·이력 복원)·리치 UX 시나리오 실브라우저 검증 기록, Windows·WSL 게이트 3종 + `cargo deny check` + 프론트 게이트.
- 금지: 실패 항목 생략·거짓 통과 기록.
- 확인: 8건 + 신규 시나리오 실행 결과 문서화, 양쪽 OS 게이트·`cargo deny check`·프론트 게이트 종료 코드 0.
- 검증: 게이트 로그 및 브라우저 테스트 결과 기록, 리뷰 PASS.

## T-FIN: 구조 점검

- 범위: `git status`와 미추적 파일 기준 커밋되지 않은 전체 작업 파일을 `harness/PROJECT_RULES.md` 개발 규칙으로 전수 점검해 표로 남긴다.
- 금지: 대상 파일 축소, 표 미작성 판정.
- 확인: `docs/tasks/06/08-rich-ux/T-FIN-structure-check.md` 전수 표 작성 및 위반 0건.

## 테스트 계획

- Rust 단위/통합: `UserMessage`·`ReasoningText` SSE, `tool_call`/`tool_result` 메타, 승인 4지 하위 호환, `GET /models`(비밀 비노출), `GET /sessions` 메타데이터, 언어 전환, 체크포인트 API, 멀티 프로젝트 경계 차단.
- 프론트 단위: 낙관적 사용자 메시지·`client_id` 중복 방지·실패 복구·세션 `turns` 복원, 토큰/모달 ARIA·Esc, 마크다운 XSS·코드블록 복사/접기, Thinking 접기/펼치기, 감시 배지, 도구 카드 병합·인라인 Diff, 승인 4지, 모델·Plan 모드 요청, 세션 이름.
- 실브라우저: 내 메시지 즉시 표시·실시간 스트리밍·`browser-test.md` 이관 8건 + 신규 UX 핵심 흐름.

## DoD

- T1~T7·T-FIN 전체 완료 및 리뷰 PASS.
- Windows·WSL 게이트 3종, `cargo deny check`, 프론트 게이트 통과.
- `plan.md` AC 1~7 전부 충족.
