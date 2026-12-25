// 在 jsdom 打開真正的 xterm.js，用鍵盤與滑鼠事件操作它，收集它要送給程式的文字。
import { Terminal } from "@xterm/xterm";
import { afterEach, vi } from "vitest";

const opened: { term: Terminal; box: HTMLElement }[] = [];
const [CELL_WIDTH, CELL_HEIGHT] = [10, 20];
/** 主區的寬度，終端機卡與右欄合起來和它一樣寬；平常是 0，看不出放不放得下右欄，就不會打開。 */
export const mainArea = { width: 0 };
/** 終端機那一塊的寬度：固定住時是那個寬度，平常是右欄剩下的，扣掉卡片外的留白與邊。 */
const screensWidth = (screens: HTMLElement) => {
  const side = document.querySelector<HTMLElement>("[data-side-column]");
  return parseInt(screens.style.width) || mainArea.width - (parseInt(side?.style.width ?? "") || 0) - 18;
};

/** jsdom 不排版，xterm.js 會要的幾個尺寸由這裡給：每一格 10×20。沒顯示的元素是 0。 */
export function giveSizes(cols = 80, rows = 24) {
  const isScreen = (element: Element) => element.classList.contains("xterm-screen");
  const isMeasure = (element: Element) => element.classList.contains("xterm-char-measure-element");
  const give = (name: "offsetWidth" | "offsetHeight", length: number) =>
    vi.spyOn(HTMLElement.prototype, name, "get").mockImplementation(function (this: HTMLElement) {
      return isMeasure(this) ? length : 0;
    });
  const giveClient = (name: "clientWidth" | "clientHeight", length: number) =>
    vi.spyOn(Element.prototype, name, "get").mockImplementation(function (this: Element) {
      if (name === "clientWidth" && this.matches("main")) return mainArea.width;
      if (name === "clientWidth" && this.matches("[data-terminal-screens]")) return screensWidth(this as HTMLElement);
      return isScreen(this) && !this.closest("[hidden]") ? length : 0;
    });
  // xterm.js 一次量 32 個字。
  give("offsetWidth", CELL_WIDTH * 32);
  give("offsetHeight", CELL_HEIGHT);
  giveClient("clientWidth", CELL_WIDTH * cols);
  giveClient("clientHeight", CELL_HEIGHT * rows);
  // xterm.js 會讀這兩個內距；瀏覽器的預設是 0，jsdom 是空字串。
  const style = document.createElement("style");
  style.textContent = ".xterm-screen { padding-left: 0px; padding-top: 0px }";
  document.head.append(style);
}

/** 80 欄 24 列的終端機。 */
export function openTerminal() {
  giveSizes();
  const box = document.createElement("div");
  document.body.append(box);
  const term = new Terminal({ allowProposedApi: true, macOptionIsMeta: true });
  opened.push({ term, box });
  term.open(box);
  const sent: string[] = [];
  term.onData((text) => sent.push(text));
  const area = term.textarea!;
  return {
    term,
    box,
    area,
    /** 到目前為止送出的內容；讀過就清掉。 */
    sent: () => sent.splice(0),
    /** 程式輸出這段內容，等 xterm.js 處理完。 */
    print: (text: string) => new Promise<void>((done) => term.write(text, done)),
    /** 按下一個鍵；回傳瀏覽器還會不會照預設處理它。 */
    press: (code: string, extra: KeyboardEventInit = {}) =>
      area.dispatchEvent(new KeyboardEvent("keydown", { ...keyOf(code), code, bubbles: true, cancelable: true, ...extra })),
    release: (code: string) => area.dispatchEvent(new KeyboardEvent("keyup", { ...keyOf(code), code, bubbles: true })),
  };
}

function keyOf(code: string): KeyboardEventInit {
  const letter = /^Key(.)$/.exec(code)?.[1];
  if (letter) return { key: letter.toLowerCase(), keyCode: letter.charCodeAt(0) };
  const keys: Record<string, [string, number]> = {
    Enter: ["Enter", 13],
    Escape: ["Escape", 27],
    Tab: ["Tab", 9],
    Backspace: ["Backspace", 8],
    Space: [" ", 32],
    Slash: ["/", 191],
  };
  const [key, keyCode] = keys[code] ?? [];
  return { key, keyCode };
}

afterEach(() => {
  mainArea.width = 0;
  for (const { term, box } of opened.splice(0)) {
    term.dispose();
    // 只拿走自己放的：app 的選單與對話框也在 body 裡，由 React 自己收。
    box.remove();
  }
  document.head.replaceChildren();
  vi.restoreAllMocks();
});
