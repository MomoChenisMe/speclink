// 終端機旁邊的右欄：什麼時候出現、寬度不夠時、內容、最下面那一列，以及放大再縮回來。
// 一欄版面自己的內容見 packages/ui 的 detailColumn 與 qualityDoc 測試。
import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { HerdState } from "../herdState";
import { main } from "./fakeTerminals";
import { onMac } from "./onMac";
import { board, group, herdState, project, row, select, speclinkStatus, work } from "./openApp";
import { beside, docTab, goTo, inSide, isOn, NARROW, openBeside, showing, side, sideWidthNow, toggle, WIDE } from "./openBeside";
import { change, coded, COPY, flow, openProject, ready, ROOT, stamped, started, talk } from "./openBoard";

const TASKS = ["## 1. 佇列", "", "- [x] 1.1 建立佇列", "- [ ] 1.2 逐列寫出", "- [ ] [M] 1.3 匯出十萬筆看看"].join("\n");
const FILES = {
  "bulk-export/proposal.md": "## Why\n\n大量匯出會逾時。\n",
  "bulk-export/tasks.md": TASKS,
  "add-team-invites/proposal.md": "## Why\n\n團隊要能邀請新成員。\n",
  "add-team-invites/tasks.md": "## 1. 邀請\n\n- [ ] 1.1 寄出邀請信\n",
};
const applying = (name: string) => work({ change: name, skill: "speclink-apply" });
const t17p = row({ work: applying("bulk-export") });
const t18k = row({ address: "t18k", created: 2, work: applying("add-team-invites") });
const BOARD = board([started("bulk-export"), started("add-team-invites")]);

const DISCONNECTED: HerdState = { connection: { state: "notRunning", version: null }, projects: [], found: [], unlisted: [], notice: null, reading: false };

afterEach(() => vi.unstubAllGlobals());

describe("什麼時候出現", () => {
  it("標記了變更的 agent：終端機右邊是它的任務", async () => {
    const { app } = await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    expect(isOn("任務")).toBe(true);
    expect(await inSide().findByText("逐列寫出")).toBeTruthy();
    expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
    await app.expectAccessible();
  });

  it.each([
    ["一般終端機", row({ agent: "terminal", work: applying("bulk-export") }), {}],
    ["還沒標記的一般終端機", row({ agent: "terminal" }), {}],
    ["沒有 Speclink 的專案", t17p, { project_speclink: () => speclinkStatus({ state: "none" }) }],
    ["規格在伺服器上的專案", t17p, { project_speclink: () => speclinkStatus({ state: "remote" }) }],
    ["沒有 Speclink 的專案裡還沒標記的 agent", row(), { project_speclink: () => speclinkStatus({ state: "none" }) }],
    ["規格在伺服器上的專案裡還沒標記的 agent", row(), { project_speclink: () => speclinkStatus({ state: "remote" }) }],
  ])("%s：終端機用整個寬度，也沒有打開右欄的按鈕", async (_, one, commands) => {
    const { app } = await openBeside([one], BOARD, FILES, commands);
    expect(side()).toBeNull();
    expect(screen.queryByRole("button", { name: /^打開 ?(bulk-export|看板)/ })).toBeNull();
    expect(app.calls("change_document")).toEqual([]);
  });

  it("換標記：右欄換成新的那一個，終端機沒有重新打開", async () => {
    const { app, terminals, setRows } = await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    const screenBefore = terminals.region("t17p");
    await terminals.print("t17p", "正在寫匯出");
    screenBefore.querySelector("textarea")!.focus();

    await setRows([{ ...t17p, work: applying("add-team-invites") }]);
    await showing("add-team-invites");
    expect(await inSide().findByText("寄出邀請信")).toBeTruthy();
    await setRows([{ ...t17p, work: work() }]);
    await showing("看板");

    expect(terminals.region("t17p")).toBe(screenBefore);
    expect(document.activeElement).toBe(screenBefore.querySelector("textarea"));
    expect(terminals.text("t17p")).toBe("正在寫匯出");
    expect([terminals.opened.length, app.calls("terminal_close").length]).toEqual([1, 0]);
  });

  it("還沒標記的 agent：右邊是看板清單，不必按任何按鈕；開始做之後換成那一項，輸入沒有中斷", async () => {
    const { app, terminals, setRows } = await openBeside([row({ state: "idle" })], BOARD, FILES);
    await showing("看板");
    expect(inSide().getByRole("button", { name: "bulk-export" })).toBeTruthy();
    expect(side()!.querySelector("[data-work-bar]")).toBeNull();
    await app.expectAccessible();
    const input = terminals.region("t17p").querySelector("textarea")!;
    input.focus();
    await setRows([t17p]);
    await showing("bulk-export");
    expect(document.activeElement).toBe(input);
    expect(terminals.opened).toHaveLength(1);
  });

  it("換 agent：讀完之前先留著上一份，而且不能按", async () => {
    let answer = () => {};
    const { app } = await openBeside([t17p, t18k], BOARD, FILES, {
      change_document: ({ change, artifact }) => {
        const text = FILES[`${change}/${artifact}` as keyof typeof FILES] ?? null;
        return change === "bulk-export" ? text : new Promise((done) => (answer = chain(answer, () => done(text))));
      },
    });
    await showing("bulk-export");
    await select("t18k");
    await waitFor(() => expect(app.calls("change_document").some(({ change }) => change === "add-team-invites")).toBe(true));
    expect(beside()).toBe("bulk-export");
    expect(side()!.closest("[inert]")).not.toBeNull();
    answer();
    await showing("add-team-invites");
    expect(side()!.closest("[inert]")).toBeNull();
    expect(document.querySelectorAll("[data-side-detail]")).toHaveLength(1);
  });

  it("新的那一份讀很久：1 秒內仍然換過去", async () => {
    await openBeside([t17p, t18k], BOARD, FILES, {
      change_document: ({ change, artifact }) =>
        change === "bulk-export" ? (FILES[`${change}/${artifact}` as keyof typeof FILES] ?? null) : new Promise(() => {}),
    });
    await showing("bulk-export");
    await select("t18k");
    await showing("add-team-invites");
  });

  it("只讀正在看的那一個", async () => {
    const { app } = await openBeside([t17p, t18k], BOARD, FILES);
    await showing("bulk-export");
    expect(new Set(app.calls("change_document").map(({ change }) => change))).toEqual(new Set(["bulk-export"]));
  });

  it("標記的變更已經封存：說明它封存了，按「收起」後只剩終端機", async () => {
    const archived = [{ name: "bulk-export", datedName: "2026-12-24-bulk-export", date: "2026-12-24" }];
    const { app } = await openBeside([t17p], board([], { archivedChanges: archived } as never));
    await showing("bulk-export");
    expect(inSide().getByText("bulk-export 已經封存")).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(inSide().getByRole("button", { name: "收起" }));
    expect(side()).toBeNull();
    expect(toggle("打開", "bulk-export")).toBeTruthy();
  });

  it("標記的變更還沒建立：說明寫好提案之後才會有，建立之後自動出現", async () => {
    const { change } = await openBeside([t17p], board());
    await showing("bulk-export");
    expect(inSide().getByText("還沒有 bulk-export")).toBeTruthy();
    await change({ board: BOARD, files: FILES });
    expect(await inSide().findByText("逐列寫出")).toBeTruthy();
  });

  it("讀不到專案的規格：右欄寫出原因，終端機照常", async () => {
    const { app } = await openBeside([t17p], BOARD, FILES, { read_board: () => Promise.reject("error.noSpecs") });
    await showing("bulk-export");
    expect(await inSide().findByText("讀不到這個專案的規格")).toBeTruthy();
    expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
    expect(app.calls("terminal_close")).toEqual([]);
  });

  it("連線中斷時右欄留著", async () => {
    const { app } = await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    await app.send(DISCONNECTED);
    expect(beside()).toBe("bulk-export");
    expect(inSide().getByText("逐列寫出")).toBeTruthy();
  });
});

