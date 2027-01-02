const INPUT_TYPES = ['text', 'password', 'file', 'search', 'number', 'url'] as const;

// 텍스트 input·textarea·select·contentEditable 입력 요소 판별
const checkIsInput = (target: EventTarget | null) => {
  if (!target || typeof target !== 'object') return false;
  const el = target as Partial<HTMLElement & HTMLInputElement>;
  if (el.isContentEditable === true) return true;
  if (!el.tagName) return false;
  const name = el.tagName.toLowerCase();
  if (name === 'textarea' || name === 'select' || name === 'option') return true;
  if (name !== 'input') return false;
  const type = typeof el.type === 'string' ? el.type : '';
  return (INPUT_TYPES as readonly string[]).includes(type);
};

export { checkIsInput };
