import { beforeEach, describe, expect, it, vi } from "vitest";

import { takeKeys } from "../terminal/keys";
import { pixelMouse, takeWheel } from "../terminal/wheel";
import { onMac } from "./onMac";
import { openTerminal } from "./openTerminal";

const SHIFT = { shiftKey: true };
const CTRL = { ctrlKey: true };
const OPTION = { altKey: true };
const COMMAND = { metaKey: true };

/** 要求延伸鍵盤模式的序列。Claude Code 要的是 kitty 的旗標 5。 */
const KITTY = "\x1b[>5u";
const MODIFY_OTHER_KEYS = "\x1b[>4;2m";

beforeEach(onMac);

function openWithKeys() {
  const opened = openTerminal();
  takeKeys(opened.term);
  return opened;
}

describe("按鍵和在 Herdr 裡一致", () => {
  // 每一格是 2026-12-23 在 hc 0.1.23 上用 hc keys 量到的位元組：沒有延伸模式、kitty、modifyOtherKeys。
  it.each([
    ["Shift+Enter", "Enter", SHIFT, "\x1b[27;2;13~", "\x1b[13;2u", "\x1b[27;2;13~"],
    ["Ctrl+Enter", "Enter", CTRL, "\x1b[27;5;13~", "\x1b[13;5u", "\x1b[27;5;13~"],
    ["Option+P", "KeyP", OPTION, "\x1bp", "\x1b[112;3u", "\x1bp"],
    ["Esc", "Escape", {}, "\x1b", "\x1b[27u", "\x1b"],
    ["Option+Enter", "Enter", OPTION, "\x1b\r", "\x1b[13;3u", "\x1b[27;3;13~"],
    ["Ctrl+C", "KeyC", CTRL, "\x03", "\x1b[99;5u", "\x03"],
    ["Ctrl+Space", "Space", CTRL, "\x00", "\x1b[32;5u", "\x00"],
    ["Ctrl+/", "Slash", CTRL, "\x1f", "\x1b[47;5u", "\x1f"],
    ["Shift+Tab", "Tab", SHIFT, "\x1b[Z", "\x1b[9;2u", "\x1b[27;2;9~"],
    ["Option+Backspace", "Backspace", OPTION, "\x1b\x7f", "\x1b[127;3u", "\x1b[27;3;127~"],
    ["Ctrl+Backspace", "Backspace", CTRL, "\b", "\x1b[127;5u", "\b"],
    ["Ctrl+Option+K", "KeyK", { ...CTRL, ...OPTION }, "\x1b\x0b", "\x1b[107;7u", "\x1b\x0b"],
    ["Enter", "Enter", {}, "\r", "\r", "\r"],
    ["Tab", "Tab", {}, "\t", "\t", "\t"],
    ["Backspace", "Backspace", {}, "\x7f", "\x7f", "\x7f"],
  ])("%s 在三種鍵盤模式送出的位元組", async (_name, code, modifiers, legacy, kitty, other) => {
    for (const [ask, expected] of [["", legacy], [KITTY, kitty], [MODIFY_OTHER_KEYS, other]]) {
      const { print, press, sent } = openWithKeys();
      await print(ask);
      const leftToBrowser = press(code, modifiers);
      expect(sent()).toEqual([expected]);
      // 沒標記為已處理的話，macOS 會把 Ctrl+Enter 當成打開選單。
      expect(leftToBrowser).toBe(false);
    }
  });

  it("鍵盤配置不是 QWERTY 時看打出的字；輸入法或 Option 換掉它時才看鍵的位置", async () => {
    const { print, press, sent } = openWithKeys();
    // Dvorak：C 在 I 的位置，Z 在 / 的位置。
    press("Slash", { key: "z", keyCode: 90, ...CTRL });
    expect(sent()).toEqual(["\x1a"]);
    await print(KITTY);
    press("KeyI", { key: "c", keyCode: 67, ...CTRL });
    press("KeyC", { key: "ㄏ", ...CTRL });
    press("KeyP", { key: "π", ...OPTION });
    press("KeyC", { key: "C", ...CTRL, ...SHIFT });
    press("Slash", { key: "?", ...CTRL, ...SHIFT });
    expect(sent()).toEqual(["\x1b[99;5u", "\x1b[99;5u", "\x1b[112;3u", "\x1b[99;6u", "\x1b[47;6u"]);
  });

  it("兩個畫面各記各的鍵盤模式，離開全螢幕程式後回到原本的", async () => {
    const { print, press, sent } = openWithKeys();
    await print(KITTY);
    await print("\x1b[?1049h");
    press("Escape");
    expect(sent()).toEqual(["\x1b"]);

    await print("\x1b[>1u\x1b[>0u");
    press("Escape");
    expect(sent()).toEqual(["\x1b"]);
    await print("\x1b[<u");
    press("Escape");
    expect(sent()).toEqual(["\x1b[27u"]);

    await print("\x1b[<9u\x1b[?1049l");
    press("Escape");
    expect(sent()).toEqual(["\x1b[27u"]);
  });

  it("程式可以直接設定、加上或拿掉旗標", async () => {
    const { print, press, sent } = openWithKeys();
    for (const [change, expected] of [
      ["\x1b[=5u", "\x1b[27u"],
      ["\x1b[=1;3u", "\x1b"],
      ["\x1b[=1;2u", "\x1b[27u"],
      ["\x1b[=0;1u", "\x1b"],
    ]) {
      await print(change);
      press("Escape");
      expect(sent()).toEqual([expected]);
    }
  });

  it("終端機整個重設後，鍵盤模式也回到最初", async () => {
    const { print, press, sent } = openWithKeys();
    await print(`${KITTY}${MODIFY_OTHER_KEYS}\x1bc`);
    press("Escape");
    press("Tab", SHIFT);
    expect(sent()).toEqual(["\x1b", "\x1b[Z"]);
  });

  it("在別的地方按著的鍵移過來：重複的那幾下不送；放開再按才算", () => {
    const { area, press, release, sent } = openWithKeys();
    for (const code of ["Enter", "KeyA"]) {
      expect(press(code, { repeat: true })).toBe(false);
      expect(sent()).toEqual([]);
    }
    release("Enter");
    press("Enter");
    press("Enter", { repeat: true });
    expect(sent()).toEqual(["\r", "\r"]);
    // 按著時加按 Shift，原本的鍵照樣重複。
    press("ShiftLeft", { key: "Shift", keyCode: 16, ...SHIFT });
    press("Enter", { repeat: true });
    expect(sent()).toEqual(["\r"]);
    // 在這裡按下，離開之後才放開。
    area.dispatchEvent(new FocusEvent("blur"));
    press("Enter", { repeat: true });
    expect(sent()).toEqual([]);
  });

  it("選字期間的按鍵不攔，交給輸入法", async () => {
    const { print, press, sent } = openWithKeys();
    await print(KITTY);
    expect(press("Enter", { shiftKey: true, isComposing: true, keyCode: 229 })).toBe(true);
    expect(press("Escape", { keyCode: 229 })).toBe(true);
    expect(sent()).toEqual([]);
  });

  it("有選取文字時按 ⌘C 是複製，程式收不到按鍵", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    vi.stubGlobal("navigator", { userAgent: navigator.userAgent, clipboard: { writeText } });
    const { term, print, press, sent } = openWithKeys();
    // 80 欄放不下，自動換行。
    const long = "x".repeat(100);
    await print(`${long}\r\nnext`);
    term.select(0, 0, 100);
    press("KeyC", COMMAND);
    expect(writeText.mock.calls).toEqual([[long]]);
    press("KeyI", { key: "c", keyCode: 67, ...COMMAND }); // Dvorak
    expect(writeText).toHaveBeenCalledTimes(2);

    term.clearSelection();
    press("KeyC", COMMAND);
    expect(writeText).toHaveBeenCalledTimes(2);
    expect(sent()).toEqual([]);
    vi.unstubAllGlobals();
  });

  it("其他 ⌘ 開頭的組合鍵留給選單，程式收不到", async () => {
    const { print, press, sent } = openWithKeys();
    await print(KITTY);
    for (const code of ["KeyV", "KeyQ", "Enter", "Backspace"]) {
      expect(press(code, COMMAND)).toBe(true);
    }
    expect(sent()).toEqual([]);
  });
});

