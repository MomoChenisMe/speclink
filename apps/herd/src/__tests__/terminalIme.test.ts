import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { fixIme } from "../terminal/ime";
import { openTerminal } from "./openTerminal";

function openWithIme() {
  const outer = document.createElement("div");
  document.body.append(outer);
  const opened = openTerminal();
  outer.append(opened.box);
  const stop = fixIme(opened.term, opened.box);
  const { area } = opened;
  /** 輸入法處理掉的按鍵。 */
  const imeKey = (code: string, extra: KeyboardEventInit = {}) => opened.press(code, { keyCode: 229, ...extra });
  const compose = (type: "start" | "update" | "end", data: string) =>
    area.dispatchEvent(new CompositionEvent(`composition${type}`, { data, bubbles: true }));
  return {
    ...opened,
    outer,
    stop,
    imeKey,
    /** 依序打出選字過程的文字，再選定最後一個。順序是在 WKWebView 上量到的：文字先進輸入框，keydown 在後。 */
    composeAndPick: (texts: string[]) => {
      const [before, after] = [area.value.slice(0, area.selectionStart), area.value.slice(area.selectionEnd)];
      const change = (data: string, inputType: string) => {
        area.value = before + data + after;
        area.setSelectionRange(before.length + data.length, before.length + data.length);
        area.dispatchEvent(new InputEvent("input", { data, inputType, isComposing: true, bubbles: true }));
      };
      compose("start", "");
      for (const text of texts) {
        compose("update", text);
        change(text, "insertCompositionText");
        imeKey("KeyB", { isComposing: true });
        vi.advanceTimersByTime(100);
      }
      const picked = texts[texts.length - 1];
      change("", "deleteCompositionText");
      change(picked, "insertFromComposition");
      compose("end", picked);
    },
    keyPress: (key: string) =>
      area.dispatchEvent(
        new KeyboardEvent("keypress", { key, charCode: key.charCodeAt(0), bubbles: true, cancelable: true }),
      ),
    /** 瀏覽器把文字放進輸入框。 */
    insert: (data: string) => {
      area.value += data;
      area.dispatchEvent(new InputEvent("input", { data, inputType: "insertText", bubbles: true, composed: true }));
    },
  };
}

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe("中文輸入法正常運作", () => {
  it("選定後只送出一次", () => {
    const { imeKey, composeAndPick, sent } = openWithIme();
    composeAndPick(["ㄅ", "ㄅㄚ", "把", "把匯出改成背景執行"]);
    imeKey("Enter");
    vi.advanceTimersByTime(100);
    expect(sent()).toEqual(["把匯出改成背景執行"]);
  });

  it("選字時直接打標點：選定的字與標點各送出一次", () => {
    const { imeKey, insert, composeAndPick, sent } = openWithIme();
    composeAndPick(["ㄅ", "吧"]);
    insert("，");
    imeKey("Comma");
    vi.advanceTimersByTime(100);
    expect(sent().join("")).toBe("吧，"); // 兩段隔得夠近時 xterm.js 會合成一次送
  });

  it("輸入法開著時按一次 Shift+1 就送出一個「！」", () => {
    const { press, imeKey, insert, sent } = openWithIme();
    // 在 WKWebView 上量到的是文字先到；xterm.js 的 issue 記的是 keydown 先到。它兩種都會漏掉。
    for (const inputFirst of [true, false]) {
      press("ShiftLeft", { key: "Shift", keyCode: 16, shiftKey: true });
      if (inputFirst) insert("！");
      imeKey("Digit1", { key: "!", shiftKey: true });
      vi.advanceTimersByTime(5);
      if (!inputFirst) insert("！");
      vi.advanceTimersByTime(100);
      expect(sent()).toEqual(["！"]);
    }
  });

  it("連按兩次同一個符號就送出兩個", () => {
    const { press, imeKey, insert, sent } = openWithIme();
    press("ShiftLeft", { key: "Shift", keyCode: 16, shiftKey: true });
    for (let pressed = 0; pressed < 2; pressed++) {
      insert("！");
      imeKey("Digit1", { key: "!", shiftKey: true });
      vi.advanceTimersByTime(20);
    }
    vi.advanceTimersByTime(100);
    expect(sent()).toEqual(["！", "！"]);
  });

  it("打完符號馬上按 Enter：符號先送出", () => {
    const { press, imeKey, insert, sent } = openWithIme();
    press("ShiftLeft", { key: "Shift", keyCode: 16, shiftKey: true });
    insert("！");
    imeKey("Digit1", { key: "!", shiftKey: true });
    vi.advanceTimersByTime(10);
    press("Enter");
    vi.advanceTimersByTime(100);
    expect(sent()).toEqual(["！", "\r"]);
  });

  // 2026-12-24 在 WKWebView 上重現：打「你好世界」後按 ⌘←，再打「再見」，送出的是「世界」。
  it.each([
    ["⌘←", "ArrowLeft", (area: HTMLTextAreaElement) => area.setSelectionRange(0, 0)],
    ["⌘A", "KeyA", (area: HTMLTextAreaElement) => area.select()],
  ])("打過字後按 %s 再打，送出的是新打的字", (_name, code, browserDefault) => {
    const { area, press, composeAndPick, sent } = openWithIme();
    composeAndPick(["你", "你好世界"]);
    vi.advanceTimersByTime(100);
    press(code, { metaKey: true });
    browserDefault(area);
    composeAndPick(["再", "再見"]);
    vi.advanceTimersByTime(100);
    expect(sent()).toEqual(["你好世界", "再見"]);
  });

  it("選字期間按 ⌘ 不動輸入框", () => {
    const { area, imeKey } = openWithIme();
    area.value = "ㄅㄚ";
    imeKey("ArrowLeft", { metaKey: true, isComposing: true });
    expect(area.value).toBe("ㄅㄚ");
  });

  it("xterm.js 自己送出的字不再送一次", () => {
    const { press, keyPress, imeKey, insert, sent } = openWithIme();
    // 大寫字母由 keypress 送出，之後瀏覽器仍會送 input。
    press("KeyA", { key: "A", shiftKey: true });
    keyPress("A");
    insert("A");
    vi.advanceTimersByTime(100);
    expect(sent()).toEqual(["A"]);

    // keydown 之後立刻有文字時，xterm.js 會從輸入框的變化送出。
    imeKey("Comma");
    insert("，");
    vi.advanceTimersByTime(100);
    expect(sent()).toEqual(["，"]);
  });

  it("等待期間程式的自動回覆不算送出過那個字", () => {
    const { term, press, imeKey, insert, sent } = openWithIme();
    press("ShiftLeft", { key: "Shift", keyCode: 16, shiftKey: true });
    insert("1");
    imeKey("Digit1");
    term.input("\x1b[?1;2c", false);
    vi.advanceTimersByTime(100);
    expect(sent()).toEqual(["\x1b[?1;2c", "1"]);
  });

  describe("在行尾選字", () => {
    /** 讓選字的文字在第 `left` 像素、寬 `width`；畫面寬 800。 */
    async function composeAt(left: number, width: number) {
      const opened = openWithIme();
      const view = opened.box.querySelector<HTMLElement>(".composition-view")!;
      const screen = opened.box.querySelector<HTMLElement>(".xterm-screen")!;
      vi.spyOn(view, "offsetWidth", "get").mockReturnValue(width);
      vi.spyOn(screen, "offsetWidth", "get").mockReturnValue(800);
      view.classList.add("active");
      view.style.left = `${left}px`;
      opened.area.style.left = `${left}px`;
      await Promise.resolve();
      return { ...opened, view };
    }

    it("超出右緣的文字往左移，輸入框跟著移", async () => {
      const { view, area } = await composeAt(760, 90);
      expect(view.style.left).toBe("710px");
      expect(area.style.left).toBe("710px");
    });

    it("放得下時不動", async () => {
      const { view, area } = await composeAt(400, 90);
      expect(view.style.left).toBe("400px");
      expect(area.style.left).toBe("400px");
    });

    it("外層被捲動時立刻歸零，終端機自己的捲動不受影響", () => {
      const { outer, box, stop } = openWithIme();
      const scroll = (element: HTMLElement) => {
        element.scrollLeft = 60;
        element.dispatchEvent(new Event("scroll"));
        return element.scrollLeft;
      };
      expect(scroll(outer)).toBe(0);
      expect(scroll(document.documentElement)).toBe(0);
      expect(scroll(box.querySelector<HTMLElement>(".xterm-viewport") ?? box)).toBe(60);
      stop();
      expect(scroll(outer)).toBe(60);
    });
  });
});
