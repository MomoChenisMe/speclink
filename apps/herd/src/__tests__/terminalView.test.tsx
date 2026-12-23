import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { fakeTerminals, typed } from "./fakeTerminals";
import { herdState, onMac, openApp, project, row, select } from "./openApp";

const listed = (rows: Row[] = [row()]) => herdState({ projects: [project("acme-web", rows)] });
const main = () => within(screen.getByRole("main"));

/** 打開 app 並點進第一個 agent 的終端機。 */
async function openTerminal(rows: Row[] = [row()], commands: Record<string, (args: Record<string, unknown>) => unknown> = {}) {
  onMac();
  const terminals = fakeTerminals();
  const app = openApp(listed(rows), { ...terminals.commands, ...commands });
  await select(rows[0].address);
  await terminals.ready(rows[0].address);
  return { app, terminals, input: () => typed(app.calls("terminal_input")) };
}

/** 帶著內容的貼上事件；使用者按 ⌘V 時由瀏覽器送出。 */
function paste(target: Element, { text = "", image }: { text?: string; image?: File }) {
  const items = image ? [{ kind: "file", type: image.type, getAsFile: () => image }] : [];
  const event = new Event("paste", { bubbles: true, cancelable: true });
  Object.assign(event, { clipboardData: { items, getData: (type: string) => (type === "text/plain" ? text : "") } });
  return act(async () => {
    target.dispatchEvent(event);
  });
}

const picture = (bytes: number) => new File([new Uint8Array(bytes)], "截圖.png", { type: "image/png" });

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.documentElement.removeAttribute("data-theme");
});

describe("點 agent 進入它的終端機", () => {
  it("以主區的大小打開，取得鍵盤焦點，打的字直接送進去", async () => {
    const { app, terminals, input } = await openTerminal();
    expect(terminals.latest("t17p").request).toEqual({
      address: "t17p",
      cols: 100,
      rows: 30,
      active: true,
      display: { bg: "#ffffff", fg: "#1f2328", cursor: "#1f2328", cell: [10, 20] },
    });
    expect(terminals.region("t17p").contains(document.activeElement)).toBe(true);
    await userEvent.keyboard("1{Enter}");
    await waitFor(() => expect(input()).toBe("1\r"));
    expect(app.calls("terminal_input")[0].view).toBe(1);
  });

  it("agent 畫縮圖的格子是空白，不是一排方框", async () => {
    const { terminals } = await openTerminal();
    await terminals.print("t17p", "│\x1b[38;2;0;0;7m\u{10eeee}\u0305\u0305\u{10eeee}\u0305\u030d\x1b[39m│");
    expect(terminals.text("t17p").replace(/[\u{e0100}-\u{e01ef}]/gu, "")).toBe("│  │");
  });

  it("再點一次左欄的同一列，鍵盤焦點回到終端機，沒有重新打開", async () => {
    const { app, terminals } = await openTerminal();
    act(() => (document.activeElement as HTMLElement).blur());
    await select("t17p");
    expect(terminals.region("t17p").contains(document.activeElement)).toBe(true);
    expect(app.calls("terminal_open")).toHaveLength(1);
  });

  it("畫出程式的輸出，畫完多少才還多少額度", async () => {
    const { app, terminals } = await openTerminal();
    await terminals.print("t17p", "要用哪一個？\r\n1. 甲\r\n");
    await terminals.print("t17p", "2. 乙");
    expect(terminals.text("t17p")).toBe("要用哪一個？\n1. 甲\n2. 乙");
    const total = new TextEncoder().encode("要用哪一個？\r\n1. 甲\r\n2. 乙").length;
    await waitFor(() =>
      expect(app.calls("terminal_ack").reduce((sum, { bytes }) => sum + (bytes as number), 0)).toBe(total),
    );
  });

  it("終端機自動產生的回覆分開送，焦點的回報由核心自己送", async () => {
    const { app, terminals, input } = await openTerminal();
    await terminals.print("t17p", "\x1b[?1004h\x1b[5n");
    await waitFor(() => expect(typed(app.calls("terminal_reply"))).toBe("\x1b[0n"));
    act(() => (document.activeElement as HTMLElement).blur());
    await userEvent.click(terminals.region("t17p").querySelector(".xterm-screen")!);
    expect(terminals.region("t17p").contains(document.activeElement)).toBe(true);
    expect(input()).toBe("");
  });

  it("接不上時說出原因", async () => {
    const { app, terminals } = await openTerminal();
    await terminals.emit("t17p", { kind: "end", reason: "failed", message: "hc 拒絕了這個連線" });
    expect((await main().findByRole("alert")).textContent).toContain("hc 拒絕了這個連線");
    await app.expectAccessible();
  });
});

