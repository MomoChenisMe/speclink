import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ChangeItem } from "@speclink/ui";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Board } from "../board";
import type { ManualChecks } from "../checks";
import type { Row } from "../herdState";
import { agentList, board, herdState, project, row, work } from "./openApp";
import { agentsOn, cardOf, cardsIn, openBoard, openProject, ROOT, started } from "./openBoard";

const LOGOUT = "tsk_01MAMD0MDXA1NDTSN8150PN1HA";
const EXPIRED = "tsk_01MAMD0MDX5B2NDDNQAY3B5XTW";

/** 兩項手動任務，一項做完的程式任務。 */
const SSO = `## 1. 登入

- [x] 1.1 接上身分提供者 <!-- speclink-task:tsk_01MAMD0MDXQ4T9J3M7W2C8R5VB -->
- [ ] [M] 1.2 登出後回到登入頁（design D2）：用 \`mei@acme.test\` 登入再登出。驗證：看得到登入頁，網址是 /login <!-- speclink-task:${LOGOUT} -->
- [ ] [M] 1.3 過期之後會再問一次 <!-- speclink-task:${EXPIRED} -->
`;
/** 還有五項程式任務；沒有 ID 的舊任務清單。 */
const EXPORT = `- [ ] 1.1 寫檔案
- [ ] [M] 1.2 匯出一份再打開：看得到中文
`;

/** 程式任務都做完、還剩 `left` 項手動任務的變更。 */
const toTry = (name: string, left = 2, extra: Partial<ChangeItem> = {}) =>
  started(name, 3 - left, { totalTasks: 3, codeTotal: 1, codeComplete: 1, codeRemaining: 0, ...extra });
/** 還剩 5 項程式任務的變更。 */
const coding = (name = "bulk-export") => started(name, 2, { totalTasks: 8, codeTotal: 7, codeComplete: 2, codeRemaining: 5 });

const NOTHING: ManualChecks = { changes: [], failed: [], passed: [] };
const TWO: ManualChecks = {
  ...NOTHING,
  changes: [
    { name: "add-sso-login", tasks: SSO },
    { name: "bulk-export", tasks: EXPORT },
  ],
};

/** 打開 acme-web 的手動驗收。`backend.checks` 是後端現在的內容。 */
async function openChecks(
  checks: ManualChecks = TWO,
  changes: ChangeItem[] = [toTry("add-sso-login"), coding()],
  rows: Row[] = [],
  commands: Parameters<typeof openBoard>[2] = {},
) {
  const backend = { checks };
  const opened = await openBoard(board(changes), rows, { read_manual_checks: () => backend.checks, ...commands });
  await userEvent.click(checksTab());
  await waitFor(() => expect(opened.app.calls("read_manual_checks")).not.toHaveLength(0));
  return Object.assign(backend, {
    ...opened,
    /** 後端的內容變了，畫面跟著重讀。 */
    update: async (next: ManualChecks, changes?: ChangeItem[]) => {
      backend.checks = next;
      if (changes) opened.backend.board = board(changes);
      await opened.app.sendChanged("acme-web");
    },
  });
}

const checksTab = () => screen.getByRole("tab", { name: /^手動驗收/ });
/** 一段；沒有時是 null。 */
const section = (name: string) => screen.queryByRole("region", { name });
const findSection = (name: string) => screen.findByRole("region", { name });
const NOW = "現在可以試";
const WAITING = "還在等程式寫完";
const TODAY = "今天通過的";
/** 一段裡的每一項，由上到下。 */
const itemsIn = (name: string) =>
  within(section(name) ?? document.createElement("div"))
    .queryAllByRole("listitem")
    .map((item) => within(item).getByRole("heading").textContent);
/** 標題是 `title` 的那一項。 */
const itemOf = async (title: string) => (await screen.findByRole("heading", { name: title })).closest("li")!;
const buttonOn = async (title: string, name: string) => within(await itemOf(title)).getByRole("button", { name });

const BACK = "登出後回到登入頁";
const AGAIN = "過期之後會再問一次";
const OPEN_FILE = "匯出一份再打開";

describe("切換到手動驗收", () => {
  it("最後一項程式任務完成時，切換旁的數字從沒有變成 2", async () => {
    const { app, backend } = await openBoard(board([started("add-sso-login", 0, { totalTasks: 3, codeTotal: 1, codeComplete: 0, codeRemaining: 1 }), coding()]));
    expect(checksTab().textContent).toBe("手動驗收");
    backend.board = board([toTry("add-sso-login"), coding()]);
    await app.sendChanged("acme-web");
    await waitFor(() => expect(checksTab().textContent).toBe("手動驗收2"));
    // 沒有切過去時，不讀任務清單。
    expect(app.calls("read_manual_checks")).toHaveLength(0);
  });

  it("數字是每個變更加起來的，還有程式任務的不算", async () => {
    await openBoard(board([toTry("add-sso-login"), toTry("add-team-invites", 1), toTry("done", 0), coding()]));
    await waitFor(() => expect(checksTab().textContent).toBe("手動驗收3"));
  });

  it("進行中的變更都沒有手動任務時，說明目前沒有要試的項目", async () => {
    const { app } = await openChecks(NOTHING, [coding()]);
    expect(await screen.findByRole("heading", { name: "目前沒有要試的項目" })).toBeTruthy();
    expect(checksTab().getAttribute("aria-selected")).toBe("true");
    await app.expectAccessible();
  });

  it("切回看板時卡片照常", async () => {
    await openChecks();
    await userEvent.click(screen.getByRole("tab", { name: "看板" }));
    expect(section(NOW)).toBeNull();
    expect(cardsIn("in-progress")).toEqual(["add-sso-login", "bulk-export"]);
  });

  it("用鍵盤切換時，焦點留在切換上", async () => {
    await openBoard(board([toTry("add-sso-login")]));
    act(() => screen.getByRole("tab", { name: "看板" }).focus());
    await userEvent.keyboard("{ArrowRight}{ArrowRight}");
    expect(checksTab().getAttribute("aria-selected")).toBe("true");
    expect(document.activeElement).toBe(checksTab());
    await userEvent.keyboard("{ArrowLeft}");
    const roadmap = screen.getByRole("tab", { name: "路線圖" });
    expect([roadmap.getAttribute("aria-selected"), document.activeElement]).toEqual(["true", roadmap]);
  });
});

