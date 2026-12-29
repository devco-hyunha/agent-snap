// 변경사항·인라인 코멘트 서버 연동 서비스
import { getJson, postJson } from "./http.ts";
import { COMMENTS_API_PATH, DIFF_API_PATH } from "../constants/diff.constants.ts";
import type { DiffResponse } from "../types/diff.types.ts";
import type { DiffCommentItem } from "./types.ts";

// 워킹 트리 변경 diff 조회
export const fetchDiff = async (): Promise<DiffResponse> =>
  getJson<DiffResponse>(DIFF_API_PATH);

// 세션 저장 diff 인라인 코멘트 목록 조회
export const fetchComments = async (sessionId: string): Promise<DiffCommentItem[]> => {
  if (sessionId.length === 0) return [];
  try {
    const res = await getJson<{ comments?: DiffCommentItem[] }>(
      `${COMMENTS_API_PATH}?session_id=${encodeURIComponent(sessionId)}`,
    );
    return Array.isArray(res.comments) ? res.comments : [];
  } catch {
    return [];
  }
};

// diff 라인 인라인 코멘트 등록
export const postComment = async (
  sessionId: string,
  file: string,
  line: number,
  text: string,
): Promise<void> =>
  postJson(COMMENTS_API_PATH, { session_id: sessionId, file, line, text });
