// 一個鍵要送給程式的位元組，和在 Herdr 裡按同一個鍵一樣（2026-12-23 以 hc 0.1.23 的 hc keys 實測）。
// xterm.js 6.0.0 只會傳統編碼，不認得程式要求的延伸鍵盤模式，所以由這裡追蹤模式並編碼。
import { detectPlatform } from "@speclink/ui";
import type { Terminal } from "@xterm/xterm";

/** 程式要求的鍵盤模式：kitty 鍵盤協定的旗標，與 xterm 的 modifyOtherKeys 等級。 */
export interface Keyboard {
  kitty: number;
  modifyOtherKeys: number;
}

const NAMED: Record<string, number> = { Enter: 13, Tab: 9, Escape: 27, Backspace: 127, Space: 32 };
const SYMBOLS: Record<string, string> = {
  Minus: "-",
  Equal: "=",
  BracketLeft: "[",
  BracketRight: "]",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  Comma: ",",
  Period: ".",
  Slash: "/",
  Backquote: "`",
};

/** 沒按修飾鍵時這個鍵打出的字，依使用者的鍵盤配置；配置看不出來時依鍵的位置。 */
export function textOf({ key, code, keyCode, shiftKey, altKey }: KeyboardEvent): string | undefined {
  // 輸入法、Shift 與 Option 會換掉 `key`，字母的 `keyCode` 不變。
  if (keyCode >= 65 && keyCode <= 90) return String.fromCharCode(keyCode).toLowerCase();
  if (/^[!-~]$/.test(key) && !shiftKey && !altKey) return key;
  return /^Key([A-Z])$/.exec(code)?.[1].toLowerCase() ?? /^Digit(\d)$/.exec(code)?.[1] ?? SYMBOLS[code];
}

/** 輸入法正在處理這個鍵。Safari 在選完字之後才送出那個按鍵，那時只剩 229 認得出來。 */
export const isComposing = ({ isComposing, keyCode }: KeyboardEvent) => isComposing || keyCode === 229;

/** 要送出的位元組；null 是交給 xterm.js，它送的和 Herdr 相同。 */
export function keyBytes(event: KeyboardEvent, { kitty, modifyOtherKeys }: Keyboard): string | null {
  if (isComposing(event)) return null;
  const { code, shiftKey, altKey, ctrlKey } = event;
  const modifiers = 1 + (shiftKey ? 1 : 0) + (altKey ? 2 : 0) + (ctrlKey ? 4 : 0);
  const named = NAMED[code];
  if (kitty & 1) {
    if (code === "Escape" && modifiers === 1) return "\x1b[27u";
    const point = named ? modifiers > 1 && named : (altKey || ctrlKey) && textOf(event)?.charCodeAt(0);
    return point ? `\x1b[${point};${modifiers}u` : null;
  }
  if (modifiers === 5 && textOf(event) === "/") return "\x1f";
  if (!named || code === "Escape" || modifiers === 1) return null;
  if (modifyOtherKeys === 2) {
    // Ctrl+Space 與 Ctrl+Backspace 本來就有自己的位元組。
    if (modifiers === 5 && (code === "Space" || code === "Backspace")) return null;
  } else if (code !== "Enter" || altKey) {
    return null;
  }
  return `\x1b[27;${modifiers};${named}~`;
}

/** 按住的是不是 app 自己的組合鍵：macOS 是 ⌘，其他平台是 Ctrl+Shift。 */
export function commandHeld(event: KeyboardEvent | MouseEvent): boolean {
  return detectPlatform() === "macos" ? event.metaKey : event.ctrlKey && event.shiftKey;
}

/** 從程式的輸出得知它要的鍵盤模式。一般畫面與替代畫面各有一份 kitty 的堆疊。 */
function trackKeyboard(term: Terminal): () => Keyboard {
  const blank = () => ({ normal: { flags: 0, kept: [] as number[] }, alternate: { flags: 0, kept: [] as number[] } });
  let screens = blank();
  let modifyOtherKeys = 0;
  const screen = () => screens[term.buffer.active.type];
  const number = (value: number | number[] | undefined, fallback: number) => (typeof value === "number" ? value : fallback);

  term.parser.registerCsiHandler({ prefix: "=", final: "u" }, ([flags, how]) => {
    const [change, current] = [number(flags, 0), screen()];
    if (how === 2) current.flags |= change;
    else if (how === 3) current.flags &= ~change;
    else current.flags = change;
    return true;
  });
  term.parser.registerCsiHandler({ prefix: ">", final: "u" }, ([flags]) => {
    const current = screen();
    current.kept.push(current.flags);
    // 程式的輸出不可信：不讓它把堆疊撐到無限大。
    if (current.kept.length > 100) current.kept.shift();
    current.flags = number(flags, 0);
    return true;
  });
  term.parser.registerCsiHandler({ prefix: "<", final: "u" }, ([count]) => {
    const current = screen();
    const popped = current.kept.splice(-Math.max(1, number(count, 1)));
    current.flags = popped[0] ?? 0;
    return true;
  });
  term.parser.registerCsiHandler({ prefix: ">", final: "m" }, ([resource, level]) => {
    if (resource === 4) modifyOtherKeys = number(level, 0);
    return false;
  });
  term.parser.registerEscHandler({ final: "c" }, () => {
    screens = blank();
    modifyOtherKeys = 0;
    return false;
  });
  return () => ({ kitty: screen().flags, modifyOtherKeys });
}

/** 接手 xterm.js 送不對的按鍵。 */
export function takeKeys(term: Terminal): void {
  const keyboard = trackKeyboard(term);
  /** 在這個終端機按下、還沒放開的鍵。 */
  const held = new Set<string>();
  term.textarea?.addEventListener("blur", () => held.clear());
  term.attachCustomKeyEventHandler((event) => {
    const pressed = event.type === "keydown";
    if (event.type === "keyup") held.delete(event.code);
    else if (pressed && !event.repeat) held.add(event.code);
    // 焦點移過來時還按著的鍵，不是要給程式的：在跳窗或按鈕上按住的 Enter，重複的那幾下會把剛放進去的文字送出。
    if (pressed && event.repeat && !held.has(event.code)) {
      event.preventDefault();
      return false;
    }
    if (commandHeld(event) && textOf(event) === "c" && term.hasSelection()) {
      if (pressed) void navigator.clipboard.writeText(term.getSelection());
      event.preventDefault();
      return false;
    }
    // ⌘ 開頭的不送進程式。不標記為已處理，選單才收得到。
    if (event.metaKey) return false;
    const bytes = keyBytes(event, keyboard());
    if (bytes === null) return true;
    // xterm.js 不會替我們標記；沒標記的 Ctrl+Enter，macOS 會拿去打開選單。
    event.preventDefault();
    event.stopPropagation();
    if (pressed) term.input(bytes);
    return false;
  });
}
