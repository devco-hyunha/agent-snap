// 인증 계층. Tauri에서는 server_token 명령으로 토큰을 받고,
// 브라우저 개발 경로는 Vite 프록시가 헤더를 대신 실으므로 빈 값으로 둠.
import { invoke } from "@tauri-apps/api/core";
import type { StartupStatusInfo } from "./types.ts";

const isTauriRuntime = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** 현재 기동 상태 반환. Tauri 밖(개발 모드)에서는 정상 상태로 간주. */
export const getStartupStatus = async (): Promise<StartupStatusInfo> => {
  if (!isTauriRuntime()) {
    return { ok: true, error: "", config_dir: "", https: false };
  }
  return invoke<StartupStatusInfo>("startup_status");
};

/** 기동 실패 시 설정 재읽기 및 내장 서버 점화 재시도. */
export const retryStartup = async (): Promise<StartupStatusInfo> => {
  if (!isTauriRuntime()) {
    return { ok: true, error: "", config_dir: "", https: false };
  }
  return invoke<StartupStatusInfo>("retry_startup");
};

/** 서버 토큰 반환. Tauri 밖에서는 프록시 주입에 맡겨 빈 문자열 반환. */
export const getServerToken = async (): Promise<string> => {
  if (!isTauriRuntime()) return "";
  return invoke<string>("server_token");
};

/** 서버 주소 반환. Tauri 밖에서는 빈 문자열(상대 경로 유지). */
export const getServerAddr = async (): Promise<string> => {
  if (!isTauriRuntime()) return "";
  return invoke<string>("server_addr");
};

/** 상대 경로 요청을 제품 실행 시 Axum 서버 주소로 변환. */
export const resolveRequestUrl = async (path: string): Promise<string> => {
  const addr = await getServerAddr();
  return addr.length > 0 && path.startsWith("/") ? `${addr}${path}` : path;
};

/** 모든 요청에 붙일 인증 헤더 생성. 토큰이 없으면 빈 헤더(프록시 주입). */
export const authHeaders = async (): Promise<Record<string, string>> => {
  const token = await getServerToken();
  return token.length > 0 ? { Authorization: `Bearer ${token}` } : {};
};
