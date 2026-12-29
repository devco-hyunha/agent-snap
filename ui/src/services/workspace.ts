// 워크스페이스 정보 조회 서비스. GET /workspace에서 현재 바인딩된 작업 폴더 요약을 읽는다.
import { getJson } from "./http.ts";
import type { WorkspaceInfo } from "./types.ts";

/** 현재 서버의 워크스페이스 요약을 가져온다. 실패 시 null 반환. */
export const fetchWorkspace = async (): Promise<WorkspaceInfo | null> => {
  try {
    return await getJson<WorkspaceInfo>("/workspace");
  } catch {
    return null;
  }
};