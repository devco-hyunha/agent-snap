// stream 함수 타입.
import type { RawEvent, ChatRow, EventPayload } from "./stream.types";

export type EventConverter = (raw: RawEvent) => ChatRow | null;
export type EventDescriber = (name: string, payload: EventPayload) => string;