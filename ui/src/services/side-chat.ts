// 사이드 채팅 연동 함수. 서버 정본 라우트만 부르며 뷰는 네트워크를 모른다.
import { getJson, postJson } from "./http.ts";
import { SIDE_CHAT_API_PATH_TEMPLATE } from "../constants/side-chat.constants.ts";
import type { SideChatResponse } from "../types/side-chat.types.ts";

const sidePath = (sessionId: string): string =>
  SIDE_CHAT_API_PATH_TEMPLATE.replace("{session_id}", encodeURIComponent(sessionId));

/** 지정한 세션의 사이드 채팅 메시지 목록을 받는다. */
export const fetchSideMessages = async (sessionId: string): Promise<SideChatResponse> =>
  getJson<SideChatResponse>(sidePath(sessionId));

/** 사이드 채팅 메시지를 보내고 새로 저장된 메시지를 받는다. */
export const postSideMessage = async (
  sessionId: string,
  text: string,
): Promise<SideChatResponse> => {
  await postJson(sidePath(sessionId), { text });
  return fetchSideMessages(sessionId);
};