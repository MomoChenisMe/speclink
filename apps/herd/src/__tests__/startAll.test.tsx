// 「全部開工」：一個接一個開，前一個建好 worktree 才開下一個。
import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { main } from "./fakeTerminals";
import { agentList, board, group, herdState, project, row, work } from "./openApp";
import { cardOf, change, column, flow, openBoard, openProject, started } from "./openBoard";

const [QUEUE, STORAGE, PAGE] = ["add-export-queue", "add-export-storage", "add-export-page"];
const ADDRESSES: Record<string, string> = { [QUEUE]: "t18k", [STORAGE]: "t19a", [PAGE]: "t20b" };
/** 建好 worktree、開始做的變更。 */
const built = (name: string) =>
  started(name, 0, { worktree: { branch: `speclink/${name}`, path: `/work/acme-web.worktrees/${name}` } });
const agentOf = (name: string, extra: Partial<Row> = {}) =>
  row({ address: ADDRESSES[name], work: work({ change: name, skill: "speclink-apply-with-worktree" }), ...extra });

const title = () => within(column("proposed"));
/** 名稱前面是會開的那一種 agent。 */
const all = (n: number) => title().getByRole<HTMLButtonElement>("button", { name: new RegExp(` 全部開工 ${n}$`) });
const noAll = () => expect(title().queryByRole("button", { name: /全部開工/ })).toBeNull();
/** 看板上方正在進行的說明。 */
const progress = (text: string) => main().findByText(text);
const stopped = () => main().findByRole("alert");

/** 三個都能開工，按下「全部開工」。 */
async function startThree(commands: Parameters<typeof openBoard>[2] = {}, settings: Parameters<typeof openBoard>[3] = {}) {
  /** 開好 3 秒之後，後端才回答它有沒有一開就以錯誤結束。 */
  const answers: ((failed: boolean) => void)[] = [];
  const opened = await openBoard(flow([QUEUE, STORAGE, PAGE].map((name) => change(name))), [], {
    failed_to_start: () => new Promise((done) => answers.push(done)),
    start_agent: ({ start }) => ADDRESSES[(start as { work: { change: string } }).work.change],
    ...commands,
  }, settings);
  const { app, backend, setRows } = opened;
  await userEvent.click(all(3));
  return {
    ...opened,
    /** 依序開了哪些。 */
    begun: () => app.calls("start_agent").map(({ start }) => (start as { prompt: string }).prompt),
    after3s: () => act(async () => answers.splice(0).forEach((answer) => answer(false))),
    /** 目前的 agent，與已經建好 worktree 的變更。 */
    now: async (rows: Row[], done: string[] = []) => {
      backend.board = flow([QUEUE, STORAGE, PAGE].map((name) => (done.includes(name) ? built(name) : change(name))));
      await setRows(rows);
      await app.sendChanged("acme-web");
      await app.sendWorkChanged("acme-web");
    },
  };
}
const apply = (name: string) => `/speclink-apply-with-worktree ${name}`;

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("「提案中」標題的「全部開工」", () => {
  it("只算最前面那一波能開工的，寫出數量", async () => {
    const { app } = await openBoard(
      flow([change(QUEUE), change(STORAGE), change(PAGE, { wave: 2, blockedBy: [QUEUE, STORAGE] })]),
    );
    expect(all(2)).toBeTruthy();
    await app.expectAccessible();
  });

  it.each([
    ["預設的那一種", agentList({}, { default: "codex" }), "Codex"],
    ["預設的沒有技能：第一個有技能的", agentList({ claude: { installed: false } }, { default: "antigravity" }), "Codex"],
  ])("帶會開的 agent 的標誌，欄太窄時省略：%s", async (_, list, name) => {
    await openBoard(flow([change(QUEUE), change(STORAGE)]), [], { list_agents: () => list });
    const logo = within(await waitFor(() => all(2))).getByRole("img", { name });
    // jsdom 算不出欄寬：一欄有 235px 才畫，那時標題列裡面是 209px。
    expect(logo.closest("[class*='@max-[209px]/column:hidden']")).not.toBeNull();
    expect(logo.closest("[class*='@container/column']")!.contains(within(column("proposed")).getByRole("heading"))).toBe(true);
    // 在舊的 WebKit，量寬度的外層會讓裡面拖曳中的卡片偏移。
    expect(column("proposed").closest("[class*='@container']")).toBeNull();
  });

  it("只剩一個：標題沒有，那張卡片仍有「開工」", async () => {
    await openBoard(flow([change(QUEUE), change(PAGE, { wave: 2, blockedBy: [QUEUE] })]));
    noAll();
    expect(within(cardOf(QUEUE)).getByRole("button", { name: /開工$/ })).toBeTruthy();
  });

  it("專案沒有開 worktree 流程：沒有", async () => {
    await openBoard(board([change(QUEUE), change(STORAGE)]));
    noAll();
  });
});