describe("分成三段列出手動任務", () => {
  it("程式寫完的可以試；其他的寫出還剩幾項、是哪個 agent 在做", async () => {
    const rows = [row({ work: work({ change: "bulk-export", skill: "speclink-apply" }) })];
    const { app } = await openChecks(TWO, undefined, rows);
    await findSection(NOW);
    expect(itemsIn(NOW)).toEqual([BACK, AGAIN]);
    expect(itemsIn(WAITING)).toEqual([OPEN_FILE]);
    expect(section(TODAY)).toBeNull();
    expect(within(section(WAITING)!).getByText("程式還沒寫完，剩 5 項任務，t17p 正在做。寫完就能試。")).toBeTruthy();
    expect(section(WAITING)!.querySelector(".lucide-lock")).not.toBeNull();
    // 還不能試的沒有按鈕可以按。
    expect(within(await itemOf(OPEN_FILE)).queryAllByRole("button")).toEqual([]);
    await app.expectAccessible();
  });

  it("沒有 agent 在做時也寫出來", async () => {
    await openChecks();
    expect(within(await findSection(WAITING)).getByText("程式還沒寫完，剩 5 項任務，沒有 agent 在做。寫完就能試。")).toBeTruthy();
  });

  it("每個變更寫出階段與在做它的 agent，按下 agent 進入它的終端機", async () => {
    const rows = [row({ work: work({ change: "bulk-export", skill: "speclink-apply" }) })];
    const { terminals } = await openChecks(TWO, undefined, rows);
    const cardAt = (at: string, name: string) => within(within(section(at)!).getByRole("group", { name }));
    await findSection(NOW);
    expect(cardAt(NOW, "add-sso-login").getByText("進行中")).toBeTruthy();
    expect(cardAt(NOW, "add-sso-login").queryByRole("button", { name: / t17p / })).toBeNull();
    await userEvent.click(cardAt(WAITING, "bulk-export").getByRole("button", { name: / t17p / }));
    await terminals.ready("t17p");
  });

  /** 一段裡，一個變更的名稱。 */
  const nameIn = (at: string, name: string) => within(section(at)!).getByRole<HTMLButtonElement>("button", { name });

  it("點變更的名稱：沒有 agent 在做的打開整頁詳情；看完回來，展開的規格與捲動位置都還在", async () => {
    const { app } = await openChecks(TWO, undefined, [], { change_capabilities: () => ["sso-login"], change_document: () => SPEC });
    await findSection(NOW);
    const name = nameIn(NOW, "add-sso-login");
    expect(name.title).toBe("打開這個變更 add-sso-login");
    await userEvent.click(await within(section(NOW)!).findByRole("button", { name: /^規格怎麼寫/ }));
    const scroller = name.closest<HTMLElement>(".overflow-y-auto")!;
    scroller.scrollTop = 80;
    await userEvent.click(name);
    const shown = () => document.querySelector("[data-change-detail] [data-detail-identity] h1")?.textContent;
    await waitFor(() => expect(shown()).toBe("add-sso-login"));
    // 詳情蓋著時沒有人在看，不重讀；回去時再補。
    const reads = () => app.calls("read_manual_checks").length;
    const before = reads();
    await app.sendChanged("acme-web");
    expect(reads()).toBe(before);
    await userEvent.keyboard("{Escape}");
    expect([shown(), nameIn(NOW, "add-sso-login") === name, scroller.scrollTop]).toEqual([undefined, true, 80]);
    expect(within(section(NOW)!).getByRole("button", { name: /^規格怎麼寫/ }).getAttribute("aria-expanded")).toBe("true");
    await waitFor(() => expect(reads()).toBeGreaterThan(before));
  });

  it("點變更的名稱：有 agent 在做的也是整頁詳情，和看板的卡片相同", async () => {
    const { terminals } = await openChecks(TWO, undefined, [row({ work: work({ change: "bulk-export", skill: "speclink-apply" }) })]);
    await findSection(WAITING);
    expect(nameIn(WAITING, "bulk-export").title).toBe("打開這個變更 bulk-export");
    await userEvent.click(nameIn(WAITING, "bulk-export"));
    await waitFor(() => expect(document.querySelector("[data-change-detail] [data-detail-identity] h1")?.textContent).toBe("bulk-export"));
    expect(terminals.opened).toHaveLength(0);
  });

  it("進入終端機再回來：展開的規格與捲動位置都還在；在終端機時不重讀，也不讀代測的最後幾行，回來才補", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app, terminals } = await openChecks(TWO, undefined, [testing(LOGOUT)], { change_capabilities: () => ["sso-login"], change_document: () => SPEC });
    await findSection(NOW);
    await userEvent.click(await within(section(NOW)!).findByRole("button", { name: /^規格怎麼寫/ }));
    const scroller = section(NOW)!.closest<HTMLElement>(".overflow-y-auto")!;
    scroller.scrollTop = 80;
    const reads = () => ["read_manual_checks", "change_document", "read_cards"].map((command) => app.calls(command).length);
    await waitFor(() => expect(Math.min(...reads())).toBeGreaterThan(0));

    await userEvent.click(within(within(section(NOW)!).getByRole("group", { name: "t22d" })).getByRole("button"));
    await terminals.ready("t22d");
    const before = reads();
    await app.sendChanged("acme-web");
    await act(() => vi.advanceTimersByTimeAsync(6000));
    expect(reads()).toEqual(before);

    await userEvent.click(screen.getByRole("button", { name: "返回手動驗收" }));
    expect([section(NOW)!.closest(".overflow-y-auto") === scroller, scroller.scrollTop]).toEqual([true, 80]);
    expect(within(section(NOW)!).getByRole("button", { name: /^規格怎麼寫/ }).getAttribute("aria-expanded")).toBe("true");
    await waitFor(() => expect(reads().every((count, index) => count > before[index])).toBe(true));
  });

  it("寫出任務清單上的編號，後面是三個按鈕；沒有編號的任務不補一個", async () => {
    const tasks = SSO.replace("[M] 1.2 ", "[M] 4.1 ").replace("[M] 1.3 ", "[M] ");
    await openChecks({ ...NOTHING, changes: [{ name: "add-sso-login", tasks }] }, [toTry("add-sso-login")]);
    const numbered = await itemOf(BACK);
    const number = within(numbered).getByText("4.1");
    expect(number.compareDocumentPosition(within(numbered).getByRole("heading")) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(within(numbered).getAllByRole("button").map((one) => one.textContent!.trim())).toEqual(["通過", "有問題", "請 agent 代測"]);
    expect((await itemOf(AGAIN)).textContent).toMatch(/^過期之後會再問一次/);
  });

  it("agent 與寫問題的欄位在文字下面，按鈕在文字旁邊", async () => {
    await openChecks(TWO, undefined, [doing({ state: "working" }, `fix:${LOGOUT}`)]);
    const item = await itemOf(BACK);
    const beside = within(item).getByRole("button", { name: "通過" }).parentElement!;
    // jsdom 算不出位置：卡片寬到 640px 時，文字與按鈕是同一列的兩格。
    expect(beside.parentElement!.className).toContain("@min-[640px]:grid-cols-[minmax(0,1fr)_auto]");
    expect(beside.contains(within(item).getByRole("group", { name: "t17p" }))).toBe(false);
    // 量寬度的那一層要在捲動區外面：在裡面時，WebKit 第一次排版的內容是空的，藏起來再顯示後捲動位置會變成 0。
    expect(beside.closest(".overflow-y-auto")!.closest("[class*='@container']")).not.toBeNull();
    expect(beside.closest(".overflow-y-auto")!.querySelector("[class*='@container']")).toBeNull();
    // 窄的時候也要指定欄寬，終端機的長行才會截短，不會把整項撐寬。
    expect(beside.parentElement!.className.split(" ")).toContain("grid-cols-[minmax(0,1fr)]");
    // 捲動區要是裡面 `sr-only` 的定位基準，整個視窗才不會跟著變高。
    expect(beside.closest(".overflow-y-auto")!.classList).toContain("relative");
  });

  it("每一項寫出標題、做法與怎樣算通過", async () => {
    await openChecks();
    const item = await itemOf(BACK);
    expect(within(item).getByText("mei@acme.test").tagName).toBe("CODE");
    expect(item.textContent).toContain("用 mei@acme.test 登入再登出。");
    expect(item.textContent).toContain("怎樣算通過：看得到登入頁，網址是 /login");
    // 沒有寫的不留空格。
    expect((await itemOf(AGAIN)).textContent).not.toContain("怎樣算通過");
  });

  it("變更封存之後，三段都沒有它的項目", async () => {
    const passed = [{ change: "add-sso-login", task: LOGOUT, at: Date.now() }];
    const done = SSO.replace("[ ] [M] 1.2", "[x] [M] 1.2");
    const { backend, app } = await openChecks({ ...TWO, changes: [{ name: "add-sso-login", tasks: done }], passed }, [toTry("add-sso-login", 1)]);
    await findSection(TODAY);
    // 看板先更新，手動驗收還沒重讀好。
    backend.board = board([coding()]);
    await app.sendChanged("acme-web");
    await waitFor(() => expect([section(NOW), section(TODAY)]).toEqual([null, null]));
  });

  it("其中一個變更的任務清單讀不到時說明是哪一個，其他的照常列出", async () => {
    const failed = [{ name: "bulk-export", reason: "Permission denied (os error 13)" }];
    const { app } = await openChecks({ ...TWO, changes: TWO.changes.slice(0, 1), failed });
    expect(await screen.findByText("讀不到 bulk-export 的任務清單")).toBeTruthy();
    expect(screen.getByText("Permission denied (os error 13)")).toBeTruthy();
    expect(itemsIn(NOW)).toEqual([BACK, AGAIN]);
    await app.expectAccessible();
  });

  it("整份都讀不到時說明原因，不說成沒有要試的", async () => {
    await openChecks(NOTHING, undefined, [], { read_manual_checks: () => Promise.reject("error.notFolder") });
    expect((await screen.findByRole("alert")).textContent).toContain("找不到這個資料夾");
    expect(screen.queryByRole("heading", { name: "目前沒有要試的項目" })).toBeNull();
  });

  /** 停在手動驗收時換到 acme-api，它的看板由 `read` 回答。 */
  const switchProject = async (read: () => Promise<Board>) => {
    const opened = await openChecks(TWO, undefined, [], {
      read_board: ({ project }) => (project === ROOT ? board([toTry("add-sso-login"), coding()]) : read()),
    });
    await findSection(NOW);
    await opened.app.send(herdState({ projects: ["acme-web", "acme-api"].map((name) => project(name)) }));
    await openProject("acme-api");
    await waitFor(() => expect(opened.app.calls("read_manual_checks").some(({ project }) => project !== ROOT)).toBe(true));
    return opened;
  };
  const isEmpty = () => screen.queryByRole("heading", { name: "目前沒有要試的項目" }) !== null;

  it("看板還沒讀到時寫讀取中，不說成沒有要試的", async () => {
    let answer = (_: Board) => {};
    await switchProject(() => new Promise((done) => (answer = done)));
    expect([await screen.findByText("讀取中…"), isEmpty()]).toEqual([expect.anything(), false]);
    await act(async () => answer(board([toTry("add-sso-login")])));
    await findSection(NOW);
    expect(screen.queryByText("讀取中…")).toBeNull();
  });

  it("看板讀不到時說明原因，不說成沒有要試的，也不一直寫讀取中", async () => {
    await switchProject(() => Promise.reject("error.notFolder"));
    expect((await screen.findByRole("alert")).textContent).toContain("找不到這個資料夾");
    expect([isEmpty(), screen.queryByText("讀取中…")]).toEqual([false, null]);
  });

  it("還在等程式寫完的也寫出誰在處理；停下來時不寫成可以再試", async () => {
    const fixing = (state: Row["state"]) => row({ state, work: work({ change: "bulk-export", check: "fix:bulk-export#2" }) });
    const { app, setRows } = await openChecks(TWO, undefined, [fixing("working"), testing("bulk-export#2", { state: "done" })], {
      read_cards: ({ addresses }) => (addresses as string[]).map((address) => ({ address, lines: ["結論：打不開"] })),
    });
    expect(await agentsAt(OPEN_FILE)).toEqual(["t17p 測試都通過了 在處理", "t22d 測試都通過了 測完了"]);
    expect(within(await itemOf(OPEN_FILE)).getByText("結論：打不開")).toBeTruthy();
    // 在處理的那一個轉圈，測完了的是圓點。
    const turning = async () =>
      within(await itemOf(OPEN_FILE)).getAllByRole("group").map((one) => one.querySelector(".animate-spin") !== null);
    expect(await turning()).toEqual([true, false]);
    await app.expectAccessible();
    await setRows([fixing("done")]);
    expect(await agentsAt(OPEN_FILE)).toEqual(["t17p 測試都通過了 做完了"]);
  });

  it("一個變更的項目排在一起，寫出變更名稱", async () => {
    await openChecks();
    const now = await findSection(NOW);
    expect(within(now).getByRole("group", { name: "add-sso-login" }).querySelectorAll("li")).toHaveLength(2);
  });
});

