# 결정 100. 프론트 구조·스타일 기반·UI 패키지

- 상태: 채택 (2026-12-24). UI 패키지 항목은 정정으로 **결정 101**(@kobalte/core)으로 대체됨.
- 다시 볼 점: 폴더 구조, 선언 규칙 (UI 패키지는 결정 101로 해소)

## 배경

2026-12-24 사용자 지시로 Tailwind CSS와 normalize.css 추가, SolidJS UI 패키지 선택, 폴더 구조 정립이
요청됐다. 에이스가 조사한 결과를 요약해 두었으니 사용자가 결정을 내린다.

### 조사 결과 (에이스 요약)

**스타일**:
- Tailwind CSS 4.3.5 (Vite 플러그인 방식, PostCSS 설정 불필요)
- normalize.css 8.0.1 (브라우저 기본 스타일 초기화)

**UI 패키지 후보 5종**:
| 패키지 | 버전 | 정체 | 특징 |
|---|---|---|---|
| `solid-ui` | 5.1.0 | SolidOS 전용 키트 | RDF 폼·Matrix·로그인 모달 등 SolidJS.org 사이트용. 의존성에 rdflib·lit·codemirror 13개 |
| `@kobalte/core` | 2.1.2 | Solid 공식 헤드리스 계층 | 60여 개 프리미티브(dialog, menu, popover, **resizable** 포함). 의존성은 floating-ui + solid-primitives뿐 |
| `corvu` | 0.7.2 | Solid 전용 헤드리스 | 드로어, 팝오버, 리사이즈 등 경계 동작 보충 |
| `@ark-ui/solid` | 5.40.3 | 크로스프레임워크 헤드리스 | React·Vue·Svelte와 같은 API. React 중심 생태계 |
| `daisyUI` | 5.5.15 | Tailwind 플러그인 | 별도 Solid 컴포넌트 동작 없음 |

**폴더 구조 초안**:
```text
ui/src/
  main.tsx
  constants/     # 프론트 전역 상수
  types/         # 프론트 전역 타입
  components/    # 재사용 공통 컴포넌트
  view/          # 화면 단위 조립 뷰
  state/         # store, 파서, 변환, 순수 계산
  services/      # Tauri·HTTP·파일·클립보드 같은 외부 경계
  tests/         # 단위 시험
```

**선언 규칙 초안**:
- 함수는 화살표 함수 상수(`const fn = () => ...`)
- 타입은 파일 단위 `*.types.ts`
- 상수는 파일 단위 `*.constants.ts`

## 결정 항목

1. **스타일**: Tailwind CSS 4.3.5 + normalize.css 8.0.1 채택 여부
2. **UI 패키지**: 어떤 패키지(들)를 쓸지
3. **폴더 구조**: 위 초안을 쓸지, 수정할지
4. **선언 규칙**: 화살표 함수 상수·별도 타입/상수 파일 규칙 적용 여부

## 사용자 결정 (2026-12-24)

1. **스타일**: 채택 (Tailwind CSS + normalize.css)
2. **UI 패키지**: ~~**`solid-ui` 5.1.0** 채택~~ → **정정(2026-12-24, 결정 101): 기각. `@kobalte/core`로 교체.**
   `solid-ui`는 SolidOS(SolidJS.org 사이트) 전용 키트로, 의존에 rdflib·solid-logic·pane-registry·
   CodeMirror 13종이 들린 RDF·Matrix 폼 도구다. snap 대화 UI에 쓸 패키지가 아니다(정본:
   [decisions/D101-kobalte-ui-package.md](D101-kobalte-ui-package.md)).
3. **폴더 구조**: 초안대로 채택 (2026-12-24 보강: 빈 5개 칸은 파일이 들어오는 시점에 채운다. 타입 정본은
   사용자 초안대로 전역 `types/` 한 곳이고, 재사용 컴포넌트는 정본이 정한 위치인 `components/`에 둔다.
   이전 구현이 "슬라이스 전용 로컬 타입"으로 임의 해석한 것을 정정했다)
4. **선언 규칙**: 초안대로 채택 (화살표 함수 상수, 별도 타입/상수 파일)