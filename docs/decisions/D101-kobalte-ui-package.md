# 결정 101. UI 패키지는 `@kobalte/core` 2.1.2로 한다 (결정 100 2번 정정)

- 상태: 채택 (2026-12-24). 결정 100의 2번(UI 패키지)을 정정한다.
- 다시 볼 점: 없음

## 결정

UI 패키지는 **`@kobalte/core` 2.1.2**로 한다.

## 정정 배경

- 사용자 지시(2026-12-24): "solid-ui도 제대로 된 걸 찾은 게 아니다."
- 실측(`npm view solid-ui@5.1.0`, 2026-12-24): `solid-ui`는 SolidOS(SolidJS.org 사이트) 전용 키트다.
  의존성에 rdflib 2.4.1·solid-logic 6.2.0·pane-registry 5.1.1·lit·CodeMirror 13종이 들린 RDF·Matrix
  폼 도구로, snap이 필요한 대화 UI 프리미티브(dialog·menu·popover·resizable·toast)를 위해 만든
  패키지가 아니다. 저의존을 제품 트리에 들일 이유가 없다.
- `@kobalte/core`는 npm 공식 설명이 "Unstyled components and primitives for building accessible web
  apps and design systems with SolidJS"로, SolidJS용 헤드리스 프리미티브 60여 종
  (dialog·menu·popover·resizable·toast 포함)을 주고 의존은 floating-ui + solid-primitives뿐이다.

## 적용

- 스타일 시각 요소는 결정 100 1번대로 Tailwind CSS 4.3.5 + normalize.css 8.0.1로 입힌다.
- `package.json`은 `@kobalte/core`를 유지하고 버전만 2.1.2로 맞춘다. `solid-ui`는 추가하지 않는다.
- PROJECT_RULES의 "solid-ui.com 스타일 참고" 줄을 결정 101 기준으로 고쳤다.
