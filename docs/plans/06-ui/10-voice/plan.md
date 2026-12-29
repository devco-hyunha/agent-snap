# 10-voice 음성 입력: 상세 기획

- 상태: 계획 (결정 112로 `10-voice`로 재정렬, `09-integration` 후속)
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 선행: 03 클라이언트(Tauri 2 + SolidJS, 결정 94), `06-ux-polish`, `07-core-runtime-wiring`, `08-context-memory-engine`, `09-integration`

## 목적

Tauri 웹뷰(WebView2·webkit2gtk) WebGPU 워커에서 Cohere Transcribe 2.0 Nano(ONNX q4)를 돌려 실시간 받아쓰기를 넣고, STT 원문을 로컬 모델로 문장 정제해 입력창에 넣는다(결정 85·87). llama-server는 쓰지 않는다.

## 근거(선행 계획 잔여)

- 상위 06 계획 「재현 검토 결과」 절의 결정 85 행과 결정 85 원문을 이 세부 계획이 받는다.
- 결정 85: Cohere Transcribe 2.0 Nano(Apache-2.0, 450M, ONNX q4 286MB, 실시간 스트리밍). llama-server는 비-STT라 배제.
- 결정 87: 받아쓰기 AI 정제 + 용어 사전(orca식).
- 리서치: `.local/research/06-analysis/voice/asr-model-compare.md`(벤치마크 표), Earshot 구조(이식 대상).

## 범위(In)

- WebView2 `navigator.gpu` 실측: Tauri WebView2 런타임에서 WebGPU 지원 여부를 먼저 실측해 결과를 기록한다(결정 94의 미확인 약점 해소).
- 모델 내려받기·SHA-256 무결성 검증: Hugging Face 모델 용량·라이선스 승인(`PROJECT_RULES.md`)을 거친 뒤 사용자 설정 폴더에 받고, SHA-256 해시를 검증한다.
- `getUserMedia`로 마이크 입력을 받는다.
- ONNX Runtime Web 워커에서 Cohere Transcribe 2.0 Nano(ONNX q4)를 돌린다. WebGPU 기본, WASM 폴백.
- 실시간 받아쓰기: 무음 1초 후 문장 확정.
- 받아쓰기 정제(결정 87): STT 원문을 로컬 모델 호출로 문장 정제 + 용어 사전. **옵트인**(꺼둘 수 있다). 설정 값은 `GET/POST /settings` 서버 저장 확장으로 영속화한다(결정 107 범위 확장).
- secure context 확인: `snap ui` 내장 Axum 서버는 localhost라 충족(결정 85).
- 입력창 연동: 받아쓰기·정제 결과를 06-3 입력창에 넣는다.

## 비범위(Out)

- llama-server 구동(결정 85에서 배제).
- TTS·음성 출력.
- 음성 명령(에이전트 제어). 받음말 입력만.
- `snap ui` 통합·슬립 방지(06-6).

## 설계 요약

- 워커는 별도 JS 모듈로 두고 프론트(SolidJS)에서 그 워커를 부른다. 모델 로딩·추론은 워커가 owns한다.
- WebGPU가 없으면 WASM 폴백으로 돌고, 폴백 여부를 UI에 밝힌다.
- 정제는 옵트인 설정이다. 꺼져 있으면 STT 원문이 그대로 입력창에 간다.
- 용어 사전은 파일로 두고 사용자가 고친다(하드코딩 금지).
- 모델 파일은 사용자 설정 폴더에 두고 처음 실행 때 받는다. 저장소에는 넣지 않는다(크기 286MB, q4).
- 금지: 06-1 분석 재실행, llama-server, TTS, 07~10 기능.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| 결정 85(리서치 확인분) | Cohere Nano 450M, ONNX q4 286MB, Apache-2.0, 스트리밍 | llama-server 배제, 저장소에 모델 안 넣음 | 확인 (2026-12-22) | 결정 85 |
| `.local/research/06-analysis/voice/asr-model-compare.md` | 벤치마크 표 | WebGPU 기본 + WASM 폴백 | 확인 (2026-12-22) | - |
| `docs/plans/06-ui.md` | 「재현 검토 결과」 절의 결정 85 행 | secure context는 localhost 충족 | 확인 (2026-12-22) | 결정 85 |
| 결정 87 | 정제·용어 사전 | 옵트인, 용어 사전 파일로 | 확인 (2026-12-22) | 결정 87 |
| 결정 94·107 | Tauri 2 + SolidJS 스택, 설정 API 범위 | WebView2 `navigator.gpu` 실측, HF 모델 SHA-256 검증, 음성 정제 옵트인 `GET/POST /settings` 서버 저장 확장 | 확인 (2026-12-28) | 결정 94·107 |

