// 커스텀 슬래시 명령 목록 조회 서비스(`GET /commands`).
import { getJson } from "./http.ts";
import type { CommandsApiResponse } from "./types.ts";
import type { CustomCommandItem } from "../state/prompt/autocomplete.types.ts";

/** 프로젝트·사용자 커스텀 슬래시 명령 목록 조회. */
export const fetchCustomCommands = async (): Promise<readonly CustomCommandItem[]> => {
  const res = await getJson<CommandsApiResponse>("/commands");
  return res.commands ?? [];
};
