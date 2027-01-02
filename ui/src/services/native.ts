// Tauri 데스크톱 네이티브 연동 계층(다이얼로그·OS 알림·외부 링크·단일 인스턴스 이벤트).
// 이미 설치된 `@tauri-apps/api` IPC 경로로 공식 Rust 플러그인을 직접 호출하며 비-Tauri에서는 안전 폴백.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

const isTauriRuntime = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** 네이티브 폴더 선택 다이얼로그 열기. 비-Tauri 환경이나 취소 시 null 반환. */
export const pickWorkspaceFolder = async (): Promise<string | null> => {
  if (!isTauriRuntime()) return null;
  try {
    const picked = await invoke<string | string[] | null>("plugin:dialog|open", {
      options: { directory: true, multiple: false },
    });
    return typeof picked === "string" && picked.trim().length > 0 ? picked : null;
  } catch {
    return null;
  }
};

/** 네이티브 저장 다이얼로그로 텍스트 파일 저장. 저장 완료 시 true, 비-Tauri·취소 시 false 반환. */
export const saveTextWithDialog = async (
  defaultPath: string,
  content: string,
): Promise<boolean> => {
  if (!isTauriRuntime()) return false;
  try {
    const picked = await invoke<string | null>("plugin:dialog|save", {
      options: { defaultPath },
    });
    if (typeof picked !== "string" || picked.trim().length === 0) return false;
    await invoke("save_text_file", { path: picked, content });
    return true;
  } catch {
    return false;
  }
};

/** 창이 비포커스일 때 승인 대기·턴 완료 OS 알림을 표시. */
export const notifyWhenHidden = async (title: string, body: string): Promise<void> => {
  if (!isTauriRuntime() || (typeof document !== "undefined" && !document.hidden)) return;
  try {
    let granted = await invoke<boolean>("plugin:notification|is_permission_granted");
    if (!granted) {
      const state = await invoke<string>("plugin:notification|request_permission");
      granted = state === "granted";
    }
    if (granted) {
      await invoke("plugin:notification|notify", { options: { title, body } });
    }
  } catch {
    // 알림 권한 거부·미지원 환경은 무시하고 본 흐름 유지.
  }
};

/** 외부 HTTP/HTTPS 링크를 OS 기본 브라우저로 위임. */
export const openExternalLink = async (url: string): Promise<void> => {
  if (!/^https?:\/\//i.test(url)) return;
  if (isTauriRuntime()) {
    try {
      await invoke("plugin:opener|open_url", { url });
      return;
    } catch {
      // 폴백으로 아래 window.open 시도.
    }
  }
  window.open(url, "_blank", "noopener,noreferrer");
};

/** 단일 인스턴스 2차 실행 시 전달된 `--workspace` 전환 이벤트를 구독. */
export const listenOpenWorkspaceEvent = async (
  onWorkspacePath: (path: string) => void,
): Promise<() => void> => {
  if (!isTauriRuntime()) return () => {};
  try {
    const unlisten = await listen<string>("snap://open-workspace", (event) => {
      if (typeof event.payload === "string" && event.payload.trim().length > 0) {
        onWorkspacePath(event.payload.trim());
      }
    });
    return unlisten;
  } catch {
    return () => {};
  }
};
