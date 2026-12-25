import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { HerdState, Row } from "../herdState";
import { fakeTerminals, listed, main } from "./fakeTerminals";
import { agentList, answering, group, herdState, openApp, project, row, rowsIn, speclinkStatus } from "./openApp";

type Commands = Parameters<typeof openApp>[1];

/** 打開 app 並點專案名稱。沒有指定時規格在團隊的伺服器上：主區是 agent 的格子，沒有看板。 */
async function openPage(state: HerdState, commands: Commands = {}) {
  const terminals = fakeTerminals();
  const remote = () => speclinkStatus({ state: "remote" });
  const app = openApp(state, { ...terminals.commands, project_speclink: remote, ...commands });
  const { name } = state.projects[0];
  // 找不到資料夾的專案，名稱後面還有說明。
  await userEvent.click(within(await group(name)).getByRole("button", { name: new RegExp(`^${name}(?! 的選單)`) }));
  await main().findByRole("tablist", { name: "專案的頁面" });
  return { app, terminals };
}
const docs = (rows: Row[] = []) => herdState({ projects: [project("docs-site", rows)] });
const without = (extra = {}) => ({ project_speclink: () => speclinkStatus({ state: "none", ...extra } as never) });
const card = (address: string) => within(main().getByRole("group", { name: new RegExp(` ${address} `) }));
/** 名稱後面還有數量，或「還沒啟用」。 */
const tab = (name: string) => main().getByRole("tab", { name: new RegExp(`^${name}`) });
const tabs = () => main().queryAllByRole("tab").map((one) => one.textContent);
const button = (name: string | RegExp) => main().getByRole<HTMLButtonElement>("button", { name });
const setHidden = (hidden: boolean) => {
  vi.spyOn(document, "visibilityState", "get").mockReturnValue(hidden ? "hidden" : "visible");
  fireEvent(document, new Event("visibilitychange"));
};

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("專案頁列出每個 agent", () => {
  const three = [
    row({ name: { kind: "speclink", text: "bulk-export" }, step: { kind: "skill", skill: "speclink-apply" } }),
    row({ address: "t18k", agent: "codex", state: "blocked", waiting: "permission" }),
    row({ address: "t19m", agent: "terminal", program: "zsh", state: null, name: { kind: "text", text: "dev-server" } }),
  ];

  it("一格一個，名稱、編號、狀態與正在做的事和左欄相同，並有最後幾行", async () => {
    const lines = ["讀了 3 個檔案", "  測試通過"];
    const { app } = await openPage(listed(three), {
      read_cards: ({ addresses }) => (addresses as string[]).map((address) => ({ address, lines: address === "t19m" ? null : lines })),
    });
    const cards = main().getAllByRole("group");
    const left = rowsIn(await group("acme-web"));
    expect(cards).toHaveLength(3);
    // 左欄在正在做的事與狀態之間有一個「·」。
    const words = (text: string | null) => text!.split(/[\s·]+/).filter(Boolean).sort();
    cards.forEach((one, index) => {
      const named = one.getAttribute("aria-labelledby")!.split(" ").map((id) => document.getElementById(id)!.textContent);
      expect(words(named.join(" "))).toEqual(words(left[index].textContent));
    });
    expect(card("t17p").getByText("bulk-export").classList).toContain("font-mono");
    expect(card("t17p").getByText("測試通過").textContent).toBe("  測試通過");
    // 左欄平常只有圓點，這裡仍然寫出狀態文字。
    expect(card("t17p").getByText("工作中").classList).not.toContain("sr-only");
    expect(card("t19m").getByText("讀不到它的畫面")).toBeTruthy();
    expect(app.calls("read_cards")[0]).toEqual({ addresses: ["t17p", "t18k", "t19m"] });
    expect(document.querySelector("[aria-current]")!.textContent).toContain("acme-web");
    await app.expectAccessible();
  });

  // 規格是 3 秒內要看到新的輸出，留一點時間給讀取。
  it("每 2.5 秒重讀一次；視窗看不到時停止，回來時立刻重讀；離開專案頁後不再讀", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    let count = 0;
    const { app } = await openPage(listed(), {
      read_cards: () => [{ address: "t17p", lines: [`第 ${++count} 次`] }],
    });
    expect(await main().findByText("第 1 次")).toBeTruthy();
    await act(() => vi.advanceTimersByTimeAsync(2500));
    expect(main().getByText("第 2 次")).toBeTruthy();

    act(() => setHidden(true));
    await act(() => vi.advanceTimersByTimeAsync(9000));
    expect(app.calls("read_cards")).toHaveLength(2);
    await act(async () => setHidden(false));
    expect(main().getByText("第 3 次")).toBeTruthy();

    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await act(() => vi.advanceTimersByTimeAsync(9000));
    expect(app.calls("read_cards")).toHaveLength(3);
  });

  it("上一次還沒讀完就不再送一次", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app } = await openPage(listed(), { read_cards: () => new Promise(() => {}) });
    await act(() => vi.advanceTimersByTimeAsync(9000));
    expect(app.calls("read_cards")).toHaveLength(1);
    expect(card("t17p").getByText("讀取中…")).toBeTruthy();
  });

  it("點一格進入它的終端機", async () => {
    const { terminals } = await openPage(listed(three));
    await userEvent.click(card("t18k").getByRole("button", { name: / t18k / }));
    await terminals.ready("t18k");
    expect(rowsIn(await group("acme-web"))[1].getAttribute("aria-current")).toBe("page");
  });

  it("整格都可以按，焦點框畫在裡面，不會被卡片裁掉", async () => {
    await openPage(listed(three));
    const enter = card("t19m").getByRole("button", { name: / t19m / });
    expect(enter.className.split(" ")).toEqual(expect.arrayContaining(["after:absolute", "after:inset-0", "focus-visible:after:ring-inset"]));
    // 撐滿的是卡片：同一排有比較高的一格時，下面多出來的地方也按得到。
    const cell = enter.closest(".relative")!;
    expect(cell.className).toContain("rounded-xl");
    expect(cell.className).toContain("hover:border-foreground/20");
    // 關閉與傳話疊在它上面。
    for (const one of [card("t17p").getByRole("button", { name: "關閉 t17p" }), card("t17p").getByRole("textbox")]) {
      expect(one.closest(".z-10")).not.toBeNull();
    }
  });

  it("可以從格子關閉；正在工作的要再按一次，仍停在專案頁", async () => {
    const { app } = await openPage(listed(), answering({ outcome: "needsConfirm", children: 2 }));
    await userEvent.click(card("t17p").getByRole("button", { name: "關閉 t17p" }));
    expect(card("t17p").getByText("會一起結束 2 個")).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(card("t17p").getByRole("button", { name: "關閉？" }));
    expect(app.calls("close_agents").map(({ confirmed }) => confirmed)).toEqual([false, true]);
    expect(tab("Agent")).toBeTruthy();
    expect(await screen.findByText("已關閉 t17p")).toBeTruthy();
  });

  it("沒有任何 agent：說明，並有按鈕開預設的", async () => {
    const { app } = await openPage(listed([]), { start_agent: () => "t18k" });
    expect(main().getByRole("heading", { name: "還沒有 agent" })).toBeTruthy();
    await app.expectAccessible();
    const empty = within(main().getByRole("tabpanel", { name: /^Agent/ }));
    await userEvent.click(await empty.findByRole("button", { name: "開 Claude Code" }));
    expect(app.calls("start_agent")).toEqual([{ start: { project: "/work/acme-web", display: expect.anything() } }]);
    expect(app.calls("read_cards")).toEqual([]);
  });

  it("移出清單後離開它的專案頁", async () => {
    const { app } = await openPage(herdState({ projects: [project("acme-web"), project("acme-api")] }));
    await app.send(herdState({ projects: [project("acme-api")] }));
    expect(main().getByRole("heading", { name: "從左欄選一個 agent" })).toBeTruthy();
  });
});

