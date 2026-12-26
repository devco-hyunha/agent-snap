// 단축키 엔진 타입 (caption-studio 계승)
export type ShortcutType = 'down' | 'hold' | 'up';

/** document keydown 핸들러 */
export type ShortcutKeyHandler = (event: KeyboardEvent) => void;

export interface ShortcutParams {
  mask: string;
  handler: ShortcutKeyHandler;
  type?: ShortcutType;
  list?: string;
  preventDefault?: boolean;
  enableInInput?: boolean;
  placeholder?: string;
}

/** mask token → event.code 맵 */
export interface CodeMap {
  [token: string]: string | string[];
}

/** mask modifier 토큰 */
export type ModifierToken = 'ctrl' | 'alt' | 'shift' | 'meta';

/** keydown modifier presses */
export interface ModifierState {
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}

/** keydown 입력 */
export interface KeyEventInput extends ModifierState {
  code: string;
  key: string;
}

/** mask 문자열 파싱 결과 */
export interface MaskObject {
  ctrl?: boolean;
  alt?: boolean;
  shift?: boolean;
  meta?: boolean;
  code?: string | string[];
}

export interface ShortcutsApi {
  code: CodeMap;
  callback: (fn: ShortcutKeyHandler | null) => void;
  start: (list?: string) => ShortcutsApi;
  stop: () => ShortcutsApi;
  add: (params: ShortcutParams) => ShortcutsApi;
  remove: (params: Pick<ShortcutParams, 'mask' | 'type' | 'list'>) => ShortcutsApi;
  removeAll: () => void;
  search: (mask: string) => boolean;
}