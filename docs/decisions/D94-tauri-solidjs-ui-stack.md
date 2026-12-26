# 결정 94: UI 스택을 Tauri 2 + SolidJS로 바꾼다

- 상태: 채택 (2026-12-23 사용자 결정)
- 다시 볼 점: 없음

## 결정

06 UI 클라이언트 스택을 **Tauri 2.13.1 + SolidJS 2.0.6**으로 정한다. Dioxus는 쓰지 않는다.

형상은 "데스크톱 앱 한 개"다:

- 코어 프로세스(Rust): `snap-core`를 그대로 링크하고, 이미 완성된 Axum 라우터(토큰 인증·TLS·SSE·큐·복구)를 같은 프로세스에서 띄운다. 사이드카는 쓰지 않는다(Tauri 코어 프로세스가 서비스·비즈니스 로직을 맡는 공식 방향).
- 프론트: SolidJS 2.0.6 + Vite. Tauri 정적 웹 호스트에 붙인다.
- 브라우저 개발 경로: 기존 Axum 서버를 띄우고 프론트 dev 서버가 붙는 방식.

## 근거

### 왜 Dioxus를 버리는가

- 결정 81의 근거는 "Dioxus가 Axum과 깊게 통합되고 SSE·Streaming을 내장"이었다. 06-2가 이미 Axum 서버를 완성한 뒤 이 통합 이점은 실질이 남지 않는다(서버 함수 경로를 안 쓰면 남는 건 "UI도 Rust"뿐).
- Dioxus fullstack을 안 쓰면 클라이언트는 wasm 단독 프로세스가 되어, 데스크톱 표면(임베디드 터미널·슬립 방지·트레이)에 별도 창구가 필요하다. Tauri는 코어 + 웹뷰가 한 앱이라 이면이 없다.
- T1 배선물(`src/client/`, dioxus 의존)은 프론트 화면을 아직 안 쓴 골격이었다(제목 하나). 그래서 "재작성 비용"을 근거로 세우지 않는다.

### 왜 SolidJS인가

- Tauri 공식 프론트 경로에 명시된 프레임워크다(`v2.tauri.app/start/frontend/`, `create-tauri-app` 공식 템플릿에 `solid`·`solid-ts`).
- 규모가 작고 시그널 기반이라 06-4 터미널·06-5 음성 워커 같은 저수준 연동 코드를 JS·WASM 쪽에 얹기 쉽다.

### 검증한 사실 (2026-12-23 공식 자료 직접 열람)

상세: `.local/research/2026-12-23-tauri-solidjs-stack.md`(열어 본 링크 34건, 미확인 9건 구분).

| 확인한 것 | 결과 |
|---|---|
| 코어 임베드 + Axum 동시 구동 | 공식 지원. `v2.tauri.app/concept/process-model/` |
| 사이드카 불필요 | 사이드카는 "임의 언어 실행 파일"용 공식 경로. Rust 라이브러리는 코어에 직접 링크 |
| 런타임 정합 | `tauri` 2.13.1이 `tokio`(rt-multi-thread·sync)를 기본 의존으로 켬. Axum 골격을 이미 제공 |
| 버전·라이선스 | tauri 2.13.1 `Apache-2.0 OR MIT`, solid-js 2.0.6 MIT, `@xterm/xterm` 6.0.0 MIT, portable-pty 0.9.0 MIT. 전부 `deny.toml` allow 목록 안 |
| SolidJS 성숙도 | 별 37,172, 주간 다운로드 1,402만, 2.0.0 정식 2026-11-17 |
| 터미널(06-4) | xterm.js 6.0.0. WebView2 안 동작은 실전 배포 프로젝트 4종으로 확인(공식 문서 명시 문장은 없음). portable-pty + 브리지 관행 유지 가능 |
| WebGPU(06-5) | WebView2 런타임이 WebGPU 기능을 Edge 릴리스 노트마다 기록, 미지원 목록에 없음. 단 "플래그 없이 기본 활성" 공식 문장은 미확인 → 06-5에서 `navigator.gpu` 실측 |
| 번들 | Tauri Windows hello world 2,875,392바이트(약 2.74MiB, 공식 벤치마크 2026-12-23). Windows는 WebView2가 OS 공유 런타임 |

## 감수하는 약점

- **의존 트리 증가**: Tauri hello world 기준 Windows 652크레이트. 결정 26("엔진 선택에서 의존성 크기를 앞세움")과 충돌하므로 **수용**으로 확정했다(사용자 2026-12-23). 완화 근거: 실행 파일은 2.74MiB, Windows는 WebView2 공유 런타임, 결정 26의 병목 논거("병목은 기동이 아니라 도구 I/O"). 실제 `cargo tree`·`cargo deny check`·컴파일 시간은 T1 구현에서 실측해 남긴다.
- **WebView2 Windows 종속**: Windows는 Chromium, Linux는 webkit2gtk. Linux 렌더 차이는 구현 중 확인한다.
- **WebGPU 미확정**: 06-5에서 실측한다(결정 85 Earshot 경로 영향).
- **Rust 한 언어 전제 이탈**: 프론트는 JS다. 코어·도구·서버는 Rust를 유지한다.

## 뒤집는 기존 결정

- 결정 81(Dioxus 0.7.10 채택): **대체됨**. Dioxus 미사용으로 바뀐다.
- 결정 90의 "Dioxus 컴포넌트 규칙": **원칙만 계승**한다(뷰/로직 분리, 레이아웃 상태 단일 객체, 가상화+꼬리 비가상화, 승인 카드 1개 kind 분기). 프레임워크 이름만 Tauri+SolidJS로 읽는다.
- 결정 92의 터미널 스택: **dxterm 기각, xterm.js 채택**으로 바뀐다. 결정 92가 이미 둔 "대체안 xterm.js" 경로가 본 경로가 된다. portable-pty + WebSocket 브리지 관행은 유지.
- 결정 92의 "Tauri 계열(스택 전제 충돌)" 기각 근거: **정정**한다. Tauri 코어는 Rust라 "스택 전제 충돌"은 정확하지 않고, 유효한 근거는 "Dioxus 공식 프론트 경로 부재"였다. 그건 Dioxus 쪽 문제이지 Tauri의 문제가 아니다.
- 결정 82(한 크레이트 fullstack)와 결정 93(세부 플랜 5개 분리): 유지. 크레이트는 여전히 `snap-core` 하나이고 세부 플랜도 그대로다.