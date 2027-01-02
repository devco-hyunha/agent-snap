# 08-context-memory-engine: 컨텍스트 압축 엔진 · 다종 컨텍스트 주입 · 메모리 계층

- 상태: 계획 (2026-12-29 전수 감사 기반 작성, 2027-01-02 동등성 감사 보강, 착수 전 승인 대기)
- 상위 문서: [../../06-ui.md](../../06-ui.md) · 대조표: [../parity-checklist.md](../parity-checklist.md)
- 선행: `07-core-runtime-wiring` 완료 후 별도 브랜치(`feature/agent-context-memory-engine`)에서 착수
- 설계 정본: 결정 71·72·73·74·79·69 및 `.local/research/06-analysis/external/context-summary-design.md`

## 목적

기계적 문자열 절단 폴백(`template_summary_of`)을 제거하고, **결정론적 세션 저널 + `<snap_state>` 포인터 + 증거 회수(`ctx_search`/`ctx_resume`) + 실제 LLM 핸드오프 요약 + 메모리 계층 + 다종 `@` 컨텍스트 서버 주입 API**를 구축한다.

## 범위(In)

1. **결정론적 세션 저널 (`context-summary-design.md` 1단계)**: 이벤트 row(`prompt`/`decision`/`edit`/`toolerr`/`index`, 단조 `seq`) 세션별 기록.
2. **점수·감쇠 기반 `<snap_state>` 상태 블록 (`context-summary-design.md` 2단계)**: 점수 모델(`toolerr 900`, `decision 700`, `prompt 500`, `edit 400`, `index 200`, 반감기 4턴 감쇠, 반복 보너스), 6섹션·예산 2048B, **중간 절단 금지**(640B 초과는 `#<seq> (<bytes>B) ctx_resume(seq:<n>)` 포인터 치환).
3. **원문 회수 도구 `ctx_search` / `ctx_resume` (`context-summary-design.md` 3단계 + D71 코어 3)**: BM25 + MMR(0.7/0.3, 최소 점수 5, 예산 2048B) 회수 도구 및 `seq` 단건 복원 도구를 에이전트 도구로 등록.
4. **실제 LLM 핸드오프 요약 + SJC + 제약·백오프·알림 영속화 (D71)**: 2단 압축 실제 LLM 요약 호출(5절 `목표·결정·작업 상태·다음 행동·관련 파일` + 경로/명령/오류 원문 보존 + 경량 출처 검증 SJC, 실패 시 폴백), `AttemptState`·`ConstraintRegistry` 세션 영속, 압축 발생 SSE/UI 알림(`_` 폐기 제거).
5. **임시 상태 문서 자동 갱신·로드 (D72)**: `.snap/` 단일 상태 문서를 경계 시점(압축 직전·단계 완료·모델 교체)에 자동 갱신하고 재개 시 로드.
6. **지시 파일 색인 2층 토글·mtime/해시 감지·압축 후 재주입 배선 (04-2)**: `instruction_index/{toggle.rs, detect.rs, reinject.rs, preserve.rs}`를 서버 런타임 요청 경계에 연결.
7. **메모리 계층 정합화 & 세션 지목 호출 (D73·D74·D69)**: 설정 홈 아래 프로젝트별 메모리 경로 통일 + 메모리 쓰기/갱신 도구 추가 + 사용자 지시 최상위 배치(`assemble_top_first`) 연결 + 같은/다른 프로젝트 세션 지목 호출 서버/UI 경로 추가.
8. **다종 `@` 컨텍스트 서버 주입 API (P-CORE-11, 2027-01-02 감사 추가)**: `TurnRequestBody`를 파일·이미지 전용에서 확장해 `@folder`(디렉터리 트리/요약)·`@diff`(Git 변경사항)·`@symbol`(심볼 정의)·`@terminal`(터미널 출력 스냅샷)·`@url`(웹 본문)·`@rules`(규칙 파일)·`@session`(과거 세션 발췌) 안전 검증·예산 상한 적용 본문 주입 경로 구축.
9. **Prompt Caching & 비용·예산 추적 (P-CORE-12, 2027-01-02 감사 추가)**: LLM 요청에 프롬프트 캐싱 헤더/필드 지원 및 턴별 토큰·비용·예산 상한(`max_cost`) 추적 API 추가.

## 비범위(Out)

- `+ 컨텍스트` / `@` 멘션 7종 UI 및 일상 UX 마감(`maintenance/06/ux-parity/`).
- Hindsight observation 통합(cosine 0.97) 등 세션 간 장기 학습 고도화(`12-next-gen` 후보).
- `snap ui` 통합·음성·A2UI(`09-integration`~`11-a2ui`).