/** 會真的改任務清單的後端；`refuse` 是寫不進去的原因。 */
async function openPassing(left: number, tasks: string, refuse?: string) {
  const opened = await openChecks({ ...NOTHING, changes: [{ name: "add-sso-login", tasks }] }, [toTry("add-sso-login", left)], [], {
    pass_check: ({ task, passed }) => {
      if (refuse) return Promise.reject(refuse);
      const [from, to] = passed ? ["[ ]", "[x]"] : ["[x]", "[ ]"];
      const text = opened.checks.changes[0].tasks;
      const line = text.split("\n").find((line) => line.includes(String(task)))!;
      const next = text.replace(line, line.replace(from, to));
      const still = opened.checks.passed.filter((one) => one.task !== task);
      const added = passed ? [{ change: "add-sso-login", task: String(task), at: 1 }] : [];
      opened.checks = { ...NOTHING, changes: [{ name: "add-sso-login", tasks: next }], passed: [...still, ...added] };
      const now = left - opened.checks.passed.length;
      opened.backend.board = board([toTry("add-sso-login", now, now === 0 ? { stage: "ready" } : {})]);
    },
  });
  await itemOf(AGAIN);
  return opened;
}

describe("通過才打勾", () => {
  it("最後一項通過後移到「今天通過的」，變更在看板的「已就緒」", async () => {
    const { app } = await openPassing(1, SSO.replace("[ ] [M] 1.2", "[x] [M] 1.2"));
    expect(itemsIn(NOW)).toEqual([AGAIN]);
    await userEvent.click(await buttonOn(AGAIN, "通過"));
    expect(app.calls("pass_check")).toEqual([{ project: "/work/acme-web", change: "add-sso-login", task: EXPIRED, passed: true }]);
    await findSection(TODAY);
    expect(itemsIn(TODAY)).toEqual([AGAIN]);
    expect(section(NOW)).toBeNull();
    expect(checksTab().textContent).toBe("手動驗收");
    await app.expectAccessible();
    await userEvent.click(screen.getByRole("tab", { name: "看板" }));
    expect(cardsIn("ready")).toEqual(["add-sso-login"]);
  });

  it("按錯時可以取消，那一項回到「現在可以試」", async () => {
    const { app } = await openPassing(2, SSO);
    await userEvent.click(await buttonOn(BACK, "通過"));
    await findSection(TODAY);
    expect([itemsIn(NOW), itemsIn(TODAY)]).toEqual([[AGAIN], [BACK]]);
    await userEvent.click(await buttonOn(BACK, "取消"));
    await waitFor(() => expect(section(TODAY)).toBeNull());
    expect(itemsIn(NOW)).toEqual([BACK, AGAIN]);
    expect(app.calls("pass_check")[1]).toMatchObject({ task: LOGOUT, passed: false });
  });

  it.each([
    ["寫不進去", "Read-only file system (os error 30)", "Read-only file system (os error 30)"],
    ["那一項剛被改掉", "error.checkGone", "任務清單上找不到這一項，它可能剛改過或刪除"],
  ])("%s時那一項留在原位，說明原因", async (_, reason, shown) => {
    await openPassing(2, SSO, reason);
    await userEvent.click(await buttonOn(BACK, "通過"));
    expect(await screen.findByText(shown)).toBeTruthy();
    expect([itemsIn(NOW), section(TODAY)]).toEqual([[BACK, AGAIN], null]);
    expect((await buttonOn(BACK, "通過")).hasAttribute("disabled")).toBe(false);
  });

  it("寫的時候不能再按一次", async () => {
    let done = () => {};
    const { app } = await openChecks(TWO, undefined, [], { pass_check: () => new Promise<void>((resolve) => (done = resolve)) });
    const pass = await buttonOn(BACK, "通過");
    await userEvent.click(pass);
    expect(pass.hasAttribute("disabled")).toBe(true);
    await userEvent.click(pass);
    expect(app.calls("pass_check")).toHaveLength(1);
    await act(async () => done());
    await waitFor(() => expect(pass.hasAttribute("disabled")).toBe(false));
  });

  it("沒有 ID 的任務用它是第幾項", async () => {
    const { app } = await openChecks({ ...NOTHING, changes: [{ name: "bulk-export", tasks: EXPORT }] }, [toTry("bulk-export", 1)]);
    await userEvent.click(await buttonOn(OPEN_FILE, "通過"));
    expect(app.calls("pass_check")).toMatchObject([{ change: "bulk-export", task: "2", passed: true }]);
  });

  it("任務清單改變時自動更新", async () => {
    const { update } = await openChecks();
    await findSection(NOW);
    await update({ ...TWO, changes: [{ name: "add-sso-login", tasks: SSO.replace("[ ] [M] 1.2", "[x] [M] 1.2") }] });
    await waitFor(() => expect(itemsIn(NOW)).toEqual([AGAIN]));
  });
});

