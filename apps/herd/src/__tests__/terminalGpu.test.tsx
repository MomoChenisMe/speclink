// 用顯示卡繪製的終端機。jsdom 沒有 WebGL，外掛換成替身；字有沒有畫對只能在真正的 WebView 裡看。
import type { Terminal } from "@xterm/xterm";
import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { listed, openCard } from "./fakeTerminals";
import { onMac } from "./onMac";
import { row, select } from "./openApp";

type Listener = (page?: HTMLCanvasElement) => void;

const loaded = vi.hoisted(() => [] as { term?: Terminal; disposed: boolean; tell: (event: string, page?: HTMLCanvasElement) => void }[]);

vi.mock("@xterm/addon-webgl", () => ({
  WebglAddon: class {
    term?: Terminal;
    disposed = false;
    private readonly listeners: Record<string, Set<Listener>> = { added: new Set(), removed: new Set(), lost: new Set() };
    onAddTextureAtlasCanvas = this.on("added");
    onRemoveTextureAtlasCanvas = this.on("removed");
    onContextLoss = this.on("lost");
    private on(event: string) {
      return (listener: Listener) => {
        this.listeners[event].add(listener);
        return { dispose: () => this.listeners[event].delete(listener) };
      };
    }
    tell(event: string, page?: HTMLCanvasElement) {
      for (const listener of [...this.listeners[event]]) listener(page);
    }
    activate(term: Terminal) {
      this.term = term;
      loaded.push(this);
    }
    dispose() {
      this.disposed = true;
    }
  },
}));

beforeEach(onMac);
afterEach(() => {
  loaded.length = 0;
});

/** 打開 `t17p` 與 `t18k`，主區顯示的是 `t18k`；`t17p` 上有一行字。 */
async function openTwo() {
  const card = await openCard([row(), row({ address: "t18k" })]);
  await card.terminals.print("t17p", "還在這裡");
  // 沒顯示的畫面用名稱找不到，切走之前先拿。
  const t17p = card.terminals.termOf("t17p");
  await select("t18k");
  await card.terminals.ready("t18k");
  const terms = { t17p, t18k: card.terminals.termOf("t18k") };
  const gpuOf = (address: keyof typeof terms) => loaded.find(({ term }) => term === terms[address])!;
  return {
    ...card,
    terms,
    gpuOf,
    /** 目前的字型清單；換了就是換了一份新的貼圖。 */
    families: () => [terms.t17p.options.fontFamily, terms.t18k.options.fontFamily],
    /** 共用的貼圖又滿了 8 頁，還在用的終端機都回報，等到換完。 */
    fillPages: () =>
      act(async () => {
        for (let count = 0; count < 8; count++) {
          const page = document.createElement("canvas");
          for (const gpu of loaded) if (!gpu.disposed) gpu.tell("added", page);
        }
        await new Promise((done) => setTimeout(done, 20));
      }),
  };
}

describe("維持文字正確時不影響使用者", () => {
  it("貼圖滿 8 頁時一起換，包含沒顯示的那一個", async () => {
    const { families, fillPages } = await openTwo();
    const [before] = families();
    expect(families()).toEqual([before, before]);
    await fillPages();
    const [after] = families();
    expect(after).not.toBe(before);
    expect(families()).toEqual([after, after]);
  });

  it("往上捲並選取文字時：位置、選取的文字、大小與鍵盤焦點不變，程式什麼都沒收到", async () => {
    const { app, terminals, terms, families, fillPages } = await openTwo();
    await terminals.print("t18k", Array.from({ length: 200 }, (_, line) => `第 ${line + 1} 行`).join("\r\n"));
    const term = terms.t18k;
    term.scrollLines(-50);
    term.select(0, term.buffer.active.viewportY + 3, 9);
    const picked = term.getSelection();
    expect(picked).toMatch(/^第 \d+ 行$/);
    const look = () => ({
      line: term.buffer.active.viewportY,
      picked: term.getSelection(),
      size: [term.cols, term.rows],
      text: terminals.text("t18k"),
      focus: document.activeElement,
    });
    const heard = () =>
      ["terminal_input", "terminal_reply", "terminal_resize", "terminal_facts", "terminal_focus"].map(app.calls);
    const [seen, sent, [family]] = [look(), heard(), families()];
    expect(terminals.region("t18k").contains(seen.focus)).toBe(true);

    await fillPages();
    expect(families()).not.toContain(family);
    expect(look()).toEqual(seen);
    expect(heard()).toEqual(sent);

    const copied = vi.fn();
    fireEvent.copy(term.textarea!, { clipboardData: { setData: copied } });
    expect(copied).toHaveBeenCalledWith("text/plain", picked);
  });

  it("程式連續輸出時換：沒有少掉輸出，也沒有收到按鍵或大小改變", async () => {
    const { app, terminals, families, fillPages } = await openTwo();
    const [before] = families();
    await terminals.print("t18k", "前半段");
    await fillPages();
    await terminals.print("t18k", "後半段");
    expect(families()).not.toContain(before);
    expect(terminals.text("t18k")).toBe("前半段後半段");
    for (const command of ["terminal_input", "terminal_reply", "terminal_resize"]) expect(app.calls(command)).toEqual([]);
  });

  it("程式正在更新整個畫面時：結束後才換", async () => {
    const { terminals, families, fillPages } = await openTwo();
    const before = families();
    await terminals.print("t18k", "\x1b[?2026h更新中");
    await fillPages();
    expect(families()).toEqual(before);
    await terminals.print("t18k", "\x1b[?2026l");
    await waitFor(() => expect(families()).not.toContain(before[0]));
  });

  it("關掉其中一個之後，另一個照常換", async () => {
    const { app, terminals, families, fillPages } = await openTwo();
    const before = families();
    const errors = vi.spyOn(console, "error");
    await app.send(listed([row({ address: "t18k" })]));
    await waitFor(() => expect(terminals.latest("t17p").closed).toBe(true));
    await fillPages();
    const [gone, stays] = families();
    expect(gone).toBe(before[0]);
    expect(stays).not.toBe(before[1]);
    expect(errors).not.toHaveBeenCalled();
  });

  it("其中一個失去顯示卡繪製：改用一般繪製，不再被更改，另一個照常換", async () => {
    const { terminals, families, fillPages, gpuOf } = await openTwo();
    const before = families();
    await act(async () => gpuOf("t17p").tell("lost"));
    expect(gpuOf("t17p").disposed).toBe(true);
    await fillPages();
    await fillPages();
    await fillPages();
    const [lost, stays] = families();
    expect(lost).toBe(before[0]);
    expect(stays).not.toBe(before[1]);
    expect(screen.queryByRole("alert")).toBeNull();
    await select("t17p");
    expect(terminals.text("t17p")).toBe("還在這裡");
  });
});