describe("捲動與選取", () => {
  /** 滾輪移動的距離，單位是像素；每一列是 20。 */
  function openWithWheel() {
    const opened = openTerminal();
    takeWheel(opened.term);
    const wheel = (deltaY: number, extra: WheelEventInit = {}) =>
      opened.term.element!.dispatchEvent(
        new WheelEvent("wheel", { deltaY, clientX: 15, clientY: 25, bubbles: true, cancelable: true, ...extra }),
      );
    return { ...opened, wheel };
  }

  const MOUSE = "\x1b[?1049h\x1b[?1000h\x1b[?1006h";
  const UP = "\x1b[<64;2;2M";
  const DOWN = "\x1b[<65;2;2M";

  it("程式自己處理滑鼠時，每滿一列送一次", async () => {
    const { print, wheel, sent } = openWithWheel();
    await print(MOUSE);
    wheel(-12);
    expect(sent()).toEqual([]);
    wheel(-12);
    expect(sent()).toEqual([UP]);
    wheel(-16);
    expect(sent()).toEqual([UP]);
  });

  it("一次移動十列的距離就送十次", async () => {
    const { print, wheel, sent } = openWithWheel();
    await print(MOUSE);
    wheel(-200);
    expect(sent()).toEqual(Array(10).fill(UP));
    wheel(3, { deltaMode: WheelEvent.DOM_DELTA_LINE });
    expect(sent()).toEqual(Array(3).fill(DOWN));
  });

  it("方向相反時從頭累計", async () => {
    const { print, wheel, sent } = openWithWheel();
    await print(MOUSE);
    wheel(-19);
    wheel(19);
    expect(sent()).toEqual([]);
    wheel(1);
    expect(sent()).toEqual([DOWN]);
  });

  it("程式沒有要滑鼠時不攔，由終端機捲自己的歷史", async () => {
    const { term, print, wheel, sent } = openWithWheel();
    await print("line\r\n".repeat(100));
    const handler = vi.spyOn(term, "attachCustomWheelEventHandler");
    takeWheel(term);
    const event = new WheelEvent("wheel", { deltaY: -200, cancelable: true });
    expect(handler.mock.calls[0][0](event)).toBe(true);
    expect(event.defaultPrevented).toBe(false);
    wheel(-200);
    expect(sent()).toEqual([]);
  });

  it("以像素回報滑鼠時，換算成告訴核心的那個格子大小", async () => {
    const { term, print } = openTerminal();
    const mouse = pixelMouse(term);
    // 畫面 800×480；告訴核心的每一格是 21×43。
    const cell: [number, number] = [21, 43];
    const report = "\x1b[<0;405;250M";
    expect(mouse.place(report, cell)).toBe(report);

    await print("\x1b[?1000h\x1b[?1016h");
    // 第 40 欄、第 12 列（從 0 起算）的中間。
    const [, x, y] = /<0;(\d+);(\d+)M/.exec(mouse.place(report, cell))!;
    expect(Math.floor(Number(x) / cell[0])).toBe(40);
    expect(Math.floor(Number(y) / cell[1])).toBe(12);
    expect(mouse.place("\x1b[<0;9999;9999m", cell)).toBe("\x1b[<0;1679;1031m");
    expect(mouse.place("一般文字", cell)).toBe("一般文字");

    await print("\x1b[?1016l");
    expect(mouse.place(report, cell)).toBe(report);
    await print("\x1b[?1016h\x1bc");
    expect(mouse.place(report, cell)).toBe(report);
  });
});
