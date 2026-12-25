import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Project, Row } from "../herdState";
import { fakeTerminals, listed, main, openCard } from "./fakeTerminals";
import { answering, group, herdState, NEEDS_CONFIRM, openApp, openMenu, project, row, rowsIn } from "./openApp";

const only = (extra: Partial<Row>, more: Partial<Project> = {}) =>
  herdState({ projects: [project("acme-web", [row(extra)], more)] });
const column = async () => within(await group("acme-web"));
const press = async (name: string) => userEvent.click((await column()).getByRole("button", { name }));

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("從左欄關閉", () => {
  it("做完的：按一次就關閉，並可以重新打開", async () => {
    const app = openApp(only({ address: "t18k", state: "done" }), { ...answering(), reopen_agent: () => "t19m" });
    await press("關閉 t18k");
    expect(app.calls("close_agents")).toEqual([
      { terminals: [{ address: "t18k", seenState: "done" }], confirmed: false },
    ]);
    await app.send(herdState({ projects: [project("acme-web", [], { reopens: true })] }));
    expect(rowsIn(await group("acme-web"))).toHaveLength(0);
    expect(await screen.findByText("已關閉 t18k")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "重新打開" }));
    expect(app.calls("reopen_agent")).toEqual([{ project: "/work/acme-web", display: expect.anything() }]);
    await waitFor(() => expect(screen.queryByText("已關閉 t18k")).toBeNull());
  });

  it("按鈕疊在圓點的位置：滑鼠移到列上才出現，圓點同時隱藏；名稱、編號與正在做的事不受影響", async () => {
    const app = openApp(only({}));
    const [item] = rowsIn(await group("acme-web"));
    const close = (await column()).getByRole("button", { name: "關閉 t17p" });
    // 是列的兄弟，不在列的按鈕裡面。
    expect(item.contains(close)).toBe(false);
    expect(close.parentElement).toBe(item.parentElement);
    for (const one of ["opacity-0", "group-hover:opacity-100", "focus-visible:opacity-100"]) {
      expect(close.classList).toContain(one);
    }
    const place = item.querySelector(".rounded-full")!.parentElement!;
    expect(place.classList).toContain("group-hover:invisible");
    // 圓點自己是行內元素，外層要是 flex 才有大小。
    expect(place.classList).toContain("flex");
    for (const text of ["修正登入頁的錯字", "t17p", "測試都通過了"]) {
      expect(within(item).getByText(text).closest(".group-hover\\:invisible")).toBeNull();
    }
    await app.expectAccessible();
  });

  it("一行的終端機：按鈕垂直置中；正在執行程式的照樣要再按一次", async () => {
    const terminal: Partial<Row> = { agent: "terminal", program: "node", state: null, step: { kind: "text", text: "node" } };
    const app = openApp(only(terminal), answering(NEEDS_CONFIRM));
    // 一列高 28px：24px 的按鈕離上緣 2px，20px 的「關閉？」離上緣 4px。
    expect((await column()).getByRole("button", { name: "關閉 t17p" }).style.top).toBe("2px");
    await press("關閉 t17p");
    expect((await column()).getByRole("button", { name: "關閉？" }).style.top).toBe("4px");
    await app.expectAccessible();
    await press("關閉？");
    expect(app.calls("close_agents").map(({ confirmed }) => confirmed)).toEqual([false, true]);
  });

  it("有小箭頭的列：小箭頭排在關閉按鈕前面，「關閉？」出現時隱藏", async () => {
    openApp(
      herdState({ projects: [project("acme-web", [row(), row({ address: "t18k", parent: "t17p", depth: 1 })])] }),
      answering(NEEDS_CONFIRM),
    );
    const arrow = (await column()).getByRole("button", { name: "收起 t17p 開的終端機" });
    const close = (await column()).getByRole("button", { name: "關閉 t17p" });
    expect(arrow.nextElementSibling).toBe(close);
    expect(arrow.closest(".group")!.querySelector("[data-close=asking]")).toBeNull();
    // 三個都對齊第一行：中線離上緣 16px。
    expect([close.style.top, arrow.style.top]).toEqual(["4px", "7px"]);
    // 關閉按鈕從右緣 2px 到 26px，小箭頭在它的左邊。
    expect([close.className, arrow.className]).toEqual([expect.stringContaining("right-0.5"), expect.stringContaining("right-[26px]")]);
    await press("關閉 t17p");
    // 小箭頭在同一個 `group` 裡找得到「關閉？」時才隱藏。
    const asking = (await column()).getByRole("button", { name: "關閉？" });
    expect(arrow.classList).toContain("group-has-data-[close=asking]:invisible");
    expect(arrow.closest(".group")!.querySelector("[data-close=asking]")).toBe(asking);
  });

  it("正在工作的：第一次變成「關閉？」，3 秒沒有再按就恢復", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const app = openApp(only({}), answering(NEEDS_CONFIRM));
    await press("關閉 t17p");
    const asking = (await column()).getByRole("button", { name: "關閉？" });
    // 變成「關閉？」之後，滑鼠移開也看得到。
    expect(asking.classList).not.toContain("opacity-0");
    await app.expectAccessible();
    await act(() => vi.advanceTimersByTimeAsync(3000));
    expect((await column()).getByRole("button", { name: "關閉 t17p" })).toBeTruthy();
    expect(app.calls("close_agents")).toHaveLength(1);
  });

  it("3 秒內再按一次才關閉", async () => {
    const app = openApp(only({}), answering(NEEDS_CONFIRM));
    await press("關閉 t17p");
    await press("關閉？");
    expect(app.calls("close_agents").map(({ confirmed }) => confirmed)).toEqual([false, true]);
  });

  it("連按兩下只算一次：第二下不會變成確認", async () => {
    const app = openApp(only({}), answering(NEEDS_CONFIRM));
    await userEvent.dblClick((await column()).getByRole("button", { name: "關閉 t17p" }));
    expect((await column()).getByRole("button", { name: "關閉？" })).toBeTruthy();
    expect(app.calls("close_agents")).toHaveLength(1);
  });

  it("會一起結束其他的：寫出幾個", async () => {
    const app = openApp(only({ state: "done", children: 2 }), answering({ outcome: "needsConfirm", children: 2 }));
    await press("關閉 t17p");
    expect((await column()).getByRole("button", { name: "關閉？" })).toBeTruthy();
    expect((await column()).getByText("會一起結束 2 個")).toBeTruthy();
    await app.expectAccessible();
  });

  it("按下時剛好又開始工作：也要再按一次", async () => {
    openApp(only({ state: "done" }), answering({ outcome: "changed" }));
    await press("關閉 t17p");
    expect((await column()).getByRole("button", { name: "關閉？" })).toBeTruthy();
  });

  it("切換到別的列時取消", async () => {
    const terminals = fakeTerminals();
    openApp(listed([row(), row({ address: "t18k" })]), { ...terminals.commands, ...answering(NEEDS_CONFIRM) });
    await press("關閉 t17p");
    await userEvent.click(rowsIn(await group("acme-web"))[1]);
    expect((await column()).queryByRole("button", { name: "關閉？" })).toBeNull();
  });

  it("關不掉時說明原因，那一列還在", async () => {
    openApp(only({ state: "done" }), answering({ outcome: "failed", reason: "error.hcDisconnected" }));
    await press("關閉 t17p");
    expect(await screen.findByText("hc 中斷了連線")).toBeTruthy();
    expect((await column()).getByRole("button", { name: "關閉 t17p" })).toBeTruthy();
  });

  it.each([
    ["讀到", {}],
    ["還沒讀到", { list_agents: () => new Promise(() => {}) }],
  ])("Antigravity，agent 的清單%s：沒有「重新打開」，說明對話還在", async (_, list) => {
    openApp(only({ agent: "antigravity", state: "done" }), {
      ...answering({ outcome: "closed", reopens: false }),
      ...list,
    });
    await press("關閉 t17p");
    expect(await screen.findByText("已關閉 t17p")).toBeTruthy();
    expect(screen.getByText("對話仍保存在 Antigravity 裡。")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "重新打開" })).toBeNull();
  });
});