describe("放不下的時候", () => {
  it("視窗縮小：右欄收起，終端機沒有重新打開；放大後右欄回來", async () => {
    const { terminals, resize } = await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    const screenBefore = terminals.region("t17p");
    await resize(NARROW);
    expect(side()).toBeNull();
    expect(toggle("打開", "bulk-export")).toBeTruthy();
    await resize(WIDE);
    await showing("bulk-export");
    expect(terminals.region("t17p")).toBe(screenBefore);
    expect(terminals.opened).toHaveLength(1);
  });

  it("占主區的一部分，討論比變更窄；視窗變窄時跟著變窄，但終端機一直有 80 欄", async () => {
    const { setRows, resize } = await openBeside([t17p], BOARD, FILES, {}, 1652);
    await showing("bulk-export");
    expect(sideWidthNow()).toBe("440px");
    await resize(1172);
    expect(sideWidthNow()).toBe("422px");
    await setRows([row({ work: work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }) })]);
    await showing("bulk-export-plan");
    expect(sideWidthNow()).toBe("400px");
  });

  it.each([
    ["變更", work({ change: "bulk-export", skill: "speclink-apply" }), "bulk-export"],
    ["討論", work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }), "bulk-export-plan"],
  ])("%s：放得下 80 欄加上最窄的右欄才打開", async (_, doing, name) => {
    const { resize } = await openBeside([row({ work: doing })], BOARD, FILES, {}, 1116);
    await showing(name);
    expect(sideWidthNow()).toBe("380px");
    await resize(1115);
    expect(side()).toBeNull();
    expect(toggle("打開", name)).toBeTruthy();
  });

  it("很窄時按打開：詳情以整頁顯示，按「終端機」回來", async () => {
    const { terminals } = await openBeside([t17p], BOARD, FILES, {}, NARROW);
    await userEvent.click(toggle("打開", "bulk-export")!);
    await waitFor(() => expect(document.querySelector("[data-change-detail] h1")?.textContent).toBe("bulk-export"));
    expect(within(document.querySelector<HTMLElement>("[data-change-detail]")!).getByRole("tab", { name: /^任務/ }).getAttribute("aria-selected")).toBe("true");
    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    expect(terminals.region("t17p").closest("[hidden]")).toBeNull();
    expect(document.querySelector("[data-change-detail]")).toBeNull();
  });

  it.each([
    ["變更", "bulk-export", work({ change: "bulk-export", skill: "speclink-propose" }), "還沒有 bulk-export"],
    ["討論", "bulk-export-plan", work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }), "還沒有記錄"],
  ])("很窄時打開還沒寫好的%s：說明之後才會有，不說它刪除了", async (_, name, doing, why) => {
    const { app } = await openBeside([row({ work: doing })], board(), {}, {}, NARROW);
    await userEvent.click(toggle("打開", name)!);
    expect(await main().findByText(why)).toBeTruthy();
    expect(main().queryByText(/找不到/)).toBeNull();
    await app.expectAccessible();
    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
  });

  it("自己收起：換 agent 之後仍然收著，再打開才回來", async () => {
    await openBeside([t17p, t18k], BOARD, FILES);
    await showing("bulk-export");
    await userEvent.click(toggle("收起", "bulk-export")!);
    expect(side()).toBeNull();
    await select("t18k");
    expect(side()).toBeNull();
    await userEvent.click(toggle("打開", "add-team-invites")!);
    await showing("add-team-invites");
    await select("t17p");
    await showing("bulk-export");
  });
});

