// 변경(Diff) 탭 사용자 명시 Git 스테이징·Hunk 되돌리기·로컬 커밋 서비스.
import { postJson } from "./http.ts";

export const stageDiffFile = async (path: string): Promise<void> => {
  await postJson("/diff/stage", { path });
};

export const unstageDiffFile = async (path: string): Promise<void> => {
  await postJson("/diff/unstage", { path });
};

export const revertDiffHunk = async (path: string, patch: string): Promise<void> => {
  await postJson("/diff/revert-hunk", { path, patch });
};

export const commitDiffChanges = async (message: string): Promise<void> => {
  await postJson("/diff/commit", { message });
};
