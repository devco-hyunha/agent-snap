# 06-1 재현 대상 분석: 작업 목록

- 상태: done (2026-12-22, 리뷰 4라운드 PASS)
- 상위: [plan.md](plan.md) · [spec.md](spec.md)

## T1: 대상별 Study 분석

- 범위: Craft Anything Deep 모드로 확정 대상 전수 분석(설치 앱 5종, 오케스트레이션 13종, OpenCode). 착수 전 목록은 [plan.md](plan.md) 「확정 대상 목록」을 따른다.
- 금지: 복제 구현, Build 백엔드 감싸기.
- 테스트: 없음(분석 작업, 코드 변경 없음).
- 검증: Craft Anything CLI 실행, 분석 결과 파일 존재 확인(`.local/research/06-analysis/`).
- 확인: 각 대상의 분석 결과가 모였는지, 파일 크기가 0이 아닌지.

## T2: 비교·부족분 정리

- 범위: 분석 결과를 snap 설계와 대조해 장단점·부족분 정리. 결정 초안 작성.
- 금지: -
- 테스트: 없음(문서 작업).
- 검증: 비교 표 작성(`docs/RESEARCH.md`), 결정 초안 확인.
- 확인: 비교 표와 결정 초안이 작성되었는지, 행 개수가 대상 수와 맞는지.

## T3: 결과 문서화

- 범위: `docs/RESEARCH.md`에 분석 결과 행 추가, `docs/plans/06-ui.md`에 「재현 검토 결과」 절 채우기.
- 금지: -
- 테스트: 없음(문서 작업).
- 검증: 문서 갱신 확인(`git diff docs/RESEARCH.md docs/plans/06-ui.md`).
- 확인: `docs/RESEARCH.md`와 `docs/plans/06-ui.md`가 갱신되었는지, 행이 추가되었는지.

## T-FIN: 구조 점검

- 범위: 커밋되지 않은 모든 작업 파일을 개발 규칙에 견줘 표로.
- 금지: -
- 테스트: 없음.
- 검증: 파일·함수·폴더 단위로 책임·100줄 트리거·분리 판단 확인.
- 확인: 구조 점검 표 작성(`docs/tasks/06/01-study-inspect/T-FIN-structure-check.md`).

## DoD

- 확정 대상 전수 분석 완료.
- 비교 표와 결정 초안이 `docs/RESEARCH.md`에 기록됨.
- 리뷰 PASS.