describe("看板清單放大成完整的看板", () => {
  const t21c = row({ address: "t21c", created: 3, state: "idle" });
  const press = async (name: string) => userEvent.click(screen.getByRole("button", { name }));
  const isBoard = () => waitFor(() => expect(document.querySelector('[data-column="proposed"]')).not.toBeNull());

  it("標題寫「看板」，右邊依序是查規格、放大與收起", async () => {
    await openBeside([t21c], BOARD, FILES);
    await showing("看板");
    const header = side()!.querySelector<HTMLElement>("[data-tauri-drag-region]")!;
    expect(within(header).getByRole("heading").textContent).toBe("看板");
    expect(within(header).getAllByRole("button").map((one) => one.getAttribute("aria-label"))).toEqual(["查規格和手冊", "放大", "收起"]);
  });

  it("放大：主區換成這個專案的四欄看板，即使「變更」頁停在路線圖；從左欄點回來時清單還在", async () => {
    await openBeside([t21c], BOARD, FILES);
    await userEvent.click(main().getByRole("button", { name: "返回看板" }));
    await userEvent.click(await main().findByRole("tab", { name: /路線圖/ }));
    await select("t21c");
    await showing("看板");
    await userEvent.click(inSide().getByRole("button", { name: "放大" }));
    await isBoard();
    expect(document.querySelector('[data-column="proposed"]')!.closest("[hidden]")).toBeNull();
    expect(side()).toBeNull();
    await waitFor(() => expect(document.activeElement?.textContent).toMatch(/^變更/));
    await select("t21c");
    await showing("看板");
  });

  it("沒有連線時按放大：留在終端機，並說明原因", async () => {
    const { app, terminals } = await openBeside([t21c], BOARD, FILES);
    await showing("看板");
    await app.send(DISCONNECTED);
    await userEvent.click(inSide().getByRole("button", { name: "放大" }));
    expect(await screen.findByText("現在沒有連線", { selector: "[data-sonner-toast] *" })).toBeTruthy();
    expect(terminals.region("t21c").closest("[hidden]")).toBeNull();
  });

  it("放不下時收起；按「打開看板」打開完整的看板", async () => {
    await openBeside([t21c], BOARD, FILES, {}, NARROW);
    expect(side()).toBeNull();
    await press("打開看板");
    await isBoard();
  });

  it("收起過右欄之後進入新的 agent：仍然收著，按「打開看板」才出現", async () => {
    await openBeside([t17p, t21c], BOARD, FILES);
    await showing("bulk-export");
    await userEvent.click(toggle("收起", "bulk-export")!);
    await select("t21c");
    expect(side()).toBeNull();
    await press("打開看板");
    await showing("看板");
    await userEvent.click(inSide().getByRole("button", { name: "收起" }));
    expect(side()).toBeNull();
    expect(screen.getByRole("button", { name: "打開看板" })).toBeTruthy();
  });

  it.each([
    [1116, "380px"],
    [1172, "422px"],
    [1652, "440px"],
  ])("主區寬 %i：和變更的詳情一樣寬，%s", async (width, wide) => {
    await openBeside([t21c], BOARD, FILES, {}, width);
    await showing("看板");
    expect(sideWidthNow()).toBe(wide);
  });
});

describe("右欄是貼齊主區右邊的面板", () => {
  it("沒有卡片的圓角與留白，左邊一條線；下面接著文件清單，標題列沒有底線", async () => {
    await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    const [panel, column] = [side()!, document.querySelector("[data-side-column]")!];
    expect(panel.className).not.toMatch(/rounded|shadow/);
    expect(panel.classList).toContain("border-l");
    expect(panel.classList).toContain("bg-card");
    expect(column.className).not.toMatch(/(^| )m[trblxy]?-/);
    expect(panel.firstElementChild!.className).not.toContain("border-b");
    expect(panel.firstElementChild!.classList).toContain("h-[46px]");
  });

  it("標題列右邊依序是查規格、更多、放大，都沒有外框", async () => {
    await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    const header = side()!.firstElementChild as HTMLElement;
    const buttons = within(header).getAllByRole("button").slice(1);
    expect(buttons.map((one) => one.getAttribute("aria-label"))).toEqual(["查規格和手冊", "更多動作", "放大"]);
    for (const one of buttons) expect(one.className).not.toMatch(/(^| )border( |$)/);
  });

  it("沒有連線時按放大：和看板清單一樣留在終端機，並說明原因", async () => {
    const { app, terminals } = await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    await app.send(DISCONNECTED);
    await userEvent.click(inSide().getByRole("button", { name: "放大" }));
    expect(await screen.findByText("現在沒有連線", { selector: "[data-sonner-toast] *" })).toBeTruthy();
    expect(terminals.region("t17p").closest("[hidden]")).toBeNull();
  });

  it("還沒有那個變更、下面沒有文件清單時，標題列有底線", async () => {
    await openBeside([t17p], board());
    await showing("bulk-export");
    expect(side()!.firstElementChild!.classList).toContain("border-b");
  });

  it("快捷鍵的提示只在終端機那一塊，不伸到右欄下面", async () => {
    onMac();
    await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    const hints = main().getByRole("list", { name: "快捷鍵" });
    const block = hints.parentElement!;
    expect(block.contains(main().getByRole("region", { name: "t17p 的畫面" }))).toBe(true);
    expect(block.contains(side())).toBe(false);
    expect(block.parentElement).toBe(document.querySelector("[data-terminal-area]"));
  });
});