## 리스크

- **모델이 286MB(q4)라 첫 실행에 내려받기가 필요하다**(결정 85 미해결 항목). 내려받기 전 Hugging Face 용량·라이선스 승인을 받고 SHA-256 검증과 실패 처리를 T1에 넣는다. 실패하면 텍스트 입력으로 계속 쓸 수 있어야 한다.
- WebView2의 `navigator.gpu` 지원이 드라이버·OS별로 다를 수 있다. T1에서 먼저 실측하고, 미지원이면 WASM 폴백 여부를 UI에 밝히고 벤치마크 표와 견줘 기록한다.
- 마크다운 코드·경로를 voice-optimized 프롬프트로 유지하는 문제(결정 85)는 정제 단계에서 확인하고 결과를 남긴다.
- secure context는 localhost에서 충족하지만, 외부 주소로 서버를 열면(TLS, 결정 76) 확인이 필요하다.

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | WebView2 `navigator.gpu` 실측 + 모델 내려받기·SHA-256 검증(HF 승인 연계) + 워커 골격(WebGPU 기본·WASM 폴백) | 저장소에 모델 파일 커밋, 승인 없는 모델 내려받기 | 실측 기록·검증된 워커 골격 | `navigator.gpu` 결과 기록, 해시 검증, 워커 로딩·폴백 표시 |
| T2 | 마이크 입력 + 실시간 받아쓰기(무음 1초 확정) | TTS·음성 명령 | 받아쓰기 | 마이크 입력 → 문장 확정 |
| T3 | 받아쓰기 정제(옵트인, `GET/POST /settings` 서버 저장 확장) + 용어 사전 | 기본으로 켜기, 용어 하드코딩 | 정제 결과·설정 저장 | 설정 저장·재시작 유지, 켜고 끌 때 결과 확인 |
| T4 | 입력창 연동 + 코드·경로 품질 확인 | 06-6 통합(`snap ui`) | 입력창 반영 | 받아쓰기가 입력창에 들어옴 |
| T-FIN | 구조 점검 | - | 구조 점검 표 | 작업 파일 전체 표 작성 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `ui/src/**` | 음성 워커 JS 모듈·WebGPU/WASM 추론·마이크/정제 상태·입력창 연동·UI 컴포넌트·용어 사전 연동(Tauri+SolidJS 프론트 경로) | 계획 |
| `crates/snap-app/**` | Tauri WebView2 권한·모델 내려받기/검증 보조 창구(필요 시) | 계획 |
| `crates/snap-core/src/server/` | 음성 정제 옵트인 `GET/POST /settings` 서버 저장 확장 | 계획 |
| `docs/tasks/06/10-voice/T1-voice-worker.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/10-voice/T2-dictation.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/10-voice/T3-refine.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/10-voice/T4-input-wiring.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/10-voice/T-FIN-structure-check.md` | 구조 점검 표 | 계획 |

## DoD

- WebView2 `navigator.gpu` 실측 결과가 기록되어 있다.
- 모델 파일은 Hugging Face 승인 후 사용자 설정 폴더에 받고 SHA-256 검증을 통과하며 저장소에 커밋되지 않는다.
- Tauri 웹뷰 WebGPU에서 Cohere Nano가 돌아 받아쓰기가 동작한다. 미지원이면 WASM 폴백이 돌고 폴백 여부를 밝힌다.
- 무음 1초 후 문장이 확정된다.
- 정제 옵트인이 `GET/POST /settings` 서버 저장으로 영속화되고, 켜면 원문이 정제되며 끄면 원문이 그대로 간다.
- 용어 사전이 파일로 바뀌고 하드코딩이 없다.
- llama-server가 쓰이지 않는다.
- Rust 게이트 3종(Windows·WSL 각 1회) 및 프론트 게이트(`pnpm exec tsc --noEmit`, `pnpm lint`, 단위 테스트) 통과.
- 리뷰 PASS.