describe("從終端機卡關閉", () => {
  it("關掉正在看的：主區換成它的專案頁", async () => {
    const { app } = await openCard([row({ state: "done" })], answering());
    await userEvent.click(main().getByRole("button", { name: "關閉 t17p" }));
    expect(app.calls("close_agents")).toHaveLength(1);
    await app.send(herdState({ projects: [project("acme-web", [], { reopens: true })] }));
    expect(await main().findByRole("heading", { name: "acme-web" })).toBeTruthy();
    expect(main().queryByText("t17p 已經結束")).toBeNull();
  });

  it("正在工作的要再按一次；換到別的終端機時不會留著", async () => {
    const { app } = await openCard([row(), row({ address: "t18k" })], answering({ outcome: "needsConfirm", children: 2 }));
    await userEvent.click(main().getByRole("button", { name: "關閉 t17p" }));
    expect(main().getByRole("button", { name: "關閉？" })).toBeTruthy();
    expect(main().getByText("會一起結束 2 個")).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(rowsIn(await group("acme-web"))[1]);
    expect(main().queryByRole("button", { name: "關閉？" })).toBeNull();
    expect(main().getByRole("button", { name: "關閉 t18k" })).toBeTruthy();
  });
});

describe("一次關閉做完的 agent", () => {
  const five = [
    row({ address: "t1", state: "done", name: { kind: "text", text: "第一件" } }),
    row({ address: "t2", state: "done" }),
    row({ address: "t3", state: "done", seen: true }),
    row({ address: "t4", state: "blocked" }),
    row({ address: "t5", state: "idle" }),
    row({ address: "t6", state: "done", children: 1 }),
  ];
  const ask = async () => {
    await userEvent.click((await openMenu("acme-web")).getByRole("menuitem", { name: /關閉做完的 agent/ }));
    return within(await screen.findByRole("alertdialog", { name: "關閉做完的 agent？" }));
  };

  it("先列出會關閉哪幾個，確認後才關閉", async () => {
    const app = openApp(listed(five), answering());
    const dialog = await ask();
    expect(dialog.getAllByRole("listitem").map((item) => item.textContent)).toEqual([
      "第一件 t1",
      "修正登入頁的錯字 t2",
      "修正登入頁的錯字 t3",
    ]);
    expect(app.calls("close_agents")).toEqual([]);
    await app.expectAccessible();
    await userEvent.click(dialog.getByRole("button", { name: "關閉 3 個" }));
    expect(app.calls("close_agents")).toEqual([
      { terminals: ["t1", "t2", "t3"].map((address) => ({ address, seenState: "done" })), confirmed: false },
    ]);
    expect(await screen.findByText("已關閉 3 個 agent")).toBeTruthy();
    expect(screen.getByRole("button", { name: "重新打開" })).toBeTruthy();
  });

  it("取消：什麼都沒有關閉", async () => {
    const app = openApp(listed(five));
    await userEvent.click((await ask()).getByRole("button", { name: "取消" }));
    expect(app.calls("close_agents")).toEqual([]);
  });

  it("確認時其中一個又開始工作：照看到的清單送出，說明有一個沒有關閉", async () => {
    const app = openApp(listed(five), {
      close_agents: () => [
        { address: "t1", outcome: "closed", reopens: true },
        { address: "t2", outcome: "changed" },
        { address: "t3", outcome: "closed", reopens: true },
      ],
    });
    const dialog = await ask();
    await app.send(listed(five.map((one) => (one.address === "t2" ? { ...one, state: "working" } : one))));
    expect(dialog.getAllByRole("listitem")).toHaveLength(3);
    await userEvent.click(dialog.getByRole("button", { name: "關閉 3 個" }));
    expect(app.calls("close_agents")[0].terminals).toContainEqual({ address: "t2", seenState: "done" });
    expect(await screen.findByText("已關閉 2 個 agent")).toBeTruthy();
    expect(screen.getByText("有 1 個又開始工作，沒有關閉。")).toBeTruthy();
  });

  it("全部都又開始工作：說明沒有關閉任何一個", async () => {
    openApp(listed(five), answering({ outcome: "changed" }));
    await userEvent.click((await ask()).getByRole("button", { name: "關閉 3 個" }));
    expect(await screen.findByText("沒有關閉任何 agent")).toBeTruthy();
    expect(screen.getByText("有 3 個又開始工作，沒有關閉。")).toBeTruthy();
  });

  it("沒有可以關閉的：選單沒有這一項", async () => {
    openApp(listed(five.slice(3)));
    expect((await openMenu("acme-web")).queryByText(/關閉做完的/)).toBeNull();
  });
});

