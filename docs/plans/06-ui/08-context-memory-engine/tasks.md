# 유지보수: 컨텍스트 압축 엔진 및 메모리 계층 재구축 — 작업 목록

- 상태: 계획 (승인 대기)
- 상위: [plan.md](plan.md)

## T1: 결정론적 세션 저널 및 `<snap_state>` 상태 블록 렌더러
- 단조 `seq` 저널 기록, 5종 가중치·감쇠·반복 보너스 점수 모델, 6섹션 2048B 예산 렌더러, 640B 초과 포인터 치환(중간 절단 금지).

## T2: 원문 회수 도구 `ctx_search` / `ctx_resume` 등록
- BM25 + MMR(0.7/0.3, 최소 점수 5, 예산 2048B) 회수 및 `seq` 단건 복원 도구 구현·등록.

## T3: 실제 LLM 핸드오프 요약 · SJC · 제약/백오프 영속 · 압축 SSE 알림 (D71)
- `compact_session_turns` LLM 요약 호출 연결(실패 시 폴백), 경량 출처 검증(SJC), `AttemptState`/`ConstraintRegistry` 세션 영속, 서버·CLI 압축 알림 발행(`_` 폐기 제거).

## T4: 임시 상태 문서(D72) · 지시 파일 색인 2층 토글/감지/재주입(04-2)
- `.snap/` 단일 상태 문서 경계 시점 자동 갱신·로드, `instruction_index/{toggle,detect,reinject,preserve}` 서버 배선.

## T5: 메모리 계층 정합화(D73) · 사용자 지시 최상위 배치(D74) · 세션 지목 호출(D69)
- 설정 홈 프로젝트별 메모리 경로 통일·쓰기 도구 추가, `assemble_top_first` 배선, 같은/다른 프로젝트 세션 지목 호출 서버/UI 연결.

## T-FIN: 양쪽 OS 게이트 · 구조 점검 · 독립 리뷰 PASS
- Windows·WSL Rust 게이트 3종 + `cargo deny check` + 프론트 게이트 + 전수 구조 점검 표 + 독립 리뷰 PASS.