describe("看到哪一份", () => {
  it("每個 agent 記住自己的", async () => {
    await openBeside([t17p, t18k], BOARD, FILES);
    await showing("bulk-export");
    await goTo("規格");
    expect(isOn("規格")).toBe(true);
    await select("t18k");
    await showing("add-team-invites");
    expect(isOn("任務")).toBe(true);
    await select("t17p");
    await showing("bulk-export");
    expect(isOn("規格")).toBe(true);
  });

  it("還沒有任務，或正在寫提案時先看提案", async () => {
    const proposing = row({ work: work({ change: "bulk-export", skill: "speclink-propose" }) });
    const { setRows } = await openBeside([proposing], BOARD, FILES);
    await showing("bulk-export");
    expect(isOn("提案")).toBe(true);
    await setRows([t17p]);
    expect(isOn("任務")).toBe(true);
    expect(docTab("提案")).toBeTruthy();
  });
});

describe("右上角的動作", () => {
  const choose = async (name: string) => {
    await userEvent.click(inSide().getByRole("button", { name: "更多動作" }));
    await userEvent.click(await screen.findByRole("menuitem", { name }));
    return within(await screen.findByRole("alertdialog"));
  };

  it("退回提案中：先確認，再送出；右欄留在這個變更", async () => {
    const reverted = board([change("bulk-export")]);
    const { app, backend } = await openBeside([t17p], BOARD, FILES, { revert_change: () => void (backend.board = reverted) });
    await showing("bulk-export");
    const dialog = await choose("退回提案中");
    expect(app.calls("revert_change")).toEqual([]);
    await userEvent.click(dialog.getByRole("button", { name: "退回" }));
    expect(app.calls("revert_change")).toEqual([{ project: ROOT, change: "bulk-export" }]);
    await waitFor(() => expect(inSide().getByText("提案中")).toBeTruthy());
  });

  it("刪除：先確認；刪掉之後說明還沒有它，終端機照常", async () => {
    const proposing = row({ work: work({ change: "bulk-export", skill: "speclink-propose" }) });
    const { app, backend } = await openBeside([proposing], board([change("bulk-export")]), FILES, {
      delete_change: () => void (backend.board = board()),
    });
    await showing("bulk-export");
    const dialog = await choose("刪除");
    expect(app.calls("delete_change")).toEqual([]);
    await userEvent.click(dialog.getByRole("button", { name: "刪除" }));
    expect(await inSide().findByText("還沒有 bulk-export")).toBeTruthy();
    expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
  });

  it("全部已完成與重置任務：寫進這個變更", async () => {
    const { app } = await openBeside([t17p], BOARD, FILES, { set_all_tasks: () => null });
    await showing("bulk-export");
    for (const name of ["全部已完成", "重置任務"]) {
      await userEvent.click(inSide().getByRole("button", { name: "更多動作" }));
      await userEvent.click(await screen.findByRole("menuitem", { name }));
    }
    expect(app.calls("set_all_tasks")).toEqual([
      { project: ROOT, change: "bulk-export", done: true },
      { project: ROOT, change: "bulk-export", done: false },
    ]);
  });

  it("複製：變更寫名稱，討論寫 slug", async () => {
    const { setRows } = await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    expect(inSide().getByRole("button", { name: "複製名稱" })).toBeTruthy();
    await setRows([row({ work: work({ discussion: "bulk-export-plan" }) })]);
    await showing("bulk-export-plan");
    expect(inSide().getByRole("button", { name: "複製 slug" })).toBeTruthy();
  });
});