describe("重新打開剛關掉的 agent", () => {
  it("專案選單有「重新打開剛關掉的」；開好之後選取它", async () => {
    const terminals = fakeTerminals();
    const app = openApp(herdState({ projects: [project("acme-web", [], { reopens: true })] }), {
      ...terminals.commands,
      reopen_agent: () => "t19m",
    });
    await userEvent.click((await openMenu("acme-web")).getByRole("menuitem", { name: "重新打開剛關掉的" }));
    expect(app.calls("reopen_agent")).toHaveLength(1);
    await app.send(listed([row({ address: "t19m" })]));
    await terminals.ready("t19m");
    await waitFor(() => expect(document.querySelector("[aria-current]")!.textContent).toContain("t19m"));
  });

  it("關閉時正在開別的：等它開好之後，提示上的「重新打開」仍然有用", async () => {
    const terminals = fakeTerminals();
    const app = openApp(listed([row({ state: "done" })]), {
      ...terminals.commands,
      ...answering(),
      start_agent: () => "t18k",
      reopen_agent: () => "t19m",
    });
    await userEvent.click(await screen.findByRole("button", { name: "在 acme-web 開新的 agent" }));
    await userEvent.click((await column()).getByRole("button", { name: "關閉 t17p" }));
    // 還在等 t18k：現在不能再開，提示要留著。
    await userEvent.click(await screen.findByRole("button", { name: "重新打開" }));
    expect(app.calls("reopen_agent")).toEqual([]);
    await app.send(listed([row({ address: "t18k" })]));
    await terminals.ready("t18k");
    await userEvent.click(screen.getByRole("button", { name: "重新打開" }));
    expect(app.calls("reopen_agent")).toHaveLength(1);
  });

  it("沒有可以重新打開的：選單沒有這一項", async () => {
    openApp(listed());
    expect((await openMenu("acme-web")).queryByText("重新打開剛關掉的")).toBeNull();
  });

  it("資料夾已經不在：說明原因", async () => {
    openApp(herdState({ projects: [project("acme-web", [], { reopens: true })] }), {
      reopen_agent: () => Promise.reject({ kind: "folderMissing" }),
    });
    await userEvent.click((await openMenu("acme-web")).getByRole("menuitem", { name: "重新打開剛關掉的" }));
    expect(await screen.findByText("找不到這個資料夾")).toBeTruthy();
  });
});
