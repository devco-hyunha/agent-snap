// 변경사항 연동 함수. 서버 정본 라우트만 부르며 뷰는 네트워크를 모른다.
import { getJson, postJson } from "./http.ts";
import { COMMENTS_API_PATH, DIFF_API_PATH } from "../constants/diff.constants.ts";
import type { DiffResponse } from "../types/diff.types.ts";

/** 서버에서 워킹 트리 변경 diff를 받는다. */
export const fetchDiff = async (): Promise<DiffResponse> =>
  getJson<DiffResponse>(DIFF_API_PATH);

/** diff 라인 인라인 코멘트를 세션 컨텍스트로 등록한다. */
export const postComment = async (
  sessionId: string,
  file: string,
  line: number,
  text: string,
): Promise<void> =>
  postJson(COMMENTS_API_PATH, { session_id: sessionId, file, line, text });