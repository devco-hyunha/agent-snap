# 결정 99. 단축키 엔진을 caption-studio에서 계승한다

- 상태: 채택 (2026-12-24 사용자 지시)
- 다시 볼 점: 없음

## 결정

T10 단축키의 실행 엔진은 새로 만들지 않고 같은 사용자의 **caption-studio** 정적/React 단축키 엔진을 계승한다.

- **엔진**: 정적판은 `public/js/modules/shortkey/`(바닐라 포팅), React 시트는 `src/shared/lib/shortcuts/`(engine/input/label 3계열 분리)다. 두 구현이 같은 API(`code`·`callback`·`start`·`stop`·`add`·`remove`·`removeAll`·`search`)를 공유한다.
- **계승 단위**: engine 계열(코드맵·mask 빌드·모디파이어·입력 판정·이벤트 변환)과 키 등록 정본 패턴. custom 키의 사용자 재설정·저장(설정 UI·`storage`)은 T13(설정) 단계에서 함께 계승 여부를 정한다.
- **포팅 방식**: React 시트 버전(TS)을 그대로 가져와 파일별로 나눈다. 정적판은 바닐라 JS라 SolidJS 쪽에서 재사용하기엔 React 시트 구조가 더 맞다.

## 근거

- 사용자가 지시(2026-12-24): "단축키 기능은 C:\Workspace\caption-studio를 참고 하면 좋을것 같은데?"
- 엔진은 도메인 무관(단축키 매칭만 맡음)이라 그대로 계승 가능. 정적판은 2017년 jQuery 시절 것이라 React 시트 버전이 정본.
- 결정 97(7) "키보드 단축키 표"의 실행 정본만 정하는 결정이다. 범위(전송·interrupt·전환·토글)는 결정 97 그대로다.
- 결정 94(스택)와 충돌 없음. SolidJS 2.0.6에서 engine의 DOM 이벤트 API(`keydown`·`keyup`·`code` 매칭)는 프레임워크 무관하게 동작한다.

## 감수하는 약점

- 정적판 engine은 2017년 jQuery 포팅이라 코드가 낡았다. React 시트 버전을 정본으로 삼아 이 약점을 피한다.
- custom 키 재설정(사용자가 키를 바꿔 저장하는 기능)은 T13에서 계승 여부를 정한다. 06-3 범위(전송·interrupt·전환·토글)는 고정 키만 쓰므로 지금 당장은 필요 없다.