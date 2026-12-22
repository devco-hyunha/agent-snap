# 06-1 재현 대상 분석: spec

- 상태: done (2026-12-22, 리뷰 4라운드 PASS)
- 상위 문서: [plan.md](plan.md)

## AC

1. Given 확정 대상 목록(실제 분석 범위: 설치 앱 5종 + 오케스트레이션 13종 + OpenCode. 착수 전 목록과의 차이는 [plan.md](plan.md) 「확정 대상 목록」과 [../../06-ui.md](../../06-ui.md) 「대상 목록 정정」이 받는다), When Craft Anything Deep 모드로 Study를 실행하면, 각 대상의 분석 결과가 남는다.
2. Given 분석 결과, When snap 설계와 대조하면, 장단점·부족분 비교 표가 작성된다.
3. Given 비교 표, When 부족분을 결정하면, 결정 80번대로 `docs/DECISIONS.md`에 기록된다.
4. Given 분석 완료, When 결과를 문서화하면, `docs/RESEARCH.md`와 06-ui.md 「재현 검토 결과」 절에 기록된다.
5. CLI 전용 대상(Codex CLI·Gemini CLI·Cursor CLI·Claude Code)은 분석 대상에 포함하지 않는다.
6. Craft Anything Deep 모드를 사용한다(Clean room 아님).

## 시험 계획

- 문서 리뷰(코드 변경 없음).
- Craft Anything CLI 출력 확인.