describe("不進入終端機就傳一句話", () => {
  const input = (address: string) => card(address).getByRole<HTMLInputElement>("textbox", { name: `傳給 ${address}` });

  it("送出後交給 agent，輸入框清空，主區仍停在專案頁", async () => {
    let answer = (_: unknown) => {};
    const { app } = await openPage(listed([row({ address: "t18k", state: "done" })]), {
      send_text: () => new Promise((resolve) => (answer = resolve)),
    });
    await userEvent.type(input("t18k"), "補上空資料的測試{Enter}");
    expect(app.calls("send_text")).toEqual([{ address: "t18k", text: "補上空資料的測試" }]);
    // hc 會等使用者打完草稿，最久一分鐘。
    expect(card("t18k").getByRole<HTMLButtonElement>("button", { name: "送出中" }).disabled).toBe(true);
    expect([input("t18k").disabled, input("t18k").value]).toEqual([true, "補上空資料的測試"]);
    await app.expectAccessible();
    await act(async () => answer(null));
    expect([input("t18k").disabled, input("t18k").value]).toEqual([false, ""]);
    expect(tab("Agent")).toBeTruthy();
    expect(app.calls("terminal_open")).toEqual([]);
  });

  it("agent 在等使用者回答：不能輸入，說明要進入終端機回答", async () => {
    const { app } = await openPage(listed([row({ address: "t18k", state: "blocked", waiting: "question" })]));
    expect(input("t18k").disabled).toBe(true);
    const note = document.getElementById(input("t18k").getAttribute("aria-describedby")!)!;
    expect(note.textContent).toBe("t18k 在等你回答，請進入終端機回答。");
    await app.expectAccessible();
  });

  it("送出的瞬間開始等使用者：沒有送進去，保留文字並說明，不再試一次", async () => {
    const { app } = await openPage(listed([row({ address: "t18k", state: "done" })]), {
      send_text: () => Promise.reject({ kind: "blocked" }),
    });
    await userEvent.type(input("t18k"), "補上空資料的測試{Enter}");
    expect(input("t18k").value).toBe("補上空資料的測試");
    expect(card("t18k").getByRole("alert").textContent).toBe("t18k 在等你回答，請進入終端機回答。");
    expect(app.calls("send_text")).toHaveLength(1);
  });

  it("送不出去：說明原因並保留文字；再打字時收起說明", async () => {
    await openPage(listed([row({ address: "t18k", state: "done" })]), {
      send_text: () => Promise.reject({ kind: "failed", reason: "error.hcDisconnected" }),
    });
    await userEvent.type(input("t18k"), "補測試{Enter}");
    expect(card("t18k").getByRole("alert").textContent).toBe("hc 中斷了連線");
    await userEvent.type(input("t18k"), "吧");
    expect(input("t18k").value).toBe("補測試吧");
    expect(card("t18k").queryByRole("alert")).toBeNull();
  });

  it("送出中離開專案頁：沒有送成功時通知；回來時文字與說明都在", async () => {
    let fail = (_: unknown) => {};
    const { app } = await openPage(listed([row({ address: "t18k", state: "done" })]), {
      send_text: () => new Promise((_, reject) => (fail = reject)),
    });
    const back = async () => userEvent.click(within(await group("acme-web")).getByRole("button", { name: "acme-web" }));
    await userEvent.type(input("t18k"), "補測試{Enter}");
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await back();
    // 還在送：不能再送一次。
    expect([input("t18k").disabled, input("t18k").value]).toEqual([true, "補測試"]);
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await act(async () => fail({ kind: "blocked" }));
    expect(await screen.findByText("t18k 沒有收到你傳的話")).toBeTruthy();
    expect(screen.getByText("t18k 在等你回答，請進入終端機回答。")).toBeTruthy();
    await back();
    expect([input("t18k").disabled, input("t18k").value]).toEqual([false, "補測試"]);
    expect(card("t18k").getByRole("alert").textContent).toBe("t18k 在等你回答，請進入終端機回答。");
    expect(app.calls("send_text")).toHaveLength(1);
  });

  it("沒有內容時不能送出；一般終端機沒有輸入框", async () => {
    const { app } = await openPage(listed([row(), row({ address: "t19m", agent: "terminal", state: null })]));
    expect(card("t17p").getByRole<HTMLButtonElement>("button", { name: "送出" }).disabled).toBe(true);
    await userEvent.type(input("t17p"), "  {Enter}");
    expect(app.calls("send_text")).toEqual([]);
    expect(card("t19m").queryByRole("textbox")).toBeNull();
  });
});