const COPY = { branch: "speclink/add-sso-login", path: "/work/acme-web.worktrees/add-sso-login" };
/** 在做 add-sso-login 的 agent；沒有指定時做完了。 */
const doing = (extra: Partial<Row> = {}, check: string | null = null) =>
  row({ state: "done", work: work({ change: "add-sso-login", skill: "speclink-apply", check }), ...extra });
/** 在代測 `task` 的 agent。 */
const testing = (task: string, extra: Partial<Row> = {}) =>
  row({ address: "t22d", work: work({ check: `test:${task}` }), ...extra });

/** 按那一項的「有問題」，回傳寫問題的欄位。 */
const tell = async (title: string) => {
  await userEvent.click(await buttonOn(title, "有問題"));
  return problemOf(title);
};
const problemOf = async (title: string) => within(await itemOf(title)).getByRole<HTMLInputElement>("textbox", { name: "看到什麼問題" });
/** 送出的按鈕；會開新的 agent 時，名稱前面有它的種類。 */
const sendOn = async (title: string) => within(await itemOf(title)).getByRole<HTMLButtonElement>("button", { name: /送出$/ });
/** 那一項上的 agent 的編號、正在做的事與狀態，由上到下。 */
const agentsAt = async (title: string) =>
  within(await itemOf(title)).queryAllByRole("group").map((one) => {
    const [first, doing] = within(one).getByRole("button").children;
    const [address, status] = first.textContent!.trim().split(" ");
    return `${address} ${doing.textContent} ${status}`;
  });