describe("任務頁標出正在做的那一項", () => {
  /** 6 項程式任務做了 `done` 項，最後是一項手動任務。 */
  const tasks = (done: number) =>
    ["## 1. 匯出", "", ...[1, 2, 3, 4, 5, 6].map((n) => `- [${n <= done ? "x" : " "}] 1.${n} 第 ${n} 步`), "- [ ] [M] 1.7 匯出十萬筆看看"].join("\n");
  const doing = (done: number) => ({
    board: board([started("bulk-export", done, { totalTasks: 7, codeTotal: 6, codeComplete: done, codeRemaining: 6 - done })]),
    files: { "bulk-export/tasks.md": tasks(done) },
  });
  /** 標出來的那幾項，連同標籤。 */
  const marked = () => [...side()!.querySelectorAll("[data-task-working]")].map((one) => one.closest("label")!.textContent);
  const hint = () => side()!.querySelector("[data-doc-callout]");

  it("標在第一項還沒完成的程式任務；它完成後移到下一項", async () => {
    const { change } = await openBeside([t17p], doing(3).board, doing(3).files);
    await showing("bulk-export");
    await waitFor(() => expect(marked()).toHaveLength(1));
    expect(marked()[0]).toContain("第 4 步");
    expect(marked()[0]).toContain("t17p");
    await change(doing(4));
    await waitFor(() => expect(marked()[0]).toContain("第 5 步"));
  });

  it.each([
    ["停下來", { state: "done" }],
    ["在等使用者", { state: "blocked", waiting: "question" }],
    ["在做別的事", { work: work({ change: "bulk-export", skill: "speclink-quality" }) }],
  ] as const)("agent %s時沒有標", async (_, now) => {
    const { setRows } = await openBeside([t17p], doing(3).board, doing(3).files);
    await showing("bulk-export");
    await waitFor(() => expect(marked()).toHaveLength(1));
    await setRows([{ ...t17p, ...now }]);
    expect(marked()).toEqual([]);
  });

  it("好幾個 agent 在實作時，只標最早開的", async () => {
    const later = row({ address: "t18k", created: 5, work: work({ change: "bulk-export", skill: "speclink-apply-with-worktree" }) });
    await openBeside([later, { ...t17p, created: 3 }], doing(3).board, doing(3).files);
    await showing("bulk-export");
    await waitFor(() => expect(marked()).toHaveLength(1));
    expect(marked()[0]).toContain("t17p");
  });

  it("程式任務都完成之後才提示手動任務；之前那一項仍有「手動」的標籤", async () => {
    const { change } = await openBeside([t17p], doing(4).board, doing(4).files);
    await showing("bulk-export");
    expect(within(inSide().getByText("匯出十萬筆看看").closest("label")!).getByText("手動")).toBeTruthy();
    expect(hint()).toBeNull();
    await change(doing(6));
    await waitFor(() => expect(hint()).not.toBeNull());
    expect(marked()).toEqual([]);
  });
});

describe("討論的右欄", () => {
  const record = (rounds: number, conclusion = "") =>
    [
      "# Discussion: bulk-export-plan",
      "",
      "## Context",
      "",
      "使用者一次只能匯出一筆",
      "",
      "## Rounds",
      "",
      ...Array.from({ length: rounds }, (_, n) => `### Round ${n + 1} — interview (2026-12-0${n + 1})\n\n- **Focus**: 第 ${n + 1} 個問題\n`),
      "## Conclusion",
      "",
      conclusion,
    ].join("\n");
  const t20b = row({ address: "t20b", work: work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }) });
  const talking = (extra = {}) => board([], { discussions: { active: [talk("bulk-export-plan", { rounds: 2, ...extra })], archived: [] } });
  const rounds = () => [...side()!.querySelectorAll("[data-round]")].map((one) => one.getAttribute("data-round"));

  it("還沒有結論：先顯示過程，最新的一輪在前面；記錄第三輪之後自動出現", async () => {
    const { app, change } = await openBeside([t20b], talking(), { "bulk-export-plan": record(2) });
    await showing("bulk-export-plan");
    expect(inSide().getAllByRole("tab").map((one) => one.textContent!.trim().replace(/\d+$/, ""))).toEqual(["結論", "過程", "背景", "變更"]);
    expect(isOn("過程")).toBe(true);
    expect(rounds()).toEqual(["2", "1"]);
    await app.expectAccessible();
    await change({ files: { "bulk-export-plan": record(3) } });
    await waitFor(() => expect(rounds()).toEqual(["3", "2", "1"]));
  });

  it("有結論之後先看結論", async () => {
    const { change } = await openBeside([t20b], talking(), { "bulk-export-plan": record(2) });
    await showing("bulk-export-plan");
    await change({ board: talking({ status: "concluded" }), files: { "bulk-export-plan": record(2, "- **Decision**: 一批五十筆") } });
    await waitFor(() => expect(isOn("結論")).toBe(true));
    expect(await inSide().findByText(/一批五十筆/)).toBeTruthy();
  });

  it("剛開始、還沒有記錄：說明談出內容後才會有，沒有錯誤訊息；記錄之後自動出現", async () => {
    const { app, change } = await openBeside([t20b], board());
    await showing("bulk-export-plan");
    expect(inSide().getByText("談出內容之後，這裡就會有這場討論的記錄。")).toBeTruthy();
    expect(inSide().queryByRole("alert")).toBeNull();
    await app.expectAccessible();
    await change({ board: talking(), files: { "bulk-export-plan": record(1) } });
    await waitFor(() => expect(rounds()).toEqual(["1"]));
  });

  it("從記錄裡點開變更：以整頁顯示，按「終端機」回來", async () => {
    const promoted = { status: "promoted", promotedTo: ["bulk-export"] } as const;
    const { terminals } = await openBeside(
      [t20b],
      { ...talking(promoted), changes: [started("bulk-export")] },
      { ...FILES, "bulk-export-plan": record(2, "- **Decision**: 一批五十筆") },
    );
    await showing("bulk-export-plan");
    await goTo("變更");
    await userEvent.click(inSide().getByRole("button", { name: "開啟卡片" }));
    await waitFor(() => expect(document.querySelector("[data-change-detail] h1")?.textContent).toBe("bulk-export"));
    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    expect(terminals.region("t20b").closest("[hidden]")).toBeNull();
  });

  it("連線中斷時點開變更：留在終端機，並說明原因", async () => {
    const promoted = { status: "promoted", promotedTo: ["bulk-export"] } as const;
    const { app } = await openBeside([t20b], { ...talking(promoted), changes: [started("bulk-export")] }, { "bulk-export-plan": record(2) });
    await showing("bulk-export-plan");
    await goTo("變更");
    await app.send(DISCONNECTED);
    await userEvent.click(inSide().getByRole("button", { name: "開啟卡片" }));
    expect(await screen.findByText("現在沒有連線", { selector: "[data-sonner-toast] *" })).toBeTruthy();
    expect(beside()).toBe("bulk-export-plan");
  });
});