describe("沒有 Speclink 的專案可以先只開 agent", () => {
  it("第一次停在「Speclink」；選「先不用，只開 agent」後停在「Agent」，從右上角開一個，仍可以回來", async () => {
    const two = [row(), row({ address: "t19m", agent: "terminal", state: null })];
    const { app } = await openPage(docs(two), { ...without(), start_agent: () => "t18k" });
    await waitFor(() => expect(tab("Speclink").getAttribute("aria-selected")).toBe("true"));
    expect(tabs()).toEqual(["Agent2", "Speclink還沒啟用"]);
    expect(tab("Speclink").querySelector(".lucide-sparkles")).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(button("先不用，只開 agent"));
    expect(app.calls("speclink_later")).toEqual([{ project: "/work/docs-site" }]);
    expect(tab("Agent").getAttribute("aria-selected")).toBe("true");
    expect(card("t17p")).toBeTruthy();
    await userEvent.click(button("開 Claude Code"));
    expect(app.calls("start_agent")).toHaveLength(1);
    await userEvent.click(tab("Speclink"));
    expect(button("啟用")).toBeTruthy();
    expect(main().queryByRole("button", { name: /^先不用/ })).toBeNull();
    expect(app.calls("enable_speclink")).toEqual([]);
  });

  it("沒有 agent 時「Agent」寫 0；還在讀取、不知道有幾個時不寫", async () => {
    const { app } = await openPage({ ...docs(), reading: true }, without());
    await waitFor(() => expect(tabs()).toEqual(["Agent", "Speclink還沒啟用"]));
    await app.send(docs());
    expect(tabs()).toEqual(["Agent0", "Speclink還沒啟用"]);
  });

  it("以前選過「先不用」：停在「Agent」，按「Speclink」仍然可以啟用", async () => {
    await openPage(docs([row()]), without({ later: true }));
    await waitFor(() => expect(tab("Agent").getAttribute("aria-selected")).toBe("true"));
    await userEvent.click(tab("Speclink"));
    expect(button("啟用").disabled).toBe(false);
  });

  it("切到「Agent」之後再點一次專案：留在「Agent」", async () => {
    const { app } = await openPage(docs([row()]), without());
    await waitFor(() => expect(tab("Speclink").getAttribute("aria-selected")).toBe("true"));
    await userEvent.click(tab("Agent"));
    const before = app.calls("project_speclink").length;
    await userEvent.click(within(await group("docs-site")).getByRole("button", { name: "docs-site" }));
    await waitFor(() => expect(app.calls("project_speclink")).toHaveLength(before + 1));
    expect(tab("Agent").getAttribute("aria-selected")).toBe("true");
  });

  it("規格在團隊的伺服器上：沒有這一頁，說明還不能顯示看板，agent 照常列出", async () => {
    const { app } = await openPage(docs([row()]));
    expect(await main().findByText("這個專案的規格在團隊的伺服器上")).toBeTruthy();
    // 用不到的事不問：要執行登入 shell，可能要等好幾秒。
    expect(app.calls("speclink_command")).toEqual([]);
    expect(card("t17p")).toBeTruthy();
    expect(tabs()).toEqual(["Agent1"]);
    expect(app.calls("read_board")).toEqual([]);
    await app.expectAccessible();
  });

  it("設定檔讀不懂：說明原因，agent 照常列出", async () => {
    const broken = { state: "broken", reason: "schema: missing" };
    const { app } = await openPage(docs([row()]), { project_speclink: () => speclinkStatus(broken as never) });
    expect(await main().findByText("讀不懂這個專案的 Speclink 設定")).toBeTruthy();
    expect(main().getByText("schema: missing")).toBeTruthy();
    expect(card("t17p")).toBeTruthy();
    expect(tabs()).toEqual(["Agent1"]);
    await app.expectAccessible();
  });

  it("資料夾不見了：不去看它有沒有 Speclink", async () => {
    const { app } = await openPage(herdState({ projects: [project("docs-site", [], { missing: true })] }));
    expect(app.calls("project_speclink")).toEqual([]);
    expect(tabs()).toEqual(["Agent0"]);
  });
});

