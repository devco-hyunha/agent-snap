# 09-integration 번들 크기 · 초기 로딩 실측 보고서

- 측정일: 2027-01-02
- 상위 문서: [plan.md](plan.md) · [spec.md](spec.md) AC 6 · [T5-bundle-startup-benchmark.md](../../../tasks/06/09-integration/T5-bundle-startup-benchmark.md)
- 측정 환경: Windows (`Microsoft Windows NT 10.0.26300.0`), `rustc 1.99.1`, `cargo 1.99.1`, Vite `8.4.5`, 프로파일 `release` (`cargo build --release -p snap-app -p snap-cli`, `npm run build`)

## 1. 바이너리 및 프론트엔드 번들 크기 실측 (추정값 없음)

| 대상 | 실제 크기 (바이트) | 환산 크기 | 비고 |
|---|---:|---:|---|
| `target/release/snap-app.exe` | 61,586,944 | 58.73 MiB | Tauri v2 + 공식 플러그인 5종 + 내장 Axum + `ui/dist` 정적 자산 + `snap-core`(13종 tree-sitter·rquickjs 포함) |
| `target/release/snap-cli.exe` | 51,535,360 | 49.15 MiB | Tauri 미포함 순수 CLI (`snap run`·`chat`·`server`·`ui` 런처) |
| `ui/dist/` 전체 (12파일) | 1,608,831 | 1.53 MiB | 프로덕션 빌드 전체 |
| `ui/dist/assets/index-*.js` (메인 청크) | 1,226,051 | 1.17 MiB (gzip 376.46 kB) | SolidJS + xterm.js + CodeMirror 코어 + marked + highlight.js 코어 |
| `ui/dist/assets/index-*.css` | 32,890 | 32.12 KiB (gzip 6.88 kB) | Tailwind CSS 4 |
| CodeMirror 지연 로드 언어 청크 9종 합계 | 349,502 | 341.31 KiB | 확장자별 동적 `import()` |

## 2. 초기 기동 시간 실측 (3회)

- 측정 방법: `target/release/snap-app.exe --workspace .` 실행 직후부터 내장 Axum 리스너(`127.0.0.1:55344`) 수락 준비 완료까지 `Stopwatch` 측정(회당 종료 후 250ms 대기).

| 회차 | 준비 완료 여부 | 소요 시간 (ms) | 비고 |
|---|---|---:|---|
| 1회 | 성공 | 1,665 | 콜드 스타트 |
| 2회 | 성공 | 1,014 | 웜 스타트 |
| 3회 | 성공 | 1,014 | 웜 스타트 |
| **중앙값** | **성공** | **1,014** | **약 1.01초 (범위 1,014~1,665ms)** |