afterEach(() => void vi.useRealTimers());

describe("把問題交給 agent", () => {
  it("送給做這個變更的 agent，那一項寫出它在處理", async () => {
    const { app, setRows } = await openChecks(TWO, undefined, [doing()]);
    const box = await tell(BACK);
    expect(document.activeElement).toBe(box);
    expect(within(await itemOf(BACK)).getByText("送給 t17p")).toBeTruthy();
    await app.expectAccessible();
    await userEvent.type(box, "登出後是空白頁{Enter}");
    expect(app.calls("send_work")).toEqual([
      {
        project: ROOT,
        address: "t17p",
        text: "手動驗收「登出後回到登入頁」時發現問題：「登出後是空白頁」。請先找出原因再修；修好後說明要怎麼再試一次，不要在任務清單打勾。",
        work: { change: "add-sso-login", check: `fix:${LOGOUT}` },
      },
    ]);
    await waitFor(async () => expect(within(await itemOf(BACK)).queryByRole("textbox")).toBeNull());

    await setRows([doing({ state: "working" }, `fix:${LOGOUT}`)]);
    expect(await agentsAt(BACK)).toEqual(["t17p 測試都通過了 在處理"]);
    expect(await agentsAt(AGAIN)).toEqual([]);
    expect(app.calls("pass_check")).toEqual([]);
    await app.expectAccessible();
  });

  it("修好之後寫出可以再試，「通過」與「有問題」都可以按", async () => {
    await openChecks(TWO, undefined, [doing({}, `fix:${LOGOUT}`)]);
    expect(await agentsAt(BACK)).toEqual(["t17p 測試都通過了 可以再試"]);
    expect((await buttonOn(BACK, "通過")).hasAttribute("disabled")).toBe(false);
    expect((await tell(BACK)).disabled).toBe(false);
  });

  it("剛送出、它還沒開始時，不寫成可以再試", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { setRows } = await openChecks(TWO, undefined, [doing()]);
    await userEvent.type(await tell(BACK), "空白頁{Enter}");
    await setRows([doing({}, `fix:${LOGOUT}`)]);
    expect(await agentsAt(BACK)).toEqual(["t17p 測試都通過了 在處理"]);
    await act(() => vi.advanceTimersByTimeAsync(5000));
    expect(await agentsAt(BACK)).toEqual(["t17p 測試都通過了 可以再試"]);
  });

  it("它停下來等使用者時照實寫，按了進入它的終端機", async () => {
    const { terminals } = await openChecks(TWO, undefined, [doing({ state: "blocked", waiting: "question" }, `fix:${LOGOUT}`)]);
    expect(await agentsAt(BACK)).toEqual(["t17p 測試都通過了 在問你問題"]);
    await userEvent.click(within(within(await itemOf(BACK)).getByRole("group", { name: "t17p" })).getByRole("button"));
    await terminals.ready("t17p");
  });

  it("沒有 agent 在做：開新的，寫明是哪個變更與資料夾", async () => {
    const { app } = await openChecks(TWO, [toTry("add-sso-login", 2, { worktree: COPY }), coding()], [], { start_agent: () => "t18k" });
    const box = await tell(BACK);
    expect(within(await itemOf(BACK)).getByText("開新的 agent")).toBeTruthy();
    await userEvent.type(box, "登出後是空白頁{Enter}");
    expect(app.calls("start_agent")).toMatchObject([
      { start: { project: ROOT, agent: "claude", folder: COPY.path, work: { change: "add-sso-login", check: `fix:${LOGOUT}` } } },
    ]);
    const { prompt } = app.calls("start_agent")[0].start as { prompt: string };
    expect(prompt).toBe(
      `變更 add-sso-login（資料夾 ${COPY.path}）手動驗收「登出後回到登入頁」時發現問題：「登出後是空白頁」。請先找出原因再修；修好後說明要怎麼再試一次，不要在任務清單打勾。`,
    );
    expect(within(await itemOf(BACK)).getByText("正在開 agent")).toBeTruthy();
    // 開好之前，另一項的問題也要等它。
    await userEvent.type(await tell(AGAIN), "沒有再問");
    expect((await sendOn(AGAIN)).disabled).toBe(true);
  });

  it("沒有寫內容時不能送出", async () => {
    const { app } = await openChecks(TWO, undefined, [doing()]);
    const box = await tell(BACK);
    expect((await sendOn(BACK)).disabled).toBe(true);
    await userEvent.type(box, "   {Enter}");
    expect((await sendOn(BACK)).disabled).toBe(true);
    expect(app.calls("send_work")).toEqual([]);
  });

  it.each<[string, Partial<Row>, string]>([
    ["在忙", { state: "working" }, "t17p 還在做事"],
    ["在等使用者", { state: "blocked", waiting: "question" }, "t17p 在等你回答"],
  ])("那個 agent %s：不能送，寫出原因；寫好的文字留著，之後可以送", async (_, extra, why) => {
    const { app, setRows } = await openChecks(TWO, undefined, [doing(extra)]);
    await userEvent.type(await tell(BACK), "登出後是空白頁{Enter}");
    expect(within(await itemOf(BACK)).getByText(why)).toBeTruthy();
    expect((await sendOn(BACK)).disabled).toBe(true);
    expect(app.calls("send_work")).toEqual([]);
    await setRows([doing()]);
    expect((await problemOf(BACK)).value).toBe("登出後是空白頁");
    await userEvent.click(await sendOn(BACK));
    expect(app.calls("send_work")).toHaveLength(1);
  });

  it("按下的瞬間它開始做別的事：文字留著，說明沒有送出", async () => {
    await openChecks(TWO, undefined, [doing()], { send_work: () => Promise.reject({ kind: "busy" }) });
    await userEvent.type(await tell(BACK), "登出後是空白頁{Enter}");
    expect(await screen.findByText("t17p 沒有收到「回報的問題」")).toBeTruthy();
    expect((await problemOf(BACK)).value).toBe("登出後是空白頁");
    expect((await sendOn(BACK)).disabled).toBe(false);
  });

  it("寫到一半去看別頁，回來還在；再按一次「有問題」就收起來", async () => {
    await openChecks(TWO, undefined, [doing()]);
    await userEvent.type(await tell(BACK), "登出後");
    await userEvent.click(screen.getByRole("tab", { name: "看板" }));
    await userEvent.click(checksTab());
    expect((await problemOf(BACK)).value).toBe("登出後");
    await userEvent.click(await buttonOn(BACK, "有問題"));
    expect(within(await itemOf(BACK)).queryByRole("textbox")).toBeNull();
  });

  it("任務與問題裡的換行、控制字元與 $ 不會變成按鍵，也不會改掉別的字", async () => {
    const tasks = SSO.replace("登出後回到登入頁（design D2）", "登出後{note}\u001b[A回到登入頁");
    const { app } = await openChecks({ ...NOTHING, changes: [{ name: "add-sso-login", tasks }] }, undefined, [doing()]);
    const item = (await screen.findAllByRole("listitem"))[0];
    await userEvent.click(within(item).getByRole("button", { name: "有問題" }));
    const box = within(item).getByRole("textbox");
    fireEvent.change(box, { target: { value: "花了 $& 秒\u2028才出現{title}" } });
    await act(async () => fireEvent.submit(box));
    const text = app.calls("send_work")[0].text as string;
    expect(text).toMatch(/^手動驗收「登出後\{note\} \[A回到登入頁」時發現問題：「花了 \$& 秒 才出現\{title\}」。/);
    expect(text).not.toMatch(/[\p{Cc}\u2028\u2029]/u);
  });
});

