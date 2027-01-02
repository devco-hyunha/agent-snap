// 워크스페이스 조회·등록·전환 서비스. GET /workspace, POST /workspace/register, POST /workspace 호출.
import { getJson, postJsonFor } from "./http.ts";
import type { WorkspaceInfo } from "./types.ts";

/** 현재 서버의 워크스페이스 요약을 가져옴. 실패 시 null 반환. */
export const fetchWorkspace = async (): Promise<WorkspaceInfo | null> => {
  try {
    return await getJson<WorkspaceInfo>("/workspace");
  } catch {
    return null;
  }
};

/** 존재하는 프로젝트 폴더를 동적 허용 목록에 등록. */
export const registerWorkspace = async (root: string): Promise<WorkspaceInfo> =>
  postJsonFor<WorkspaceInfo>("/workspace/register", { root });

/** 허용 목록에 있는 프로젝트 폴더로 활성 워크스페이스 전환. */
export const switchWorkspace = async (root: string): Promise<WorkspaceInfo> =>
  postJsonFor<WorkspaceInfo>("/workspace", { root });