describe("貼上文字與圖片", () => {
  it("多行文字標示為貼上的內容，一次送出", async () => {
    const { terminals, input } = await openTerminal();
    await terminals.print("t17p", "\x1b[?2004h");
    await paste(terminals.region("t17p").querySelector("textarea")!, { text: "第一行\n第二行\n第三行" });
    await waitFor(() => expect(input()).toBe("\x1b[200~第一行\r第二行\r第三行\x1b[201~"));
  });

  it("程式沒有要貼上標記時不加", async () => {
    const { terminals, input } = await openTerminal();
    await paste(terminals.region("t17p").querySelector("textarea")!, { text: "ls" });
    await waitFor(() => expect(input()).toBe("ls"));
  });

  it("貼上的內容不能自己結束貼上", async () => {
    const { terminals, input } = await openTerminal();
    await terminals.print("t17p", "\x1b[?2004h");
    // 只移除一次的話，剩下的會重新組成結束標記。
    await paste(terminals.region("t17p").querySelector("textarea")!, { text: "a\x1b[20\x1b[201~1~\x9b201~\x03rm -rf\tb" });
    await waitFor(() => expect(input()).not.toBe(""));
    const inside = /^\x1b\[200~(.*)\x1b\[201~$/s.exec(input())![1];
    expect(inside).not.toMatch(/[\x00-\x08\x0b-\x0c\x0e-\x1f\x7f-\x9f]/);
    expect(inside).toContain("rm -rf\tb");
  });

  it("截圖存到終端機旁邊，再把路徑貼進去", async () => {
    let stored: Uint8Array | undefined;
    const { terminals, input } = await openTerminal([row()], {
      terminal_put_image: (bytes) => {
        stored = bytes as unknown as Uint8Array;
        return "/files/t17p/image.png";
      },
    });
    const internals = (window as unknown as { __TAURI_INTERNALS__: { invoke: (...args: unknown[]) => unknown } }).__TAURI_INTERNALS__;
    const invoke = vi.spyOn(internals, "invoke");
    await terminals.print("t17p", "\x1b[?2004h");
    await paste(terminals.region("t17p").querySelector("textarea")!, { image: picture(400_000) });
    await waitFor(() => expect(input()).toBe("\x1b[200~/files/t17p/image.png\x1b[201~"));
    expect(stored).toHaveLength(400_000);
    const call = invoke.mock.calls.find(([command]) => command === "terminal_put_image")!;
    expect(call[2]).toEqual({ headers: { terminal: "t17p" } });
  });

  it("9 MB 的圖片：什麼都不送，說明超過 8 MB", async () => {
    const { app, terminals, input } = await openTerminal();
    await paste(terminals.region("t17p").querySelector("textarea")!, { image: picture(9 * 1024 * 1024) });
    expect((await main().findByRole("alert")).textContent).toContain("圖片超過 8 MB");
    expect(app.calls("terminal_put_image")).toEqual([]);
    expect(input()).toBe("");
    await app.expectAccessible();
  });

  it("存檔失敗時說出原因，換一個終端機後不再顯示", async () => {
    const { terminals } = await openTerminal([row(), row({ address: "t18k" })], {
      terminal_put_image: () => Promise.reject("hc 沒有回應"),
    });
    await paste(terminals.region("t17p").querySelector("textarea")!, { image: picture(10) });
    expect((await main().findByRole("alert")).textContent).toContain("hc 沒有回應");
    await select("t18k");
    expect(main().queryByRole("alert")).toBeNull();
  });
});

describe("以 ⌘ 點開網址", () => {
  /** 在畫面的第一列、第 `column` 欄按一下。 */
  async function clickAt(terminals: ReturnType<typeof fakeTerminals>, column: number, metaKey: boolean) {
    const target = terminals.region("t17p").querySelector(".xterm-screen")!;
    const at = { clientX: column * 10 + 5, clientY: 10, metaKey, bubbles: true };
    await act(async () => {
      for (const type of ["mousemove", "mousedown", "mouseup"]) {
        fireEvent(target, new MouseEvent(type, at));
        await new Promise((done) => setTimeout(done, 20));
      }
    });
  }

  it("按住 ⌘ 點網址就打開，直接點不打開", async () => {
    const { app, terminals } = await openTerminal();
    await terminals.print("t17p", "看 https://example.com/docs 這頁");
    await clickAt(terminals, 10, false);
    expect(app.calls("open_url")).toEqual([]);
    await clickAt(terminals, 10, true);
    expect(app.calls("open_url")).toEqual([{ url: "https://example.com/docs" }]);
  });

  it("程式標出的連結也一樣，其他種類的不打開", async () => {
    const { app, terminals } = await openTerminal();
    await terminals.print("t17p", "\x1b]8;;file:///etc/hosts\x07hosts\x1b]8;;\x07     \x1b]8;;https://example.com/a\x07here\x1b]8;;\x07");
    await clickAt(terminals, 2, true);
    expect(app.calls("open_url")).toEqual([]);
    await clickAt(terminals, 11, true);
    expect(app.calls("open_url")).toEqual([{ url: "https://example.com/a" }]);
  });
});

describe("終端機大小跟著正在操作的視窗", () => {
  it("主區變寬時欄數變多", async () => {
    const { app, terminals } = await openTerminal();
    await terminals.resizeTo(140, 30);
    await waitFor(() => expect(app.calls("terminal_resize")).toEqual([{ view: 1, cols: 140, rows: 30 }]));
    expect(terminals.termOf("t17p").cols).toBe(140);
  });

  it("在背景時不送大小；回來時送出目前的大小與焦點", async () => {
    const { app, terminals } = await openTerminal();
    await terminals.windowFocus(false);
    await waitFor(() => expect(app.calls("terminal_focus")).toEqual([{ view: 1, focused: false }]));
    await terminals.resizeTo(140, 30);
    expect(app.calls("terminal_resize")).toEqual([]);

    await terminals.windowFocus(true);
    await waitFor(() => expect(app.calls("terminal_focus")).toHaveLength(2));
    expect(app.calls("terminal_focus")[1]).toEqual({ view: 1, focused: true });
    expect(app.calls("terminal_resize")).toEqual([{ view: 1, cols: 140, rows: 30 }]);
  });

  it("大小由別的視窗決定時照那個大小顯示，不送出自己的", async () => {
    const { app, terminals } = await openTerminal();
    await terminals.windowFocus(false);
    await terminals.emit("t17p", { kind: "size", cols: 60, rows: 20, leads: false });
    await waitFor(() => expect(terminals.termOf("t17p").cols).toBe(60));
    expect(terminals.termOf("t17p").rows).toBe(20);
    expect(app.calls("terminal_resize")).toEqual([]);

    await terminals.windowFocus(true);
    await waitFor(() => expect(app.calls("terminal_resize")).toEqual([{ view: 1, cols: 100, rows: 30 }]));
    expect(terminals.termOf("t17p").cols).toBe(100);
  });

  it("舊版核心說畫面過時的時候重新接上，不搶大小，也不說斷線", async () => {
    const { terminals } = await openTerminal();
    await terminals.print("t17p", "舊的畫面");
    await terminals.windowFocus(false);
    await terminals.emit("t17p", { kind: "stale" });
    await terminals.ready("t17p", 2);
    expect(terminals.latest("t17p").request.active).toBe(false);
    expect(terminals.opened[0].closed).toBe(true);
    expect(main().queryByText("正在重新連線")).toBeNull();
    expect(terminals.text("t17p")).toBe("舊的畫面");
    await terminals.print("t17p", "新的畫面");
    expect(terminals.text("t17p")).toBe("新的畫面");
  });
});

describe("切換時保留最近的終端機", () => {
  it("切回來時停在剛才捲到的位置，沒有重新載入", async () => {
    const { app, terminals } = await openTerminal([row(), row({ address: "t18k" })]);
    await terminals.print("t17p", "一行\r\n".repeat(200));
    terminals.termOf("t17p").scrollLines(-50);
    const scrolled = terminals.termOf("t17p").buffer.active.viewportY;

    await select("t18k");
    await terminals.ready("t18k");
    await waitFor(() => expect(app.calls("terminal_focus")).toEqual([{ view: 1, focused: false }]));
    await terminals.resizeTo(120, 30);
    expect(app.calls("terminal_resize")).toEqual([{ view: 2, cols: 120, rows: 30 }]);

    await select("t17p");
    await waitFor(() => expect(app.calls("terminal_focus").slice(-1)).toEqual([{ view: 1, focused: true }]));
    expect(terminals.termOf("t17p").buffer.active.viewportY).toBe(scrolled);
    expect(terminals.region("t17p").contains(document.activeElement)).toBe(true);
    expect(app.calls("terminal_open")).toHaveLength(2);
    expect(terminals.latest("t17p").closed).toBe(false);
  });

  it("依序看過 9 個之後，第一個的畫面關掉；切回去時重新載入", async () => {
    const addresses = Array.from({ length: 9 }, (_, index) => `t${index + 1}a`);
    const { terminals } = await openTerminal(addresses.map((address) => row({ address })));
    for (const address of addresses.slice(1, 8)) {
      await select(address);
      await terminals.ready(address);
    }
    expect(terminals.opened.some(({ closed }) => closed)).toBe(false);
    await select("t9a");
    await terminals.ready("t9a");
    await waitFor(() => expect(terminals.opened.filter(({ closed }) => closed)).toHaveLength(1));
    expect(terminals.latest("t1a").closed).toBe(true);

    await select("t1a");
    await terminals.ready("t1a", 2);
    await waitFor(() => expect(terminals.latest("t2a").closed).toBe(true));
  });
});

describe("連線中斷後接回原本的終端機", () => {
  it("保留最後的畫面並說明正在重新連線；接回後是最新的畫面", async () => {
    const { app, terminals } = await openTerminal();
    await terminals.print("t17p", "中斷前");
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await terminals.emit("t17p", { kind: "end", reason: "lost" });
    expect(main().getByRole("status").textContent).toContain("正在重新連線");
    expect(terminals.text("t17p")).toBe("中斷前");
    await app.expectAccessible();

    await act(() => vi.advanceTimersByTimeAsync(2000));
    expect(terminals.opened).toHaveLength(2);
    await terminals.emit("t17p", { kind: "end", reason: "lost" });
    expect(main().getByRole("status").textContent).toContain("正在重新連線");

    await act(() => vi.advanceTimersByTimeAsync(2000));
    expect(terminals.opened).toHaveLength(3);
    await terminals.print("t17p", "現在的畫面");
    expect(terminals.text("t17p")).toBe("現在的畫面");
    expect(main().queryByText("正在重新連線")).toBeNull();
  });

  it("中斷期間打的字不會在接回後送出", async () => {
    const { terminals, input } = await openTerminal();
    await userEvent.keyboard("a");
    await waitFor(() => expect(input()).toBe("a"));
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await terminals.emit("t17p", { kind: "end", reason: "lost" });
    fireEvent.keyDown(document.activeElement!, { key: "x", code: "KeyX", keyCode: 88 });
    await paste(document.activeElement!, { text: "刪除" });
    await act(() => vi.advanceTimersByTimeAsync(2000));
    await terminals.print("t17p", "$ ");
    fireEvent.keyDown(document.activeElement!, { key: "b", code: "KeyB", keyCode: 66 });
    await waitFor(() => expect(input()).toBe("ab"));
  });
});

describe("看過做完的 agent 時記下來", () => {
  const done = (extra: Partial<Row> = {}) => row({ state: "done", ...extra });

  it("視窗在最前面，看滿 1 秒就記下來", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app } = await openTerminal([row()]);
    await act(() => vi.advanceTimersByTimeAsync(3000));
    expect(app.calls("mark_seen")).toEqual([]);

    await app.send(listed([done()]));
    await act(() => vi.advanceTimersByTimeAsync(900));
    expect(app.calls("mark_seen")).toEqual([]);
    // 期間送來的新狀態不會讓時間重算。
    await app.send(listed([done({ created: 2 })]));
    await act(() => vi.advanceTimersByTimeAsync(200));
    expect(app.calls("mark_seen")).toEqual([{ address: "t17p" }]);

    await app.send(listed([done({ seen: true })]));
    await act(() => vi.advanceTimersByTimeAsync(3000));
    expect(app.calls("mark_seen")).toHaveLength(1);
  });

  it("在背景時做完：回到 Speclink Herd 才記", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app, terminals } = await openTerminal([row()]);
    await terminals.windowFocus(false);
    await app.send(listed([done()]));
    await act(() => vi.advanceTimersByTimeAsync(5000));
    expect(app.calls("mark_seen")).toEqual([]);
    await terminals.windowFocus(true);
    await act(() => vi.advanceTimersByTimeAsync(1100));
    expect(app.calls("mark_seen")).toEqual([{ address: "t17p" }]);
  });

  it("還沒滿 1 秒就換到別的終端機：不記", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app } = await openTerminal([done(), row({ address: "t18k" })]);
    await act(() => vi.advanceTimersByTimeAsync(300));
    fireEvent.click(screen.getByRole("button", { name: / t18k / }));
    await act(() => vi.advanceTimersByTimeAsync(3000));
    expect(app.calls("mark_seen")).toEqual([]);
  });
});