describe("最下面寫出做完接什麼", () => {
  const bar = () => within(side()!.querySelector<HTMLElement>("[data-work-bar]")!);
  const barText = () => side()!.querySelector("[data-work-bar]")!.textContent!;
  /** 那一列的按鈕，與它旁邊寫的原因。 */
  const step = () => {
    const button = bar().getByRole<HTMLButtonElement>("button");
    const why = button.getAttribute("aria-describedby");
    return { label: button.textContent!.trim(), disabled: button.disabled, why: why && document.getElementById(why)!.textContent };
  };
  const inWorktree = (done: number, extra = {}) =>
    flow([started("bulk-export", done, { worktree: COPY, codeComplete: done, codeRemaining: 8 - done, ...extra })]);
  const finished = flow([change("bulk-export", { ...ready, worktree: COPY })]);

  it("還在做：寫出做完接合併，按鈕停用，原因是還剩幾項", async () => {
    const { app } = await openBeside([t17p], inWorktree(3), FILES);
    await showing("bulk-export");
    expect(barText()).toContain("t17p 工作中");
    expect(barText()).toContain("做完接：合併");
    expect(step()).toEqual({ label: "合併", disabled: true, why: "還剩 5 項" });
    await app.expectAccessible();
  });

  it("做完了：可以按，送出的和卡片上的那一顆相同", async () => {
    const done = { ...t17p, state: "done", seen: true } as const;
    const { app } = await openBeside([done], finished, FILES);
    await showing("bulk-export");
    expect(step()).toMatchObject({ label: "合併", disabled: false });
    await userEvent.click(bar().getByRole("button"));
    expect(app.calls("send_work")).toEqual([
      { project: ROOT, address: "t17p", text: "/speclink-worktree-merge bulk-export", work: { change: "bulk-export", skill: "worktree-merge" } },
    ]);
    // 剛送出，還沒開始做：不能連按兩次。
    await waitFor(() => expect(step().disabled).toBe(true));
  });

  it("在等使用者：停用，並說明要先回答", async () => {
    await openBeside([{ ...t17p, state: "blocked", waiting: "question" }], inWorktree(3), FILES);
    await showing("bulk-export");
    expect(step()).toEqual({ label: "合併", disabled: true, why: "t17p 在等你回答" });
  });

  it.each([
    ["在主資料夾實作", "speclink-apply", {}, "品質關卡"],
    ["在合併", "speclink-worktree-merge", { ...ready, worktree: COPY }, "品質關卡"],
    ["在跑品質關卡", "speclink-quality", ready, "封存並提交"],
    ["還有手動任務時在跑品質關卡", "speclink-quality", coded, "接著做"],
    ["只剩審查沒蓋章，在審查", "speclink-review", { ...ready, verifyStatus: "verified" }, "封存並提交"],
    ["只剩驗證沒蓋章，在驗證", "speclink-verify", { ...ready, reviewStatus: "reviewed" }, "封存並提交"],
    ["兩站都沒跑過，在審查", "speclink-review", ready, "品質關卡"],
    ["在更新文件", "speclink-ingest", { restaleFrom: ["export-format"] }, "接著做"],
    ["還沒開工，在更新文件", "speclink-ingest", { stage: "proposed", completedTasks: 0 }, "開工"],
    ["在分析", "speclink-analyze", {}, "接著做"],
    ["在寫提案", "speclink-propose", { totalTasks: 0, completedTasks: 0, stage: "proposed" }, "開工"],
  ] as const)("%s：做完接對應的那一步", async (_, skill, extra, next) => {
    await openBeside([row({ work: work({ change: "bulk-export", skill }) })], flow([started("bulk-export", 3, extra as never)]), FILES);
    await showing("bulk-export");
    expect(barText()).toContain(`做完接：${next}`);
    expect(step()).toMatchObject({ label: next, disabled: true });
  });

  it("封存之後沒有下一步，不寫做完接什麼", async () => {
    const archiving = row({ work: work({ change: "bulk-export", skill: "speclink-archive" }) });
    await openBeside([archiving], flow([change("bulk-export", { ...ready, ...stamped })]), FILES);
    await showing("bulk-export");
    expect(barText()).not.toContain("做完接");
    expect(step()).toEqual({ label: "封存並提交", disabled: true, why: "t17p 還在做事" });
  });

  it("中途停下來：按鈕是接著做，仍寫出全部做完之後接什麼", async () => {
    await openBeside([{ ...t17p, state: "done" }], inWorktree(3), FILES);
    await showing("bulk-export");
    expect(barText()).toContain("做完接：合併");
    expect(step()).toMatchObject({ label: "接著做", disabled: false });
  });

  it("寫完提案停下來：可以直接開工", async () => {
    const proposed = row({ state: "done", work: work({ change: "bulk-export", skill: "speclink-propose" }) });
    const { app } = await openBeside([proposed], board([change("bulk-export")]), FILES);
    await showing("bulk-export");
    await userEvent.click(bar().getByRole("button", { name: /開工/ }));
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("討論：談的時候停用，談完可以寫提案；還沒有記錄時也有這一列", async () => {
    const t20b = row({ address: "t20b", work: work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }) });
    const { app, change, setRows } = await openBeside([t20b], board());
    await showing("bulk-export-plan");
    expect(barText()).toContain("做完接：寫提案");
    expect(step()).toEqual({ label: "寫提案", disabled: true, why: "t20b 還在做事" });
    await change({ board: board([], { discussions: { active: [talk("bulk-export-plan", { status: "concluded" })], archived: [] } }) });
    await setRows([{ ...t20b, state: "done" }]);
    await waitFor(() => expect(step()).toMatchObject({ label: "寫提案", disabled: false }));
    await userEvent.click(bar().getByRole("button"));
    expect(app.calls("send_work")[0]).toMatchObject({ address: "t20b", text: "/speclink-propose --from-discussion bulk-export-plan" });
  });

  it("寫完一部分的提案停下來：右欄是討論的結論，做完接寫提案，按下後送給同一個 agent", async () => {
    // 後端算在討論上的樣子：標籤上的變更不送過來。
    const t20b = row({ address: "t20b", state: "done", work: work({ discussion: "export-plan", skill: "speclink-propose" }) });
    const lists = { active: [talk("export-plan", { status: "promoted", hold: true, promotedTo: ["add-export-queue", "add-export-page"] })], archived: [] };
    const cut = { discussion: "export-plan", cut: "cut 3", title: "匯出紀錄", changes: ["add-export-history"], unpromoted: ["add-export-history"] };
    const planned = board([change("add-export-queue"), change("add-export-page")], { discussions: lists, unpromotedCuts: [cut] });
    const record = "# Discussion: export-plan\n\n## Context\n\n匯出會逾時\n\n## Rounds\n\n### Round 1 — interview (2026-12-20)\n\n- **Focus**: 分幾刀\n\n## Conclusion\n\n- **Decision**: 分三刀\n";
    const { app, setRows } = await openBeside([t20b], planned, { "export-plan": record });
    await showing("export-plan");
    await waitFor(() => expect(isOn("結論")).toBe(true));
    expect(barText()).toContain("做完接：寫提案");
    expect(step()).toMatchObject({ label: "寫提案", disabled: false });
    await userEvent.click(bar().getByRole("button"));
    expect(app.calls("send_work")).toEqual([
      expect.objectContaining({ address: "t20b", text: "/speclink-propose --from-discussion export-plan" }),
    ]);
    // 又開始寫：寫好的那一刀由使用者決定什麼時候開工。
    await setRows([{ ...t20b, state: "working" }]);
    expect(barText()).toContain("做完接：開工");
  });

  it("已轉出、沒有剩下提案要寫的討論：和卡片一樣沒有下一步", async () => {
    const t20b = row({ address: "t20b", state: "done", work: work({ discussion: "bulk-export-plan", skill: "speclink-propose" }) });
    const over = board([started("bulk-export")], { discussions: { active: [talk("bulk-export-plan", { status: "promoted", promotedTo: ["bulk-export"] })], archived: [] } });
    const { setRows } = await openBeside([t20b], over);
    await showing("bulk-export-plan");
    // 剛寫完提案的，接的是開工。
    expect(barText()).toContain("做完接：開工");
    expect(bar().queryByRole("button")).toBeNull();
    await setRows([{ ...t20b, work: work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }) }]);
    expect(barText()).not.toContain("做完接");
    expect(bar().queryByRole("button")).toBeNull();
  });

  it("代測手動任務的 agent 標記了變更：不寫做完接什麼，下一步也不送給它", async () => {
    const tested = started("bulk-export", 7, { ...coded, worktree: COPY });
    const t22d = row({ address: "t22d", state: "done", seen: true, folder: COPY.path, work: work({ change: "bulk-export", check: "test:tsk_1" }) });
    const { app } = await openBeside([t22d], flow([tested]), FILES);
    await showing("bulk-export");
    expect(barText()).toContain("t22d");
    expect(barText()).not.toContain("做完接");
    await userEvent.click(bar().getByRole("button"));
    expect(app.calls("send_work")).toEqual([]);
    expect(app.calls("start_agent")).toMatchObject([{ start: { folder: ROOT, work: { change: "bulk-export", skill: "worktree-merge" } } }]);
  });

  it("代測的 agent 旁邊，做這個變更的那一個正在忙：仍然不寫做完接什麼", async () => {
    const t22d = row({ address: "t22d", state: "done", seen: true, folder: COPY.path, work: work({ change: "bulk-export", check: "test:tsk_1" }) });
    const { setRows } = await openBeside([t22d, t17p], board([started("bulk-export", 7, coded)]), FILES);
    await showing("bulk-export");
    expect(barText()).toContain("t22d");
    expect(barText()).not.toContain("做完接");
    expect(step()).toMatchObject({ disabled: true, why: "t17p 還在做事" });
    // 不在代測的，照常寫出那一個做完接什麼。
    await setRows([{ ...t22d, work: work({ change: "bulk-export" }) }, t17p]);
    expect(barText()).toContain("做完接");
  });

  it("連線中斷時停用", async () => {
    const { app } = await openBeside([{ ...t17p, state: "done" }], finished, FILES);
    await showing("bulk-export");
    await app.send(DISCONNECTED);
    expect(step()).toEqual({ label: "合併", disabled: true, why: "現在沒有連線" });
  });

  it("還沒開工時連線中斷：「開工」還在，停用", async () => {
    const proposed = row({ state: "done", work: work({ change: "bulk-export", skill: "speclink-propose" }) });
    const { app } = await openBeside([proposed], flow([change("bulk-export")]), FILES);
    await showing("bulk-export");
    expect(step()).toMatchObject({ label: "開工", disabled: false });
    await app.send(DISCONNECTED);
    expect(step()).toEqual({ label: "開工", disabled: true, why: "現在沒有連線" });
  });
});