describe("一個接一個開", () => {
  it("前一個的 worktree 出現才開下一個，不理會固定用主資料夾的設定；全部建好就收起說明", async () => {
    const { app, begun, now } = await startThree({}, { startIn: "main" });
    expect(begun()).toEqual([apply(QUEUE)]);
    expect((await progress("正在開第 1 個，共 3 個")).closest("[role=status]")).toBeTruthy();
    noAll();
    // 排在後面的不能再按一次。
    const waiting = within(cardOf(STORAGE)).getByRole<HTMLButtonElement>("button", { name: "等著開工" });
    expect(waiting.disabled).toBe(true);
    await app.expectAccessible();

    await now([agentOf(QUEUE)]);
    expect(begun()).toHaveLength(1);
    await now([agentOf(QUEUE)], [QUEUE]);
    await waitFor(() => expect(begun()).toEqual([apply(QUEUE), apply(STORAGE)]));
    expect(await progress("正在開第 2 個，共 3 個")).toBeTruthy();
    await now([agentOf(QUEUE), agentOf(STORAGE)], [QUEUE, STORAGE]);
    await waitFor(() => expect(begun()).toEqual([apply(QUEUE), apply(STORAGE), apply(PAGE)]));
    await now([agentOf(QUEUE), agentOf(STORAGE), agentOf(PAGE)], [QUEUE, STORAGE, PAGE]);
    await waitFor(() => expect(main().queryByText(/正在開第/)).toBeNull());
    expect(main().queryByRole("alert")).toBeNull();
    expect(begun()).toHaveLength(3);
  });

  it("離開看板仍然繼續", async () => {
    const { begun, now } = await startThree();
    await now([agentOf(QUEUE)]);
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await now([agentOf(QUEUE)], [QUEUE]);
    await waitFor(() => expect(begun()).toEqual([apply(QUEUE), apply(STORAGE)]));
    await userEvent.click(screen.getByRole("button", { name: "離開設定" }));
    expect(await progress("正在開第 2 個，共 3 個")).toBeTruthy();
  });

  it("排在後面的已經有別的 agent 在做：跳過它", async () => {
    const { begun, now } = await startThree();
    const other = agentOf(STORAGE, { address: "t30a" });
    await now([agentOf(QUEUE), other]);
    await now([agentOf(QUEUE), other], [QUEUE]);
    await waitFor(() => expect(begun()).toEqual([apply(QUEUE), apply(PAGE)]));
  });
});

