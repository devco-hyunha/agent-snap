# 결정 96: 3분할 레이아웃의 접기·리사이즈 동작 (2026-12-24 사용자 결정)

## 결정

- 좌측 세션 목록과 우측 패널은 **접기(토글)와 경계 드래그 리사이즈**를 모두 지원한다.
- 접힌 레일 너비는 **52px 고정**이고, 접힌 채로 드래그하면 레일이 열리며 커진다.
- 열 너비는 **레이아웃 상태 단일 객체**에만 두고, 화면·창 크기에 따라 최대값을 다시 계산한다(창 폭 15%·최소 240px·최대 600px). 하드코딩 분할 비율을 두지 않는다.

## 이유

사용자가 2026-12-24 레이아웃 화면 검토에서 접기·리사이즈를 원한다고 결정했다. 결정 94(스택)와 결정 97(06-3 기능 대조)의 레이아웃 요구를 구현 가능한 단위로 줄인다.

## 적용 대상

- `docs/plans/06-ui/03-dioxus-client/plan.md`·`spec.md` 2절, `tasks.md` T2·T4
- `docs/tasks/06/03-dioxus-client/T2-layout.md`·`T4-collapse-resize.md`
- `ui/src/features/layout/state/layout.ts`와 그 하위 계산 파일(`layout-fit.ts`·`layout-resize-rail.ts`·`layout-resize-clamp.ts`)

## 관련

결정 94(스택), 결정 97(06-3 기능 대조)