describe("請 agent 代測", () => {
  const ask = async (title: string) => userEvent.click(within(await itemOf(title)).getByRole("button", { name: /請 agent 代測$/ }));

  it("在變更的資料夾開新的，請它照著做並回報，不要打勾", async () => {
    const { app } = await openChecks(TWO, [toTry("add-sso-login", 2, { worktree: COPY }), coding()], [doing()], { start_agent: () => "t22d" });
    await ask(BACK);
    expect(app.calls("start_agent")).toMatchObject([
      { start: { project: ROOT, agent: "claude", folder: COPY.path, work: { change: "add-sso-login", check: `test:${LOGOUT}` } } },
    ]);
    const { prompt, work: given } = app.calls("start_agent")[0].start as { prompt: string; work: object };
    // 不帶技能：它不是在跑哪一個技能。
    expect(Object.keys(given)).toEqual(["change", "check"]);
    for (const part of [
      "add-sso-login",
      "登出後回到登入頁（design D2）：用 `mei@acme.test` 登入再登出。驗證：看得到登入頁，網址是 /login",
      "只要回報結果",
      "不要在任務清單打勾",
      "測不了",
      "最後用一句話",
    ]) {
      expect(prompt).toContain(part);
    }
    // 做這個變更的 agent 沒有收到。
    expect(app.calls("send_work")).toEqual([]);
    const button = within(await itemOf(BACK)).getByRole<HTMLButtonElement>("button", { name: "正在開 agent" });
    expect(button.disabled).toBe(true);
    await app.expectAccessible();
  });

  it("寫出誰在測與最後幾行；測完了仍然沒有打勾，等使用者按「通過」", async () => {
    const { app, setRows, terminals } = await openChecks(TWO, undefined, [testing(LOGOUT)], {
      read_cards: ({ addresses }) => (addresses as string[]).map((address) => ({ address, lines: ["結論：通過，看得到登入頁"] })),
    });
    expect(await agentsAt(BACK)).toEqual(["t22d 測試都通過了 在測"]);
    expect(within(await itemOf(BACK)).getByText("結論：通過，看得到登入頁")).toBeTruthy();
    const again = async () => within(await itemOf(BACK)).getByRole<HTMLButtonElement>("button", { name: /請 agent 代測$/ });
    expect((await again()).disabled).toBe(true);
    await app.expectAccessible();

    await setRows([testing(LOGOUT, { state: "done" })]);
    expect(await agentsAt(BACK)).toEqual(["t22d 測試都通過了 測完了"]);
    expect(itemsIn(NOW)).toEqual([BACK, AGAIN]);
    expect(app.calls("pass_check")).toEqual([]);
    expect((await buttonOn(BACK, "通過")).hasAttribute("disabled")).toBe(false);
    // 測完了可以再請一次。
    expect((await again()).disabled).toBe(false);

    await userEvent.click(within(within(await itemOf(BACK)).getByRole("group", { name: "t22d" })).getByRole("button"));
    await terminals.ready("t22d");
  });

  it("剛開好、還沒開始做時，不寫成測完了", async () => {
    let answer = (_: boolean) => {};
    const { setRows } = await openChecks(TWO, undefined, [], {
      start_agent: () => "t22d",
      failed_to_start: () => new Promise<boolean>((done) => (answer = done)),
    });
    await ask(BACK);
    await setRows([testing(LOGOUT, { state: "idle" })]);
    expect(await agentsAt(BACK)).toEqual(["t22d 測試都通過了 在測"]);
    await act(async () => answer(false));
    expect(await agentsAt(BACK)).toEqual(["t22d 測試都通過了 測完了"]);
  });

  it("代測過兩次：寫出最後開的那一個，不是左欄最下面的", async () => {
    // t25 是 t20 開的，左欄上排在 t22d 前面，但比它晚開。
    await openChecks(TWO, undefined, [
      row({ address: "t20", created: 1 }),
      testing(LOGOUT, { address: "t25", created: 5, parent: "t20", depth: 1 }),
      testing(LOGOUT, { created: 2 }),
    ]);
    expect(await agentsAt(BACK)).toEqual([expect.stringMatching(/^t25 /)]);
  });

  it("代測的 agent 結束之後，恢復成沒有人在測", async () => {
    const { setRows } = await openChecks(TWO, undefined, [testing(LOGOUT)]);
    expect(await agentsAt(BACK)).toHaveLength(1);
    // agent 結束、終端機還在時，那一列變成一般終端機。
    await setRows([testing(LOGOUT, { agent: "terminal", state: null })]);
    expect(await agentsAt(BACK)).toEqual([]);
    expect(within(await itemOf(BACK)).getByRole("button", { name: /請 agent 代測$/ })).toBeTruthy();
  });

  it("同時請好幾個：各開一個，寫在自己的那一項", async () => {
    let opened = 20;
    const third = "tsk_01MAMD0MDX8W3K6P9R2T5V7Y1C";
    const tasks = `${SSO}- [ ] [M] 1.4 換一台電腦登入 <!-- speclink-task:${third} -->\n`;
    const { app, setRows } = await openChecks({ ...NOTHING, changes: [{ name: "add-sso-login", tasks }] }, [toTry("add-sso-login", 3)], [], {
      start_agent: () => `t${++opened}`,
    });
    for (const title of [BACK, AGAIN, "換一台電腦登入"]) await ask(title);
    expect(app.calls("start_agent").map(({ start }) => (start as { work: { check: string } }).work.check)).toEqual(
      [LOGOUT, EXPIRED, third].map((task) => `test:${task}`),
    );
    await setRows([testing(LOGOUT, { address: "t21" }), testing(EXPIRED, { address: "t22" }), testing(third, { address: "t23" })]);
    expect([await agentsAt(BACK), await agentsAt(AGAIN), await agentsAt("換一台電腦登入")].flat().map((one) => one.split(" ")[0])).toEqual([
      "t21",
      "t22",
      "t23",
    ]);
  });

  it("不出現在看板的卡片上，下一步也不送給它", async () => {
    const copied = toTry("add-sso-login", 2, { worktree: COPY });
    await openChecks(TWO, [copied], [testing(LOGOUT, { state: "done", folder: COPY.path })]);
    await userEvent.click(screen.getByRole("tab", { name: "看板" }));
    expect(agentsOn("add-sso-login")).toEqual([]);
    expect(within(cardOf("add-sso-login")).getByRole("button", { name: /品質關卡$|合併$/ }).title).toBe("開新的 Claude Code");
  });

  it("沒有 ID 的任務，標籤用變更名稱與第幾項", async () => {
    const { app } = await openChecks({ ...NOTHING, changes: [{ name: "bulk-export", tasks: EXPORT }] }, [toTry("bulk-export", 1)], [], {
      start_agent: () => "t22d",
    });
    await ask(OPEN_FILE);
    expect(app.calls("start_agent")).toMatchObject([{ start: { work: { change: "bulk-export", check: "test:bulk-export#2" } } }]);
  });

  it("沒有安裝 agent：說明怎麼安裝，那一項恢復原狀", async () => {
    const none = agentList({ claude: { installed: false }, codex: { installed: false }, pi: { installed: false }, antigravity: { installed: false } }, { default: null });
    await openChecks(TWO, undefined, [], { list_agents: () => none, start_agent: () => Promise.reject({ kind: "notInstalled" }) });
    await ask(BACK);
    expect(await screen.findByRole("alertdialog")).toBeTruthy();
    expect(screen.queryByText("正在開 agent")).toBeNull();
  });
});