describe("停下來", () => {
  it("那個 agent 還沒建好就結束了：不再開，寫出是哪一個、哪些還沒開工", async () => {
    const { app, begun, now, after3s } = await startThree();
    await now([agentOf(QUEUE)], [QUEUE]);
    await waitFor(() => expect(begun()).toHaveLength(2));
    await now([agentOf(QUEUE), agentOf(STORAGE)], [QUEUE]);
    await after3s();
    await now([agentOf(QUEUE)], [QUEUE]);
    const text = (await stopped()).textContent;
    expect(text).toContain(`${STORAGE} 沒有建好 worktree`);
    expect(text).toContain("它的 agent 已經結束");
    expect(text).toContain(`還沒開工：${PAGE}`);
    expect(begun()).toHaveLength(2);
    await app.expectAccessible();
    await userEvent.click(main().getByRole("button", { name: "關閉說明" }));
    expect(main().queryByRole("alert")).toBeNull();
    // 沒開成的可以再按。
    expect(within(cardOf(PAGE)).getByRole<HTMLButtonElement>("button", { name: /開工$/ }).disabled).toBe(false);
  });

  it("開不起來：說明原因，後面的不開", async () => {
    const { begun } = await startThree({ start_agent: () => Promise.reject({ kind: "folderMissing" }) });
    expect(await screen.findByText("找不到這個資料夾")).toBeTruthy();
    const text = (await stopped()).textContent;
    expect(text).toContain(`${QUEUE} 沒有開起來`);
    expect(text).toContain(`還沒開工：${STORAGE}、${PAGE}`);
    expect(begun()).toHaveLength(1);
  });

  it("hc 斷線時清單是空的，不算結束；接回來之後繼續", async () => {
    const { app, begun, now, after3s } = await startThree();
    await now([agentOf(QUEUE)]);
    await after3s();
    await app.send(herdState({ connection: { state: "notRunning" } as never, projects: [] }));
    await now([agentOf(QUEUE)], [QUEUE]);
    await waitFor(() => expect(begun()).toEqual([apply(QUEUE), apply(STORAGE)]));
  });

  it("斷線的時候 worktree 建好了：接回來才開下一個，不會以開不起來停下", async () => {
    const { app, backend, begun, now } = await startThree();
    await now([agentOf(QUEUE)]);
    const projects = [project("acme-web")];
    await app.send(herdState({ connection: { state: "notRunning", version: null }, projects }));
    backend.board = flow([built(QUEUE), change(STORAGE), change(PAGE)]);
    await app.sendWorkChanged("acme-web");
    await act(async () => {});
    expect(begun()).toHaveLength(1);
    await now([agentOf(QUEUE)], [QUEUE]);
    await waitFor(() => expect(begun()).toEqual([apply(QUEUE), apply(STORAGE)]));
  });

  it("斷線與電腦睡眠的時間不算在 5 分鐘裡", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app, now } = await startThree();
    await now([agentOf(QUEUE)]);
    await app.send(herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] }));
    await act(() => vi.advanceTimersByTimeAsync(10 * 60_000));
    await now([agentOf(QUEUE)]);
    expect(main().queryByRole("alert")).toBeNull();
    // 睡著時計時器與單調時鐘都停著，只有時刻往前跳。
    vi.setSystemTime(Date.now() + 60 * 60_000);
    await now([agentOf(QUEUE, { state: "blocked", waiting: "question" })]);
    await now([agentOf(QUEUE)]);
    await act(() => vi.advanceTimersByTimeAsync(1000));
    expect(main().queryByRole("alert")).toBeNull();
  });

  it("專案移出清單：停下來；之後再加回來，不會自己接著開", async () => {
    const { app, begun, now } = await startThree();
    await now([agentOf(QUEUE)]);
    await app.send(herdState({ projects: [] }));
    await now([agentOf(QUEUE)], [QUEUE]);
    await openProject();
    expect((await stopped()).textContent).toContain(`還沒開工：${STORAGE}、${PAGE}`);
    expect(begun()).toHaveLength(1);
  });

  it("5 分鐘沒有建好：停下來，已經開的不關；等使用者回答的時間不算", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app, begun, now } = await startThree();
    const minutes = (n: number) => act(() => vi.advanceTimersByTimeAsync(n * 60_000));
    await now([agentOf(QUEUE)]);
    await minutes(3);
    await now([agentOf(QUEUE, { state: "blocked", waiting: "question" })]);
    await minutes(10);
    await now([agentOf(QUEUE)]);
    await minutes(1);
    expect(main().queryByRole("alert")).toBeNull();
    await minutes(1.1);
    const text = (await stopped()).textContent;
    expect(text).toContain(`${QUEUE} 沒有建好 worktree`);
    expect(text).toContain("等了 5 分鐘");
    expect(begun()).toHaveLength(1);
    expect(app.calls("close_agents")).toEqual([]);
  });

  it("按「停止」：不再開，寫出哪些還沒開工，已經開的不關", async () => {
    const { app, begun, now } = await startThree();
    await now([agentOf(QUEUE)]);
    await userEvent.click(main().getByRole("button", { name: "停止" }));
    const text = (await stopped()).textContent;
    expect(text).toContain("已停止全部開工");
    expect(text).toContain(`還沒開工：${STORAGE}、${PAGE}`);
    await now([agentOf(QUEUE)], [QUEUE]);
    expect(begun()).toHaveLength(1);
    expect(app.calls("close_agents")).toEqual([]);
    // 還有兩個能開工，可以重新開始。
    expect(all(2)).toBeTruthy();
  });

  it("agent 還沒開好就按「停止」：開好之後不接著開", async () => {
    let open = (_: string) => {};
    const { begun, now } = await startThree({ start_agent: () => new Promise((done) => (open = done)) });
    await userEvent.click(main().getByRole("button", { name: "停止" }));
    await act(async () => open("t18k"));
    await now([agentOf(QUEUE)], [QUEUE]);
    expect(begun()).toHaveLength(1);
    expect(await group("acme-web")).toBeTruthy();
  });
});
