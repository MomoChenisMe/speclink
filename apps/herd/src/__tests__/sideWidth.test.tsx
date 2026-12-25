// 右欄的寬度：怎麼算、記在哪裡，以及拖分隔線、用鍵盤調整。
import { act, fireEvent, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { FitAddon } from "@xterm/addon-fit";
import { afterEach, describe, expect, it, vi } from "vitest";

import { board, row, select, work } from "./openApp";
import { inSide, openBeside, showing, side, sideWidthNow } from "./openBeside";
import { started, talk } from "./openBoard";
import { mainArea } from "./openTerminal";
import { readSideWidth, sideWidth, writeSideWidth } from "../sideWidth";

afterEach(() => {
  localStorage.clear();
  vi.unstubAllGlobals();
});

describe("寬度的算法", () => {
  // 主區 1115、1116、1172、1652，就是視窗寬 1383、1384、1440、1920。
  it.each([
    [1115, null, null, null],
    [1116, 380, 380, 550],
    [1172, 422, 400, 600],
    [1652, 440, 400, 600],
  ])("主區寬 %i：沒拖過的變更 %s、討論 %s，記住 600 時 %s", (area, change, discussion, dragged) => {
    expect(sideWidth(area, "change", null)?.now ?? null).toBe(change);
    expect(sideWidth(area, "discussion", null)?.now ?? null).toBe(discussion);
    expect(sideWidth(area, "change", 600)?.now ?? null).toBe(dragged);
    expect(sideWidth(area, "discussion", 600)?.now ?? null).toBe(dragged);
  });

  it("最窄 380，最寬留 60 欄給終端機；記住的寬度超過時停在那裡", () => {
    expect(sideWidth(1172, "change", null)).toEqual({ now: 422, least: 380, most: 606 });
    expect(sideWidth(1172, "change", 5000)!.now).toBe(606);
    expect(sideWidth(1172, "change", 100)!.now).toBe(380);
  });
});

describe("記住的寬度", () => {
  it("存成整數的字串，讀得回來；清掉之後就是沒拖過", () => {
    expect(readSideWidth()).toBeNull();
    writeSideWidth(600);
    expect(localStorage.getItem("speclink-herd.side-width")).toBe("600");
    expect(readSideWidth()).toBe(600);
    writeSideWidth(null);
    expect(localStorage.getItem("speclink-herd.side-width")).toBeNull();
    expect(readSideWidth()).toBeNull();
  });

  it.each(["", "abc", "-1", "0", "Infinity", "NaN"])("儲存的是「%s」：當成沒拖過", (stored) => {
    localStorage.setItem("speclink-herd.side-width", stored);
    expect(readSideWidth()).toBeNull();
  });

  it("儲存區不能用：讀的時候當成沒拖過，寫的時候不丟出錯誤", () => {
    const fail = () => {
      throw new Error("儲存區停用");
    };
    const broken = { getItem: fail, setItem: fail, removeItem: fail } as unknown as Storage;
    expect(readSideWidth(broken)).toBeNull();
    expect(() => writeSideWidth(600, broken)).not.toThrow();
    expect(() => writeSideWidth(null, broken)).not.toThrow();
  });
});

describe("拖分隔線", () => {
  const FILES = { "bulk-export/tasks.md": "## 1. 佇列\n\n- [ ] 1.1 建立佇列\n" };
  const t17p = row({ work: work({ change: "bulk-export", skill: "speclink-apply" }) });
  const t20b = row({ address: "t20b", created: 2, work: work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }) });
  const BOARD = board([started("bulk-export")], { discussions: { active: [talk("bulk-export-plan")], archived: [] } });
  /** 視窗寬 1440 時的主區。 */
  const AREA = 1172;

  const divider = () => screen.getByRole("separator", { name: "調整右欄的寬度" });
  const values = () => ["now", "min", "max"].map((which) => Number(divider().getAttribute(`aria-value${which}`)));

  const open = async (width = AREA) => {
    const opened = await openBeside([t17p, t20b], BOARD, FILES, {}, width);
    await showing("bulk-export");
    const { app, terminals } = opened;
    const screens = () => terminals.region("t17p").parentElement!;
    let laidOut = screens().clientWidth;
    /** 瀏覽器排版一次：終端機那一塊的寬度變了才通知。 */
    const layOut = async () => {
      const width = screens().clientWidth;
      if (width === laidOut) return;
      laidOut = width;
      await terminals.resizeTo(Math.floor(width / 8.5), 30);
    };
    /** 按住主鍵的指標；`extra` 改成別的情形。 */
    const pointer = async (type: string, x = 0, { pointerId = 1, ...extra }: PointerEventInit = {}) => {
      const buttons = type === "pointerdown" || type === "pointermove" ? 1 : 0;
      const event = new MouseEvent(type, { clientX: x, button: 0, buttons, bubbles: true, cancelable: true, ...extra });
      await act(async () => void fireEvent(divider(), Object.assign(event, { pointerId })));
      await layOut();
    };
    return {
      ...opened,
      pointer,
      layOut,
      /** 按住分隔線，依序經過這些地方；不放開。 */
      drag: async (from: number, ...to: number[]) => {
        await pointer("pointerdown", from);
        for (const x of to) await pointer("pointermove", x);
      },
      screensWidth: () => screens().clientWidth,
      resizes: () => app.calls("terminal_resize").length,
    };
  };

  it("往左拖到底：右欄從 422 變成 606；拖的時候終端機沒有重新排版，放開後只排一次，焦點還在終端機", async () => {
    const { app, terminals, drag, pointer, screensWidth, resizes } = await open();
    const typing = document.activeElement;
    expect(typing).toBe(terminals.region("t17p").querySelector("textarea"));
    expect(sideWidthNow()).toBe("422px");
    expect(values()).toEqual([422, 380, 606]);
    const [before, sent] = [screensWidth(), resizes()];

    await drag(750, 700, 600, 200);
    expect(sideWidthNow()).toBe("606px");
    expect(values()[0]).toBe(606);
    expect([screensWidth(), resizes()]).toEqual([before, sent]);
    expect(localStorage).toHaveLength(0);

    await pointer("pointerup", 200);
    expect(sideWidthNow()).toBe("606px");
    expect([screensWidth(), resizes()]).toEqual([before - 184, sent + 1]);
    expect(readSideWidth()).toBe(606);
    expect(document.activeElement).toBe(typing);
    await app.expectAccessible();
  });

  it("從專案頁進入終端機：右欄一開始就是對的寬度，終端機只排版一次；在專案頁時改了視窗大小也一樣", async () => {
    await openBeside([t17p], BOARD, FILES, {}, AREA);
    await showing("bulk-export");
    /** 終端機每次量自己有多大時，右欄是多寬。 */
    const measured: string[] = [];
    vi.spyOn(FitAddon.prototype, "proposeDimensions").mockImplementation(() => {
      measured.push(sideWidthNow());
      return { cols: 80, rows: 24 };
    });
    for (const [area, width] of [[AREA, "422px"], [1652, "440px"]] as const) {
      await userEvent.click(screen.getByRole("button", { name: "返回看板" }));
      mainArea.width = area;
      measured.length = 0;
      await select("t17p");
      await showing("bulk-export");
      expect(measured).toEqual([width]);
    }
  });

  it("跟著游標走，往右停在最窄；按下去的時候不拿走焦點", async () => {
    const { drag, pointer } = await open();
    await drag(750, 740);
    expect(sideWidthNow()).toBe("432px");
    await pointer("pointermove", 1100);
    expect(sideWidthNow()).toBe("380px");
    await pointer("pointerup", 1100);
    const typing = document.activeElement;
    await userEvent.click(divider());
    expect(document.activeElement).toBe(typing);
  });

  it("只按一下，或拖回原位：不算拖過", async () => {
    const { drag, pointer } = await open();
    await drag(750);
    await pointer("pointerup", 750);
    await drag(750, 700, 750);
    await pointer("pointerup", 750);
    expect(readSideWidth()).toBeNull();
    // 沒有按著時，經過它不會變寬。
    await pointer("pointermove", 600, { buttons: 0 });
    expect(sideWidthNow()).toBe("422px");
  });

  it("切到討論、重開 app 之後都是拖過的寬度", async () => {
    const { drag, pointer } = await open();
    await drag(750, 572);
    await pointer("pointerup", 572);
    expect(sideWidthNow()).toBe("600px");
    await select("t20b");
    await showing("bulk-export-plan");
    expect(sideWidthNow()).toBe("600px");
    expect(localStorage.getItem("speclink-herd.side-width")).toBe("600");
  });

  it("打開時用記住的寬度；視窗變窄時右欄先變窄，放大之後回到記住的", async () => {
    writeSideWidth(600);
    const { resize } = await open();
    expect(sideWidthNow()).toBe("600px");
    await resize(1116);
    expect(sideWidthNow()).toBe("550px");
    await resize(1115);
    expect(side()).toBeNull();
    await resize(1652);
    await showing("bulk-export");
    expect(sideWidthNow()).toBe("600px");
    expect(readSideWidth()).toBe(600);
  });

  it("儲存區寫不進去：這次照常，收起再打開還是拖過的寬度", async () => {
    const { drag, pointer } = await open();
    vi.spyOn(Object.getPrototypeOf(localStorage), "setItem").mockImplementation(() => {
      throw new Error("滿了");
    });
    await drag(750, 700);
    await pointer("pointerup", 700);
    await userEvent.click(screen.getByRole("button", { name: "收起 bulk-export 的詳情" }));
    await userEvent.click(screen.getByRole("button", { name: "打開 bulk-export 的詳情" }));
    await showing("bulk-export");
    expect(sideWidthNow()).toBe("472px");
  });

  it("連按兩下：回到預設，討論也是討論的預設", async () => {
    writeSideWidth(600);
    await open();
    await userEvent.dblClick(divider());
    expect(sideWidthNow()).toBe("422px");
    expect(readSideWidth()).toBeNull();
    await select("t20b");
    await showing("bulk-export-plan");
    expect(sideWidthNow()).toBe("400px");
  });

  it("拖到一半按 Esc：回到開始拖時的寬度，終端機沒有收到這個鍵，也沒有重新排版", async () => {
    const { app, terminals, drag, pointer, resizes } = await open();
    const [sent, area] = [resizes(), terminals.region("t17p").querySelector("textarea")!];
    const escape = () => act(async () => void fireEvent.keyDown(area, { key: "Escape", code: "Escape", keyCode: 27 }));
    await drag(750, 600);
    await escape();
    expect(sideWidthNow()).toBe("422px");
    // 還沒放開滑鼠：再動、按著 Esc 不放、放開都不算。
    await pointer("pointermove", 500);
    await escape();
    await pointer("pointerup", 500);
    expect(sideWidthNow()).toBe("422px");
    expect(readSideWidth()).toBeNull();
    expect(resizes()).toBe(sent);
    expect(app.calls("terminal_input")).toEqual([]);
    // 放開之後，Esc 又是終端機的。
    await escape();
    expect(app.calls("terminal_input")).not.toEqual([]);
  });

  it.each(["pointercancel", "lostpointercapture"])("拖動被系統中斷（%s）：回到開始拖時的寬度，不記住", async (interrupted) => {
    const { drag, pointer } = await open();
    await drag(750, 600);
    await pointer(interrupted, 600);
    expect(sideWidthNow()).toBe("422px");
    expect(readSideWidth()).toBeNull();
  });

  it.each([
    ["右鍵", { button: 2, buttons: 2 }],
    ["Control＋點，在 macOS 是右鍵", { ctrlKey: true }],
  ])("%s：不開始拖", async (_, how) => {
    const { pointer } = await open();
    await pointer("pointerdown", 750, how);
    await pointer("pointermove", 600);
    expect(sideWidthNow()).toBe("422px");
  });

  it("放開的時候沒有通知：指標再經過時已經沒有按著，回到開始拖時的寬度", async () => {
    const { drag, pointer, screensWidth } = await open();
    const before = screensWidth();
    await drag(750, 600);
    await pointer("pointermove", 500, { buttons: 0 });
    expect([sideWidthNow(), screensWidth(), readSideWidth()]).toEqual(["422px", before, null]);
    await pointer("pointermove", 400);
    expect(sideWidthNow()).toBe("422px");
  });

  it("拖到一半第二指碰到畫面：只跟著第一指", async () => {
    const { drag, pointer } = await open();
    await drag(750, 700);
    for (const type of ["pointerdown", "pointermove", "pointerup"]) await pointer(type, 100, { pointerId: 2 });
    expect([sideWidthNow(), readSideWidth()]).toEqual(["472px", null]);
    await pointer("pointermove", 650);
    await pointer("pointerup", 650);
    expect([sideWidthNow(), readSideWidth()]).toEqual(["522px", 522]);
  });

  it("拖到一半 agent 結束、右欄不見了：終端機填滿整個主區", async () => {
    const { drag, setRows, screensWidth } = await open();
    await drag(750, 600);
    await setRows([{ ...t17p, agent: "terminal", work: work() }]);
    expect(side()).toBeNull();
    expect(screensWidth()).toBe(AREA - 18);
  });

  it("只用鍵盤：← 與 → 一次 16px，Home 與 End 是最窄與最寬，Enter 回到預設", async () => {
    const { app, resizes, layOut } = await open();
    act(() => divider().focus());
    expect(divider().tabIndex).toBe(0);
    const sent = resizes();
    await userEvent.keyboard("{ArrowLeft}{ArrowLeft}{ArrowLeft}");
    await layOut();
    expect(resizes()).toBe(sent + 1);
    expect([sideWidthNow(), values()[0]]).toEqual(["470px", 470]);
    expect(divider().getAttribute("aria-valuetext")).toBe("470 px");
    await userEvent.keyboard("{ArrowRight}");
    expect(sideWidthNow()).toBe("454px");
    await userEvent.keyboard("{End}{ArrowLeft}");
    expect([sideWidthNow(), readSideWidth()]).toEqual(["606px", 606]);
    await userEvent.keyboard("{Home}{ArrowRight}");
    expect([sideWidthNow(), readSideWidth()]).toEqual(["380px", 380]);
    await userEvent.keyboard("{Enter}");
    expect([sideWidthNow(), readSideWidth()]).toEqual(["422px", null]);
    expect(document.activeElement).toBe(divider());
    await app.expectAccessible();
  });

  it("「查規格和手冊」用同一個寬度", async () => {
    writeSideWidth(500);
    await open();
    await userEvent.click(inSide().getByRole("button", { name: "查規格和手冊" }));
    expect(sideWidthNow()).toBe("500px");
    expect(divider()).toBeTruthy();
  });
});