describe("打開設定再回來", () => {
  it("設定開著時做完不算看過；回來時沒有重新打開，鍵盤焦點回到終端機", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app, terminals } = await openTerminal();
    fireEvent.click(screen.getByRole("button", { name: "設定" }));
    expect(main().queryByRole("region", { name: "t17p 的畫面" })).toBeNull();
    await app.send(listed([row({ state: "done" })]));
    await act(() => vi.advanceTimersByTimeAsync(3000));
    expect(app.calls("mark_seen")).toEqual([]);

    fireEvent.click(screen.getByRole("button", { name: "完成" }));
    expect(main().queryByRole("button", { name: "完成" })).toBeNull();
    expect(terminals.region("t17p").contains(document.activeElement)).toBe(true);
    expect(terminals.opened).toHaveLength(1);
    expect(terminals.latest("t17p").closed).toBe(false);
    await act(() => vi.advanceTimersByTimeAsync(1100));
    expect(app.calls("mark_seen")).toEqual([{ address: "t17p" }]);
  });
});

describe("終端機配合亮色與深色", () => {
  it("外觀改變時換顏色，也告訴核心；畫面上的文字都還在", async () => {
    const changed = new Set<(event: { matches: boolean }) => void>();
    const system = { dark: false };
    vi.stubGlobal("matchMedia", (media: string) => ({
      media,
      get matches() {
        return media.includes("dark") && system.dark;
      },
      addEventListener: (_: string, listener: () => void) => changed.add(listener),
      removeEventListener: (_: string, listener: () => void) => changed.delete(listener),
      addListener() {},
      removeListener() {},
    }));
    const { app, terminals } = await openTerminal();
    await terminals.print("t17p", "還在這裡");
    const background = () => terminals.termOf("t17p").options.theme?.background;
    expect(background()).toBe("#ffffff");

    system.dark = true;
    await act(async () => changed.forEach((listener) => listener({ matches: true })));
    expect(background()).toBe("#171717");
    expect(terminals.text("t17p")).toBe("還在這裡");
    await waitFor(() => expect(app.calls("terminal_facts")).toHaveLength(1));
    expect(app.calls("terminal_facts")[0]).toMatchObject({ view: 1, display: { bg: "#171717", cell: [10, 20] } });

    // app 自己指定亮色時，以它為準。
    await act(async () => document.documentElement.setAttribute("data-theme", "light"));
    expect(background()).toBe("#ffffff");
  });
});