describe("放大成整頁再縮回來", () => {
  const page = () => document.querySelector<HTMLElement>("[data-change-detail]:has(h1), [data-discussion-detail]:has(h1)");
  const pageTab = (name: string) => within(page()!).getByRole("tab", { name: new RegExp(`^${name}`) });
  const expand = async () => {
    await userEvent.click(inSide().getByRole("button", { name: "放大" }));
    await waitFor(() => expect(page()).not.toBeNull());
  };

  it("停在同一份；按「終端機」回來，焦點在終端機，接著之前的內容", async () => {
    const { app, terminals } = await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    await terminals.print("t17p", "正在寫匯出");
    await goTo("規格");
    await expand();
    expect(side()).toBeNull();
    expect(pageTab("規格").getAttribute("aria-selected")).toBe("true");
    await app.expectAccessible();

    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    await showing("bulk-export");
    expect(isOn("規格")).toBe(true);
    const screenNow = terminals.region("t17p");
    expect(screenNow.closest("[hidden]")).toBeNull();
    expect(document.activeElement).toBe(screenNow.querySelector("textarea"));
    expect(terminals.text("t17p")).toBe("正在寫匯出");
    expect([terminals.opened.length, app.calls("terminal_close").length]).toEqual([1, 0]);
  });

  it("看整頁的時候 agent 換到了別的專案，在那裡是收起來的：回來時展開它", async () => {
    const { app } = await openBeside([t17p], BOARD, FILES);
    const [t1, t2] = [row({ address: "t1" }), row({ address: "t2", parent: "t1", depth: 1 })];
    await app.send(herdState({ projects: [project("acme-web", [t17p]), project("acme-api", [t1, t2])] }));
    await userEvent.click(within(await group("acme-api")).getByRole("button", { name: "收起 t1 開的終端機" }));
    await showing("bulk-export");
    await expand();
    await app.send(herdState({ projects: [project("acme-web"), project("acme-api", [t1, t2, { ...t17p, parent: "t1", depth: 1 }])] }));
    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    expect(within(await group("acme-api")).getByRole("button", { name: "收起 t1 開的終端機" })).toBeTruthy();
    expect(document.querySelector("aside [aria-current]")!.textContent).toContain("t17p");
  });

  it("在整頁換了一份，縮回來也是那一份", async () => {
    await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    await expand();
    expect(pageTab("任務").getAttribute("aria-selected")).toBe("true");
    await userEvent.click(pageTab("設計"));
    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    await showing("bulk-export");
    expect(isOn("設計")).toBe(true);
  });

  it("沒有結論的討論也停在過程；按 Esc 一樣回到終端機", async () => {
    const t20b = row({ address: "t20b", work: work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }) });
    const record = "# Discussion: x\n\n## Context\n\n背景\n\n## Rounds\n\n### Round 1 — interview (2026-12-01)\n\n- **Focus**: 一批多少\n\n## Conclusion\n";
    const { terminals } = await openBeside([t20b], board([], { discussions: { active: [talk("bulk-export-plan")], archived: [] } }), { "bulk-export-plan": record });
    await showing("bulk-export-plan");
    await expand();
    await waitFor(() => expect(pageTab("討論過程").getAttribute("aria-selected")).toBe("true"));
    await userEvent.keyboard("{Escape}");
    expect(terminals.region("t20b").closest("[hidden]")).toBeNull();
  });

  it("放大之後再打開別的：先回到放大的那一頁，再回到終端機", async () => {
    const related = board([started("bulk-export", 3, { fromDiscussions: ["export-format"] })], { discussions: { active: [talk("export-format")], archived: [] } });
    const { terminals } = await openBeside([t17p], related, FILES);
    await showing("bulk-export");
    await expand();
    await userEvent.click(within(page()!).getByRole("button", { name: /export-format/ }));
    await userEvent.click(await main().findByRole("button", { name: "返回 bulk-export" }));
    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    expect(terminals.region("t17p").closest("[hidden]")).toBeNull();
  });

  it("「變更」頁停在手動驗收，放大時變更封存了：按鈕寫回到手動驗收，也真的回到那裡", async () => {
    const { app, change } = await openBeside([t17p], BOARD, FILES);
    await openProject();
    await userEvent.click(await main().findByRole("tab", { name: /^手動驗收/ }));
    await select("t17p");
    await showing("bulk-export");
    await expand();
    const reads = () => app.calls("read_manual_checks").length;
    const before = reads();
    const archived = [{ datedName: "2026-12-25-bulk-export", date: "2026-12-25", name: "bulk-export" }];
    await change({ board: board([], { archivedChanges: archived }) });
    const back = await main().findByRole("button", { name: "回到手動驗收" });
    // 詳情蓋著時沒有人在看，不重讀；回去時再讀。
    expect(reads()).toBe(before);
    await userEvent.click(back);
    expect(main().getByRole("tab", { name: /^手動驗收/ }).getAttribute("aria-selected")).toBe("true");
    await waitFor(() => expect(reads()).toBeGreaterThan(before));
  });

  it("放大時 agent 結束了：回去說明它已經結束", async () => {
    const { setRows } = await openBeside([t17p], BOARD, FILES);
    await showing("bulk-export");
    await expand();
    await setRows([]);
    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    expect(await main().findByText("t17p 已經結束")).toBeTruthy();
  });
});

/** 先做 `one`，再做 `two`。 */
const chain = (one: () => void, two: () => void) => () => {
  one();
  two();
};