describe("在專案裡啟用 Speclink", () => {
  const check = (name: string) => main().getByRole("checkbox", { name });
  const checked = () => main().getAllByRole("checkbox", { checked: true }).map((one) => one.getAttribute("aria-label"));
  /** 寫出會建立什麼的那一行。 */
  const creates = () => main().getByText((_, one) => one!.tagName === "P" && one!.textContent!.includes(".speclink.yaml")).textContent;
  const enable = async () => {
    await waitFor(() => expect(button("啟用").disabled).toBe(false));
    await userEvent.click(button("啟用"));
  };

  it("先寫出會建立什麼；預設勾選已安裝而且支援的，改勾選時跟著變", async () => {
    await openPage(docs(), { ...without(), list_agents: () => agentList({ codex: { installed: false } }) });
    await waitFor(() => expect(checked()).toEqual(["Claude Code", "Pi"]));
    expect(main().getByRole("heading", { name: "docs-site 還沒有用 Speclink" })).toBeTruthy();
    const files = "會建立 speclink/、.speclink.yaml，並在 .gitignore 加一行";
    expect(creates()).toBe(`${files}，再裝上 Claude Code、Pi 的技能。`);
    // 沒有安裝的也可以勾，名稱後面寫出來。
    const labels = within(main().getByRole("group", { name: "技能要裝給哪些 agent" }));
    expect(labels.getAllByText("沒有安裝").map((one) => one.closest("label")!.textContent)).toEqual(["Codex沒有安裝"]);
    await userEvent.click(check("Pi"));
    await userEvent.click(check("Codex"));
    expect(creates()).toBe(`${files}，再裝上 Claude Code、Codex 的技能。`);
    await userEvent.click(check("Claude Code"));
    await userEvent.click(check("Codex"));
    expect(creates()).toBe(`${files}。`);
    expect(button("啟用").disabled).toBe(true);
  });

  it("啟用並開始討論：先寫入，再問從哪裡開始，用預設的 agent 執行討論的技能", async () => {
    const { app, terminals } = await openPage(docs(), { ...without(), start_agent: () => "t18k" });
    await waitFor(() => expect(checked()).toHaveLength(3));
    await userEvent.click(check("Codex"));
    await userEvent.click(check("Pi"));
    await enable();
    expect(app.calls("enable_speclink")).toEqual([{ project: "/work/docs-site", tools: ["claude"] }]);
    expect(await main().findByRole("heading", { name: "已經啟用，從哪裡開始？" })).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(button(/^開一個討論/));
    expect(app.calls("start_agent")).toEqual([
      { start: { project: "/work/docs-site", agent: "claude", prompt: "/speclink-discuss", display: expect.anything() } },
    ]);
    await app.send(docs([row({ address: "t18k" })]));
    await terminals.ready("t18k");
  });

  it.each(["寫入完成後", "還在寫入時"])("%s切到「Agent」再切回來：仍然問從哪裡開始", async (when) => {
    let written = (_: null) => {};
    const { app } = await openPage(docs([row()]), {
      ...without(),
      enable_speclink: () => (when === "寫入完成後" ? null : new Promise((done) => (written = done))),
    });
    await waitFor(() => expect(checked()).toHaveLength(3));
    await enable();
    await userEvent.click(tab("Agent"));
    expect(card("t17p")).toBeTruthy();
    expect(main().queryByRole("tabpanel", { name: /^Speclink/ })).toBeNull();
    await app.expectAccessible();
    await act(async () => written(null));
    await userEvent.click(tab("Speclink"));
    expect(main().getByRole("heading", { name: "已經啟用，從哪裡開始？" })).toBeTruthy();
    expect(main().queryByRole("button", { name: "啟用" })).toBeNull();
    expect(app.calls("enable_speclink")).toHaveLength(1);
  });

  it("正在開別的 agent 時還不能選從哪裡開始，等它開好", async () => {
    const { app } = await openPage(docs(), { ...without(), start_agent: () => "t18k" });
    await waitFor(() => expect(checked()).toHaveLength(3));
    await enable();
    await main().findByRole("heading", { name: "已經啟用，從哪裡開始？" });
    await userEvent.click(within(await group("docs-site")).getByRole("button", { name: "在 docs-site 開新的 agent" }));
    expect(button(/^開一個討論/).disabled).toBe(true);
    await userEvent.click(button(/^開一個討論/));
    expect(app.calls("start_agent")).toHaveLength(1);
    expect(main().getByRole("heading", { name: "已經啟用，從哪裡開始？" })).toBeTruthy();
  });

  it("從現有的程式寫出規格；預設的 agent 沒有技能時，用第一個已勾選的", async () => {
    const { app } = await openPage(docs(), {
      ...without(),
      list_agents: () => agentList({ claude: { installed: false } }, { default: "antigravity" }),
      start_agent: () => "t18k",
    });
    await waitFor(() => expect(checked()).toEqual(["Codex", "Pi"]));
    await enable();
    await userEvent.click(await main().findByRole("button", { name: /^請 agent 從現有的程式寫出規格/ }));
    expect(app.calls("start_agent")).toEqual([
      { start: { project: "/work/docs-site", agent: "codex", prompt: "$speclink-baseline", display: expect.anything() } },
    ]);
  });

  it("之後再說：換成看板", async () => {
    let state = "none";
    await openPage(docs([row()]), {
      project_speclink: () => speclinkStatus({ state } as never),
      enable_speclink: () => void (state = "ready"),
    });
    await waitFor(() => expect(tab("Speclink")).toBeTruthy());
    await enable();
    await userEvent.click(await main().findByRole("button", { name: "之後再說" }));
    expect(await main().findByRole("heading", { name: "提案中" })).toBeTruthy();
    expect(main().queryByRole("tab", { name: /^Speclink/ })).toBeNull();
    expect(button("專案設定")).toBeTruthy();
  });

  it("還沒安裝 speclink 指令：說明並提供安裝指令，重新檢查找到之前不能啟用", async () => {
    let command = false;
    const { app } = await openPage(docs(), { ...without(), speclink_command: () => command });
    expect(await main().findByText("找不到 speclink 指令")).toBeTruthy();
    expect(main().getByText("npm i -g @speclink/cli")).toBeTruthy();
    expect(button("複製安裝指令")).toBeTruthy();
    expect(button("啟用").disabled).toBe(true);
    await app.expectAccessible();
    command = true;
    await userEvent.click(button("重新檢查"));
    expect(app.calls("speclink_command")).toEqual([{ recheck: false }, { recheck: true }]);
    await waitFor(() => expect(main().queryByText("找不到 speclink 指令")).toBeNull());
    expect(button("啟用").disabled).toBe(false);
  });

  it("重新檢查時專案已經有 Speclink 了：直接換成看板", async () => {
    let state = "none";
    await openPage(docs(), {
      project_speclink: () => speclinkStatus({ state } as never),
      speclink_command: ({ recheck }) => recheck,
    });
    expect(await main().findByText("找不到 speclink 指令")).toBeTruthy();
    state = "ready";
    await userEvent.click(button("重新檢查"));
    expect(await main().findByRole("heading", { name: "提案中" })).toBeTruthy();
  });

  it("還在找 speclink 指令：先看得到 agent 與這一頁，找到之後才能啟用", async () => {
    let found = (_: boolean) => {};
    await openPage(docs([row()]), { ...without(), speclink_command: () => new Promise((done) => (found = done)) });
    await waitFor(() => expect(tab("Speclink").getAttribute("aria-selected")).toBe("true"));
    expect(main().queryByText("找不到 speclink 指令")).toBeNull();
    expect(button("啟用").disabled).toBe(true);
    await userEvent.click(tab("Agent"));
    expect(card("t17p")).toBeTruthy();
    await userEvent.click(tab("Speclink"));
    await act(async () => found(true));
    expect(button("啟用").disabled).toBe(false);
  });

  it("啟用失敗：顯示原因，可以再試一次，仍有「Agent」", async () => {
    let fail = true;
    const { app } = await openPage(docs(), {
      ...without(),
      enable_speclink: () => (fail ? Promise.reject("Permission denied (os error 13)") : null),
    });
    await waitFor(() => expect(checked()).toHaveLength(3));
    await enable();
    const alert = await main().findByRole("alert");
    expect(alert.textContent).toContain("沒有啟用");
    expect(alert.textContent).toContain("Permission denied (os error 13)");
    expect(tab("Agent")).toBeTruthy();
    await app.expectAccessible();
    fail = false;
    await enable();
    expect(await main().findByRole("heading", { name: "已經啟用，從哪裡開始？" })).toBeTruthy();
  });

  it("電腦上只有 Antigravity：說明還不能安裝技能，沒有把它列為可以勾選", async () => {
    const none = { installed: false };
    await openPage(docs(), {
      ...without(),
      list_agents: () => agentList({ claude: none, codex: none, pi: none }, { default: "antigravity" }),
    });
    expect(await main().findByText("Speclink 還不能替 Antigravity 安裝技能。")).toBeTruthy();
    expect(main().getAllByRole("checkbox").map((one) => one.getAttribute("aria-label"))).toEqual(["Claude Code", "Codex", "Pi"]);
    expect(main().queryAllByRole("checkbox", { checked: true })).toEqual([]);
    expect(button("啟用").disabled).toBe(true);
  });

  it.each([
    ["沿用", false, "沿用原有的 speclink/，建立 .speclink.yaml，"],
    ["舊的資料夾會改名", true, "把 openspec/ 改名為 speclink/，內容不變；建立 .speclink.yaml，"],
  ])("已經有規格資料夾：%s", async (_, renames, text) => {
    await openPage(docs(), { project_speclink: () => speclinkStatus({ state: "needsAdopt", renames } as never) });
    await waitFor(() => expect(checked()).toHaveLength(3));
    expect(creates()).toContain(text);
  });
});