const SPEC = `## ADDED Requirements

### Requirement: 登出後回到登入頁

登出 SHALL 回到登入頁。

#### Scenario: 按下登出

- **WHEN** 使用者按「登出」
- **THEN** 看到登入頁

## MODIFIED Requirements

### Requirement: 登入狀態的期限

期限 SHALL 是 8 小時。

#### Scenario: 過期

- **WHEN** 過了 8 小時
- **THEN** 再問一次
`;

describe("看規格並在變更的資料夾開終端機", () => {
  /** 一段裡，一個變更的那一張卡。 */
  const cardIn = async (name: string, title = NOW) => within(within(await findSection(title)).getByRole("group", { name }));
  const spec = { change_capabilities: () => ["sso-login"], change_document: () => SPEC };

  it("展開之前寫出有幾個情境，展開後列出新增與修改的需求與情境", async () => {
    const { app } = await openChecks(TWO, undefined, [], spec);
    const card = await cardIn("add-sso-login");
    const toggle = await card.findByRole("button", { name: "規格怎麼寫 2 個情境" });
    expect([toggle.getAttribute("aria-expanded"), card.queryByText("sso-login")]).toEqual(["false", null]);
    expect(app.calls("change_document")).toContainEqual({ project: ROOT, change: "add-sso-login", artifact: "specs/sso-login/spec.md" });
    await userEvent.click(toggle);
    expect(await card.findByText("sso-login")).toBeTruthy();
    for (const text of ["登出後回到登入頁", "按下登出", "登入狀態的期限", "過期"]) expect(card.getAllByText(text).length).toBeGreaterThan(0);
    await app.expectAccessible();
    await userEvent.click(toggle);
    expect(card.queryByText("sso-login")).toBeNull();
  });

  it("情境數把每一份規格加起來，移除的需求不算", async () => {
    const gone = SPEC.replace("## MODIFIED Requirements", "## REMOVED Requirements");
    await openChecks(TWO, undefined, [], {
      change_capabilities: () => ["session", "sso-login"],
      change_document: ({ artifact }) => (artifact === "specs/session/spec.md" ? gone : SPEC),
    });
    expect(await (await cardIn("add-sso-login")).findByRole("button", { name: "規格怎麼寫 3 個情境" })).toBeTruthy();
  });

  it("程式碼區塊裡的標題不會讓後面的情境少算", async () => {
    const quoted = SPEC.replace("#### Scenario:", "```markdown\n## 0.3.0\n#### Scenario: 範例\n```\n\n#### Scenario:");
    await openChecks(TWO, undefined, [], { ...spec, change_document: () => quoted });
    expect(await (await cardIn("add-sso-login")).findByRole("button", { name: "規格怎麼寫 2 個情境" })).toBeTruthy();
  });

  it("還在等程式寫完的也看得到", async () => {
    await openChecks(TWO, undefined, [], spec);
    const card = await cardIn("bulk-export", WAITING);
    await userEvent.click(card.getByRole("button", { name: /^規格怎麼寫/ }));
    expect(await card.findByText("sso-login")).toBeTruthy();
  });

  it("沒有規格的變更：說明沒有", async () => {
    await openChecks();
    const card = await cardIn("add-sso-login");
    await userEvent.click(card.getByRole("button", { name: "規格怎麼寫" }));
    expect(await card.findByText("這個變更沒有規格。")).toBeTruthy();
    // 讀完之後也不寫數量。
    expect(card.getByRole("button", { name: "規格怎麼寫" })).toBeTruthy();
  });

  it("讀不到規格：說明原因，不說成沒有", async () => {
    await openChecks(TWO, undefined, [], { ...spec, change_document: () => Promise.reject("Permission denied (os error 13)") });
    const card = await cardIn("add-sso-login");
    await userEvent.click(card.getByRole("button", { name: "規格怎麼寫" }));
    expect((await card.findByRole("alert")).textContent).toContain("Permission denied (os error 13)");
    expect(card.queryByText("這個變更沒有規格。")).toBeNull();
  });

  it.each([
    ["有 worktree 時是 worktree 的資料夾", COPY, COPY.path],
    ["沒有時是主資料夾", undefined, ROOT],
  ])("開終端機，主區換成它：%s", async (_, worktree, folder) => {
    const { app, setRows, terminals } = await openChecks(TWO, [toTry("add-sso-login", 2, { worktree })], [], { start_agent: () => "t30" });
    await userEvent.click((await cardIn("add-sso-login")).getByRole("button", { name: "開終端機" }));
    expect(app.calls("start_agent")).toMatchObject([{ start: { project: ROOT, agent: "terminal", folder } }]);
    await setRows([row({ address: "t30", agent: "terminal", state: null, folder })]);
    await terminals.ready("t30");
  });

  it("正在開別的時不能再開", async () => {
    await openChecks(TWO, undefined, [], { start_agent: () => new Promise(() => {}) });
    const button = (await cardIn("add-sso-login")).getByRole<HTMLButtonElement>("button", { name: "開終端機" });
    await userEvent.click(button);
    expect(button.disabled).toBe(true);
  });
});
