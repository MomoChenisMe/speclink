// 從看板把工作交給 agent：開工、下一步、其他技能與討論。會做什麼、交給誰的規則見 panelRules.test.ts。
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nProvider, type ChangeItem } from "@speclink/ui";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Board } from "../board";
import { StartWork } from "../components/StartWork";
import type { Row } from "../herdState";
import { APP_MESSAGES } from "../i18n/messages";
import type { Plan, StartChoice } from "../panelRules";
import { main } from "./fakeTerminals";
import { agentList, board, herdState, project, row, work } from "./openApp";
import { agentsOn, cardOf, change, coded, column, COPY, flow, openBoard, openCardMenu, ready, ROOT, stamped, started, talk } from "./openBoard";

const DISPLAY = { bg: "#ffffff", fg: "#1f2328", cursor: "#1f2328", cell: [1, 1] };

/** 正在做 `name` 的 agent；沒有指定時做完了。 */
const doing = (name: string, address = "t18k", extra: Partial<Row> = {}) =>
  row({ address, state: "done", work: work({ change: name, skill: "speclink-apply" }), ...extra });

const card = (name: string) => within(cardOf(name));
/** 卡片上的按鈕；名稱前面可能有 agent 的種類。 */
const button = (name: string, label: string) =>
  card(name).getByRole<HTMLButtonElement>("button", { name: new RegExp(`(^| )${label}$`) });
const noButton = (name: string, label: string) =>
  expect(card(name).queryByRole("button", { name: new RegExp(`(^| )${label}$`) })).toBeNull();
const press = (name: string, label: string) => userEvent.click(button(name, label));
/** 按鈕會送給誰：滑鼠提示與無障礙說明要相同，有標誌的是會開新的。 */
const goesTo = (one: HTMLElement) => {
  expect(document.getElementById(one.getAttribute("aria-describedby")!)!.textContent).toBe(one.title);
  return [one.title, within(one).queryByRole("img")?.getAttribute("alt") ?? null];
};
/** 選單裡要交給 agent 的項目。 */
const skillsIn = (menu: Awaited<ReturnType<typeof openCardMenu>>) =>
  menu.getAllByRole("menuitem").filter((one) => !["更多技能", "看整頁詳情", "退回提案中"].includes(one.textContent!));
const item = (menu: Awaited<ReturnType<typeof openCardMenu>>, label: string) =>
  menu.getAllByRole("menuitem").find((one) => one.textContent!.startsWith(label))!;

/** 開好 3 秒之後，後端回答它有沒有一開就以錯誤結束。 */
const after3s = () => {
  let answer = (_: boolean) => {};
  return {
    wait: () => new Promise<boolean>((done) => (answer = done)),
    say: (failed: boolean) => act(async () => answer(failed)),
  };
};

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("從卡片開工", () => {
  it("沒有開 worktree 流程：在主資料夾開新的 agent，主區仍是看板", async () => {
    const { app, setRows, terminals } = await openBoard(board([change("improve-rate-limit")]), [], {
      start_agent: () => "t18k",
    });
    await press("improve-rate-limit", "開工");
    expect(app.calls("start_agent")).toEqual([
      {
        start: {
          project: ROOT,
          agent: "claude",
          prompt: "/speclink-apply improve-rate-limit",
          folder: ROOT,
          work: { change: "improve-rate-limit", skill: "apply" },
          display: DISPLAY,
        },
      },
    ]);
    expect(button("improve-rate-limit", "開工中").disabled).toBe(true);
    await app.expectAccessible();

    await setRows([doing("improve-rate-limit", "t18k", { state: "working", step: { kind: "skill", skill: "speclink-apply" } })]);
    expect(agentsOn("improve-rate-limit")).toEqual(["t18k"]);
    expect(card("improve-rate-limit").getByText("實作")).toBeTruthy();
    noButton("improve-rate-limit", "開工中");
    expect(column("proposed")).toBeTruthy();
    expect(terminals.opened).toHaveLength(0);
  });

  it.each([
    ["預設的那一種", agentList({}, { default: "codex" }), "Codex"],
    ["預設的沒有技能：第一個有技能的", agentList({ claude: { installed: false } }, { default: "antigravity" }), "Codex"],
  ])("按鈕上是會開的 agent 的圖示：%s", async (_, list, name) => {
    await openBoard(board([change("bulk-export")]), [], { list_agents: () => list });
    expect(within(await waitFor(() => button("bulk-export", "開工"))).getByRole("img", { name })).toBeTruthy();
  });

  it.each<[string, ChangeItem, Row[]]>([
    ["前面的變更還沒封存", change("bulk-export", { wave: 2, blockedBy: ["add-sso-login"] }), []],
    ["程式任務都做完了", started("bulk-export", 7, coded), []],
    ["來源的討論重新定案", change("bulk-export", { restaleFrom: ["export-plan"] }), []],
    ["已經有 agent 在做", started("bulk-export"), [doing("bulk-export")]],
  ])("沒有「開工」：%s", async (_, one, rows) => {
    await openBoard(flow([one]), rows);
    noButton("bulk-export", "開工");
  });

  it("資料夾不見了：卡片恢復原狀，並說明原因", async () => {
    await openBoard(board([change("bulk-export")]), [], { start_agent: () => Promise.reject({ kind: "folderMissing" }) });
    await press("bulk-export", "開工");
    expect(await screen.findByText("找不到這個資料夾")).toBeTruthy();
    expect(button("bulk-export", "開工").disabled).toBe(false);
    expect(agentsOn("bulk-export")).toEqual([]);
  });

  it("連按兩次：只開一個", async () => {
    const { app } = await openBoard(board([change("bulk-export")]), [], { start_agent: () => "t18k" });
    const start = button("bulk-export", "開工");
    await act(async () => {
      fireEvent.click(start);
      fireEvent.click(start);
    });
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("前一張還在開，另一張也可以開工", async () => {
    const { app } = await openBoard(flow([change("bulk-export"), change("add-sso-login")]), [], {
      start_agent: () => "t18k",
    });
    for (const name of ["bulk-export", "add-sso-login"]) {
      await press(name, "開工");
      await press(name, "用 worktree");
    }
    expect(app.calls("start_agent")).toHaveLength(2);
  });

  it("主資料夾正在開一個：別張卡片的「主資料夾」不能按，不用等它出現在左欄", async () => {
    const { app } = await openBoard(board([change("bulk-export"), change("add-sso-login")]), [], { start_agent: () => "t18k" });
    await press("bulk-export", "開工");
    expect(button("add-sso-login", "開工").disabled).toBe(true);
    expect(card("add-sso-login").getByText("bulk-export 還沒做完")).toBeTruthy();
    await userEvent.click(button("add-sso-login", "開工"));
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("認得出 agent、還沒回報狀態：頭 3 秒仍是「開工中」，之後才說看不出來", async () => {
    const late = after3s();
    const { setRows } = await openBoard(board([change("bulk-export")]), [], { start_agent: () => "t18k", failed_to_start: late.wait });
    await press("bulk-export", "開工");
    await setRows([doing("bulk-export", "t18k", { state: null })]);
    expect(button("bulk-export", "開工中").disabled).toBe(true);
    await late.say(false);
    noButton("bulk-export", "開工中");
    expect(card("bulk-export").getByText("看不出 t18k 在做什麼，請進入終端機看看。")).toBeTruthy();
  });

  it("終端機開了、agent 還沒起來：一直是「開工中」；滿 3 秒也一樣，直到認得出它", async () => {
    const late = after3s();
    const { setRows } = await openBoard(board([change("bulk-export")]), [], { start_agent: () => "t18k", failed_to_start: late.wait });
    await press("bulk-export", "開工");
    const shell = doing("bulk-export", "t18k", { agent: "terminal", state: null, program: "zsh" });
    await setRows([shell]);
    expect(button("bulk-export", "開工中").disabled).toBe(true);
    noButton("bulk-export", "接著做");
    await late.say(false);
    expect(button("bulk-export", "開工中").disabled).toBe(true);
    await setRows([doing("bulk-export", "t18k", { state: "working" })]);
    noButton("bulk-export", "開工中");
    // 它結束之後可以再開一個。
    await setRows([]);
    expect(button("bulk-export", "開工").disabled).toBe(false);
  });

  it("一開就結束了：說明沒有開起來，可以再按一次", async () => {
    const late = after3s();
    await openBoard(board([change("bulk-export")]), [], { start_agent: () => "t18k", failed_to_start: late.wait });
    await press("bulk-export", "開工");
    await late.say(true);
    expect(await screen.findByText("沒有開起來")).toBeTruthy();
    expect(button("bulk-export", "開工").disabled).toBe(false);
  });
});

describe("開工前選擇在哪裡做", () => {
  it("選「用 worktree」", async () => {
    const { app } = await openBoard(flow([change("bulk-export")]), [], { start_agent: () => "t18k" });
    await press("bulk-export", "開工");
    expect(app.calls("start_agent")).toEqual([]);
    const choices = within(card("bulk-export").getByRole("group", { name: "在哪裡做" }));
    expect(choices.getAllByRole("button").map((one) => one.textContent)).toEqual(["用 worktree", "主資料夾", "取消"]);
    // 剛才按的按鈕換掉了，焦點不能跟著不見。
    expect(document.activeElement).toBe(button("bulk-export", "用 worktree"));
    await app.expectAccessible();
    await press("bulk-export", "用 worktree");
    expect(app.calls("start_agent")[0].start).toMatchObject({
      prompt: "/speclink-apply-with-worktree bulk-export",
      folder: ROOT,
      work: { change: "bulk-export", skill: "apply-with-worktree" },
    });
    expect(button("bulk-export", "開工中").disabled).toBe(true);
  });

  it("選「主資料夾」", async () => {
    const { app } = await openBoard(flow([change("bulk-export")]), [], { start_agent: () => "t18k" });
    await press("bulk-export", "開工");
    await press("bulk-export", "主資料夾");
    expect(app.calls("start_agent")[0].start).toMatchObject({ prompt: "/speclink-apply bulk-export", folder: ROOT });
  });

  it("按「取消」：卡片恢復原狀，沒有開 agent", async () => {
    const { app } = await openBoard(flow([change("bulk-export")]));
    await press("bulk-export", "開工");
    await press("bulk-export", "取消");
    expect(document.activeElement).toBe(button("bulk-export", "開工"));
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("選到一半有 agent 接手、之後又結束：回到「開工」，不自己跳出選項", async () => {
    const { setRows } = await openBoard(flow([change("bulk-export")]));
    await press("bulk-export", "開工");
    await setRows([doing("bulk-export")]);
    noButton("bulk-export", "用 worktree");
    await setRows([]);
    expect(button("bulk-export", "開工").disabled).toBe(false);
    noButton("bulk-export", "用 worktree");
  });

  it("已經有 worktree：不問，直接接續它", async () => {
    const half = started("bulk-export", 5, { worktree: COPY, codeRemaining: 3 });
    const { app } = await openBoard(flow([half]), [], { start_agent: () => "t18k" });
    await press("bulk-export", "開工");
    expect(app.calls("start_agent")[0].start).toMatchObject({
      prompt: "/speclink-apply-with-worktree bulk-export",
      folder: ROOT,
    });
  });
});

// 終端機右邊的看板清單：旁邊的 agent 收得到時，「開工」交給它；規則見 panelRules.test.ts。
describe("「開工」交給現有的 agent", () => {
  const send: Plan = { kind: "send", address: "t21c", text: "/speclink-apply bulk-export", work: { change: "bulk-export", skill: "apply" } };
  const open: Plan = { kind: "new", agent: "claude", text: "", folder: ROOT, work: {} };
  const none = (key: string, name: string): Plan => ({ kind: "none", reason: { key, name } });
  const onStart = vi.fn();
  /** 可以選在哪裡做的「開工」，旁邊寫出會交給誰。 */
  const show = (worktree: Plan, main: Plan) => {
    const choices: StartChoice[] = [{ where: "worktree", plan: { ...worktree } }, { where: "main", plan: { ...main } }];
    onStart.mockClear();
    render(
      <I18nProvider locale="zh-TW" messages={APP_MESSAGES}>
        <StartWork choices={choices} startIn="ask" onStart={onStart} note="always" />
      </I18nProvider>,
    );
  };
  const its = (name: string) => screen.getByRole<HTMLButtonElement>("button", { name });

  it("可以按，沒有標誌，旁邊寫送給誰；選在哪裡做時也寫著", async () => {
    show(send, send);
    expect(within(its("開工")).queryByRole("img")).toBeNull();
    expect(screen.getByText("送給 t21c")).toBeTruthy();
    await userEvent.click(its("開工"));
    expect([its("用 worktree").disabled, its("主資料夾").disabled]).toEqual([false, false]);
    expect(document.activeElement).toBe(its("用 worktree"));
    expect(screen.getByText("送給 t21c")).toBeTruthy();
    await userEvent.click(its("主資料夾"));
    expect(onStart.mock.calls).toEqual([[send, "主資料夾"]]);
  });

  it("主資料夾有人在做：另一種仍然寫送給誰", async () => {
    show(send, none("work.occupied", "add-sso-login"));
    await userEvent.click(its("開工"));
    expect([its("用 worktree").disabled, its("主資料夾").disabled]).toEqual([false, true]);
    expect(screen.getByText("送給 t21c")).toBeTruthy();
    expect(screen.getByText("add-sso-login 還沒做完")).toBeTruthy();
  });

  it("要開新的：帶標誌，旁邊寫開新的 agent", async () => {
    show(open, open);
    expect(within(its("Claude Code 開工")).getByRole("img", { name: "Claude Code" })).toBeTruthy();
    expect(screen.getByText("開新的 agent")).toBeTruthy();
    await userEvent.click(its("Claude Code 開工"));
    expect(screen.getByText("開新的 agent")).toBeTruthy();
  });

  it("它正在啟動：停用，並寫出原因", () => {
    show(none("work.startingUp", "t21c"), none("work.startingUp", "t21c"));
    expect(its("開工").disabled).toBe(true);
    expect(document.getElementById(its("開工").getAttribute("aria-describedby")!)!.textContent).toBe("t21c 正在啟動");
  });
});

describe("主資料夾一次只做一個變更", () => {
  const both = [started("improve-search-ranking"), change("add-export-queue")];
  const applying = doing("improve-search-ranking", "t17p", { state: "working" });
  const occupied = "improve-search-ranking 還沒做完";

  it("有人在做：「主資料夾」不能按，旁邊寫出是哪一個；「用 worktree」可以按", async () => {
    const { app } = await openBoard(flow(both), [applying]);
    await press("add-export-queue", "開工");
    expect(button("add-export-queue", "主資料夾").disabled).toBe(true);
    expect(card("add-export-queue").getByText(occupied)).toBeTruthy();
    expect(button("add-export-queue", "用 worktree").disabled).toBe(false);
    await app.expectAccessible();
  });

  it("不用 worktree 的專案：「開工」不能按，寫出同樣的原因", async () => {
    await openBoard(board(both), [applying]);
    expect(button("add-export-queue", "開工").disabled).toBe(true);
    expect(card("add-export-queue").getByText(occupied)).toBeTruthy();
  });

  it("做完之後，那個 agent 還開著也可以按", async () => {
    const done = [started("improve-search-ranking", 8, ready), both[1]];
    await openBoard(flow(done), [{ ...applying, state: "done" }]);
    await press("add-export-queue", "開工");
    expect(button("add-export-queue", "主資料夾").disabled).toBe(false);
  });
});

describe("選好按「開工」時在哪裡做", () => {
  const openAgents = async () => {
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await userEvent.click(await screen.findByRole("button", { name: "Agent" }));
    return main().findByRole<HTMLElement>("combobox", { name: "按「開工」時在哪裡做" });
  };
  const choose = async (label: string) => {
    await userEvent.click(await openAgents());
    await userEvent.click(await screen.findByRole("option", { name: label }));
  };
  const back = () => userEvent.click(screen.getByRole("button", { name: "離開設定" }));

  it("預設每次問；換成「worktree」之後立刻生效，不再問", async () => {
    const { app } = await openBoard(flow([change("bulk-export")]), [], { start_agent: () => "t18k" });
    expect((await openAgents()).textContent).toBe("每次問我");
    await back();
    await choose("worktree");
    expect(app.calls("set_start_in")).toEqual([{ value: "worktree" }]);
    await app.expectAccessible();
    await back();
    await waitFor(() => button("bulk-export", "開工"));
    await press("bulk-export", "開工");
    expect(app.calls("start_agent")[0].start).toMatchObject({ prompt: "/speclink-apply-with-worktree bulk-export" });
  });

  it("沒有存好：恢復成原本的，並說明原因", async () => {
    await openBoard(flow([]), [], { set_start_in: () => Promise.reject("error.settingsUnreadable") });
    await choose("主資料夾");
    expect(await screen.findByText("設定檔讀不出來，這次沒有更動它")).toBeTruthy();
    await back();
    expect((await openAgents()).textContent).toBe("每次問我");
  });

  it("固定用主資料夾：直接開；有人在做時不開，寫出是哪一個並提供「用 worktree」", async () => {
    const { app, setRows } = await openBoard(
      flow([started("improve-search-ranking"), change("add-export-queue")]),
      [doing("improve-search-ranking", "t17p", { state: "working" })],
      { start_agent: () => "t18k" },
      { startIn: "main" },
    );
    await press("add-export-queue", "開工");
    expect(app.calls("start_agent")).toEqual([]);
    expect(card("add-export-queue").getByText("improve-search-ranking 還沒做完")).toBeTruthy();
    expect(button("add-export-queue", "用 worktree").disabled).toBe(false);
    await press("add-export-queue", "取消");
    await setRows([]);
    await press("add-export-queue", "開工");
    expect(app.calls("start_agent")[0].start).toMatchObject({ prompt: "/speclink-apply add-export-queue" });
  });

  it("專案沒有開 worktree 流程：固定用 worktree 時也在主資料夾做", async () => {
    const { app } = await openBoard(board([change("bulk-export")]), [], { start_agent: () => "t18k" }, { startIn: "worktree" });
    await press("bulk-export", "開工");
    expect(app.calls("start_agent")[0].start).toMatchObject({ prompt: "/speclink-apply bulk-export" });
  });
});

describe("沒有技能時不送出", () => {
  it("開工：說明是哪個專案、哪一種 agent，附上可以複製的指令", async () => {
    const { app } = await openBoard(board([change("bulk-export")]), [], {
      list_agents: () => agentList({}, { default: "codex" }),
      start_agent: () => Promise.reject({ kind: "skillMissing", agent: "codex" }),
    });
    const copied = vi.fn(async () => {});
    vi.stubGlobal("navigator", { userAgent: navigator.userAgent, clipboard: { writeText: copied } });
    await press("bulk-export", "開工");
    const title = await screen.findByText("acme-web 沒有 Codex 的 Speclink 技能");
    const notice = title.closest<HTMLElement>("[data-sonner-toast]")!;
    expect(notice.textContent).toContain(".speclink.yaml 的 tools 加上 codex");
    await userEvent.click(within(notice).getByRole("button", { name: "複製指令" }));
    expect(copied).toHaveBeenCalledWith("speclink update");
    await app.expectAccessible();
  });

  it("下一步：同樣的說明", async () => {
    await openBoard(board([started("bulk-export", 7, coded)]), [doing("bulk-export")], {
      send_work: () => Promise.reject({ kind: "skillMissing", agent: "claude" }),
    });
    await press("bulk-export", "品質關卡");
    expect(await screen.findByText("acme-web 沒有 Claude Code 的 Speclink 技能")).toBeTruthy();
  });
});

describe("卡片上的下一步", () => {
  it("看得出會不會開新的：開新的帶標誌，送給現有的沒有；送給誰寫在提示裡", async () => {
    const { app } = await openBoard(
      flow([started("add-sso-login", 7, coded), started("bulk-export", 7, coded), change("add-team-invites")]),
      [doing("bulk-export")],
    );
    expect(goesTo(button("add-sso-login", "品質關卡"))).toEqual(["開新的 Claude Code", "Claude Code"]);
    expect(goesTo(button("bulk-export", "品質關卡"))).toEqual(["送給 t18k", null]);
    expect(goesTo(button("add-team-invites", "開工"))).toEqual(["開新的 Claude Code", "Claude Code"]);
    // 卡片上看不到這句話：有的話是藏起來、只給無障礙說明用的。
    for (const text of ["開新的 Claude Code", "送給 t18k"]) {
      for (const one of main().getAllByText(text)) expect(one.hidden).toBe(true);
    }
    await app.expectAccessible();
  });

  it("原因仍寫在卡片上：出錯、剛送出與在等誰都看得見", async () => {
    await openBoard(board([started("bulk-export", 7, coded), change("add-export-queue")]), [
      doing("bulk-export", "t18k", { state: "error" }),
    ]);
    const seen = (name: string, text: string | RegExp) => expect(card(name).getByText(text).closest("[hidden]")).toBeNull();
    seen("bulk-export", "t18k 遇到錯誤停下來了，請進入終端機處理。");
    seen("add-export-queue", /還沒做完$/);
  });

  it.each<[string, ChangeItem, string, string, string]>([
    ["討論重新定案", change("bulk-export", { restaleFrom: ["export-plan"] }), "更新文件", "/speclink-ingest", "ingest"],
    ["停下來了", started("bulk-export"), "接著做", "/speclink-apply", "apply"],
    ["在 worktree 裡做完了", started("bulk-export", 7, { ...coded, worktree: COPY }), "合併", "/speclink-worktree-merge", "worktree-merge"],
    ["還沒有兩個有效的章", started("bulk-export", 7, coded), "品質關卡", "/speclink-quality", "quality"],
    ["兩個章都有效", started("bulk-export", 8, { ...ready, ...stamped }), "封存並提交", "/speclink-archive + /speclink-commit", "archive+commit"],
  ])("%s", async (_, one, label, command, skill) => {
    const { app } = await openBoard(board([one]), [doing("bulk-export")]);
    expect(goesTo(button("bulk-export", label))).toEqual(["送給 t18k", null]);
    await press("bulk-export", label);
    expect(app.calls("send_work")).toEqual([
      { project: ROOT, address: "t18k", text: `${command} bulk-export`, work: { change: "bulk-export", skill } },
    ]);
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("旁邊有閒著的 agent：開新的，不送給它", async () => {
    const { app, terminals } = await openBoard(
      board([started("cleanup-api-errors", 7, coded)]),
      [row({ address: "t21c", state: "idle" })],
      { start_agent: () => "t22d" },
    );
    expect(goesTo(button("cleanup-api-errors", "品質關卡"))).toEqual(["開新的 Claude Code", "Claude Code"]);
    await press("cleanup-api-errors", "品質關卡");
    expect(app.calls("start_agent")[0].start).toMatchObject({
      prompt: "/speclink-quality cleanup-api-errors",
      folder: ROOT,
      work: { change: "cleanup-api-errors", skill: "quality" },
    });
    expect(app.calls("send_work")).toEqual([]);
    expect(terminals.opened).toHaveLength(0);
    // 開好之前不能再按。
    expect(card("cleanup-api-errors").getByRole<HTMLButtonElement>("button", { name: "正在開 agent" }).disabled).toBe(true);
  });

  it.each<[string, Partial<Row>]>([
    ["在工作中", { state: "working" }],
    ["在等使用者", { state: "blocked", waiting: "question" }],
  ])("那個 agent %s：沒有按鈕", async (_, extra) => {
    const { app } = await openBoard(board([started("bulk-export", 7, coded)]), [doing("bulk-export", "t18k", extra)]);
    noButton("bulk-export", "品質關卡");
    await app.expectAccessible();
  });

  it.each([
    ["開始做別的事", { kind: "busy" }, "它剛開始做別的事。等它做完再按一次。"],
    ["開始等使用者", { kind: "blocked" }, "t18k 在等你回答，請進入終端機回答。"],
    ["已經結束", { kind: "failed", reason: "error.terminalGone" }, "這個終端機已經結束"],
    ["離開了專案的資料夾", { kind: "failed", reason: "work.away" }, "這個 agent 不在專案的資料夾裡，沒有送出"],
  ])("按下的瞬間它%s：說明沒有送出", async (_, problem, why) => {
    await openBoard(board([started("bulk-export", 7, coded)]), [doing("bulk-export")], {
      send_work: () => Promise.reject(problem),
    });
    await press("bulk-export", "品質關卡");
    expect(await screen.findByText("t18k 沒有收到「品質關卡」")).toBeTruthy();
    expect(screen.getByText(why)).toBeTruthy();
    expect(button("bulk-export", "品質關卡").disabled).toBe(false);
  });

  it.each<[string, Partial<Row>, string]>([
    ["出錯停下來", { state: "error" }, "t18k 遇到錯誤停下來了，請進入終端機處理。"],
    ["沒有回報狀態", { state: null }, "看不出 t18k 在做什麼，請進入終端機看看。"],
  ])("那個 agent %s：沒有按鈕，寫出原因", async (_, extra, why) => {
    await openBoard(board([started("bulk-export", 7, coded)]), [doing("bulk-export", "t18k", extra)]);
    noButton("bulk-export", "品質關卡");
    expect(card("bulk-export").getByText(why)).toBeTruthy();
    for (const one of skillsIn(await openCardMenu("bulk-export"))) expect(one.textContent).toContain(why);
  });

  it("送出之後、狀態改變之前不能再按；它一直沒有開始時恢復", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app } = await openBoard(board([started("bulk-export", 7, coded)]), [doing("bulk-export")]);
    const quality = button("bulk-export", "品質關卡");
    await act(async () => {
      fireEvent.click(quality);
      fireEvent.click(quality);
    });
    expect(app.calls("send_work")).toHaveLength(1);
    expect(quality.disabled).toBe(true);
    await act(() => vi.advanceTimersByTimeAsync(5000));
    expect(quality.disabled).toBe(false);
  });

  it("沒有可以開的 agent：不能按，寫出原因", async () => {
    await openBoard(board([started("bulk-export", 7, coded)]), [], { list_agents: () => agentList({}, { agents: [] }) });
    await waitFor(() => expect(button("bulk-export", "品質關卡").disabled).toBe(true));
    expect(card("bulk-export").getByText("找不到有 speclink 技能的 agent")).toBeTruthy();
  });
});

describe("其他技能放在卡片選單", () => {
  it("只跑審查：送給正在做的 agent", async () => {
    const { app } = await openBoard(board([started("add-sso-login", 7, coded)]), [doing("add-sso-login")]);
    const menu = await openCardMenu("add-sso-login");
    expect(menu.queryByText("品質關卡")).toBeNull();
    await app.expectAccessible({ menuOpen: true });
    await userEvent.click(item(menu, "審查"));
    expect(app.calls("send_work")).toEqual([
      { project: ROOT, address: "t18k", text: "/speclink-review add-sso-login", work: { change: "add-sso-login", skill: "review" } },
    ]);
  });

  it("被擋住的變更：「實作」不能按，寫出在等哪些；「檢查文件」可以", async () => {
    await openBoard(board([change("add-export-page", { wave: 2, blockedBy: ["add-export-queue", "add-export-storage"] })]));
    const menu = await openCardMenu("add-export-page");
    expect(item(menu, "實作").getAttribute("aria-disabled")).toBe("true");
    expect(item(menu, "實作").textContent).toContain("要等 add-export-queue、add-export-storage 封存");
    expect(item(menu, "檢查文件").getAttribute("aria-disabled")).toBeNull();
  });

  it.each<[Partial<Row>, string]>([
    [{ state: "working" }, "t18k 還在做事"],
    [{ state: "blocked", waiting: "question" }, "t18k 在等你回答"],
  ])("正在做的 agent 不能收：每一項都停用並寫出原因", async (extra, why) => {
    await openBoard(board([started("bulk-export")]), [doing("bulk-export", "t18k", extra)]);
    // 前三項是 agent 自己的。
    const items = skillsIn(await openCardMenu("bulk-export", "t18k")).slice(3);
    expect(items.length).toBeGreaterThan(3);
    for (const one of items) {
      expect(one.getAttribute("aria-disabled")).toBe("true");
      expect(one.textContent).toContain(why);
    }
  });
});

it("剛送出一步：選單裡的每一項都停用，寫出在等它開始", async () => {
  await openBoard(board([started("bulk-export", 7, coded)]), [doing("bulk-export")]);
  await press("bulk-export", "品質關卡");
  const menu = await openCardMenu("bulk-export");
  expect(item(menu, "審查").getAttribute("aria-disabled")).toBe("true");
  expect(item(menu, "審查").textContent).toContain("剛送出，等 t18k 開始");
});

describe("agent 在 worktree 裡", () => {
  const open = () =>
    openBoard(board([started("bulk-export", 7, { ...coded, worktree: COPY })]), [doing("bulk-export", "t18k", { folder: COPY.path })], {
      start_agent: () => "t20b",
    });

  it("按「合併」：在主資料夾開新的，不送給它", async () => {
    const { app } = await open();
    await press("bulk-export", "合併");
    expect(app.calls("start_agent")[0].start).toMatchObject({
      folder: ROOT,
      prompt: "/speclink-worktree-merge bulk-export",
      work: { change: "bulk-export", skill: "worktree-merge" },
    });
    expect(app.calls("send_work")).toEqual([]);
  });

  it("剛送出一步：要開新的「合併」也停用", async () => {
    const { app } = await open();
    await userEvent.click(item(await openCardMenu("bulk-export"), "審查"));
    expect(app.calls("send_work")).toHaveLength(1);
    expect(button("bulk-export", "合併").disabled).toBe(true);
    expect(card("bulk-export").getByText("剛送出，等 t18k 開始")).toBeTruthy();
  });
});

describe("從看板開始討論", () => {
  const discuss = () => within(column("discussions")).getByRole<HTMLButtonElement>("button", { name: "開始討論" });

  it("「＋」在數量右邊，用討論欄的顏色", async () => {
    await openBoard(board());
    expect(within(column("discussions")).getByTestId("column-count").compareDocumentPosition(discuss()) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(discuss().querySelector("svg")!.getAttribute("class")).toContain("text-stage-discussion");
  });

  it("按「＋」：開新的 agent，主區換成它的終端機", async () => {
    const { app, setRows, terminals } = await openBoard(board(), [], { start_agent: () => "t20b" });
    await userEvent.click(discuss());
    expect(app.calls("start_agent")[0].start).toMatchObject({
      agent: "claude",
      prompt: "/speclink-discuss",
      folder: ROOT,
      work: { skill: "discuss" },
    });
    expect([discuss().disabled, discuss().getAttribute("aria-busy")]).toEqual([true, "true"]);
    await setRows([row({ address: "t20b", work: work({ skill: "speclink-discuss" }) })]);
    await terminals.ready("t20b");
  });

  it("沒有技能，或沒有可以開的 agent：說明原因", async () => {
    let list = agentList();
    const { app } = await openBoard(board(), [], {
      list_agents: () => list,
      start_agent: () => Promise.reject({ kind: "skillMissing", agent: "claude" }),
    });
    await userEvent.click(discuss());
    expect(await screen.findByText("acme-web 沒有 Claude Code 的 Speclink 技能")).toBeTruthy();
    list = agentList({}, { agents: [] });
    // 打開設定的 Agent 頁時會重讀清單。
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await userEvent.click(await screen.findByRole("button", { name: "Agent" }));
    await userEvent.click(screen.getByRole("button", { name: "離開設定" }));
    await userEvent.click(await waitFor(discuss));
    expect(await screen.findByText("找不到有 speclink 技能的 agent")).toBeTruthy();
    expect(app.calls("start_agent")).toHaveLength(1);
  });
});

describe("從討論寫提案", () => {
  const plan = (extra = {}) => board([], { discussions: { active: [talk("bulk-export-plan", { status: "concluded", ...extra })], archived: [] } });
  const talking = (extra: Partial<Row> = {}) =>
    row({ address: "t20b", state: "idle", work: work({ discussion: "bulk-export-plan", skill: "speclink-discuss" }), ...extra });

  it("當初的 agent 還開著：送給它", async () => {
    const { app } = await openBoard(plan(), [talking()]);
    expect(goesTo(button("bulk-export-plan", "寫提案"))).toEqual(["送給 t20b", null]);
    await press("bulk-export-plan", "寫提案");
    expect(app.calls("send_work")).toEqual([
      {
        project: ROOT,
        address: "t20b",
        text: "/speclink-propose --from-discussion bulk-export-plan",
        work: { discussion: "bulk-export-plan", skill: "propose" },
      },
    ]);
  });

  it("已經關掉：開新的，主區停在看板", async () => {
    const { app, setRows, terminals } = await openBoard(plan(), [], { start_agent: () => "t22d" });
    await press("bulk-export-plan", "寫提案");
    expect(app.calls("start_agent")[0].start).toMatchObject({
      prompt: "/speclink-propose --from-discussion bulk-export-plan",
      work: { discussion: "bulk-export-plan", skill: "propose" },
    });
    expect(card("bulk-export-plan").getByRole<HTMLButtonElement>("button", { name: "正在開 agent" }).disabled).toBe(true);
    await setRows([talking({ address: "t22d", state: "working" })]);
    expect(agentsOn("bulk-export-plan")).toEqual(["t22d"]);
    expect(terminals.opened).toHaveLength(0);
  });

  it("保留在途、還有刀沒轉出：卡片上有「寫提案」", async () => {
    const kept = { status: "promoted", hold: true, promotedTo: ["add-export-queue"] } as const;
    const { app } = await openBoard({
      ...plan(kept),
      unpromotedCuts: [{ discussion: "bulk-export-plan", unpromoted: ["add-export-page"] }] as unknown as Board["unpromotedCuts"],
    }, [], { start_agent: () => "t22d" });
    await press("bulk-export-plan", "寫提案");
    expect(app.calls("start_agent")[0].start).toMatchObject({ prompt: "/speclink-propose --from-discussion bulk-export-plan" });
  });

  it("還在談的是「繼續討論」；那個 agent 在忙時沒有按鈕", async () => {
    const { app, setRows } = await openBoard(plan({ status: "open" }), [talking()]);
    noButton("bulk-export-plan", "寫提案");
    await press("bulk-export-plan", "繼續討論");
    expect(app.calls("send_work")[0]).toMatchObject({ text: "/speclink-discuss bulk-export-plan" });
    await setRows([talking({ state: "working" })]);
    noButton("bulk-export-plan", "繼續討論");
  });
});

describe("把下一步交給 flockbell", () => {
  const offered = (app: Awaited<ReturnType<typeof openBoard>>["app"], path = ROOT) =>
    app.calls("offer_steps").filter(({ project }) => project === path).map(({ steps }) => steps);
  const merge = {
    address: "t18k",
    change: "bulk-export",
    stage: "in-progress",
    completed: 7,
    total: 8,
    label: "合併",
    text: "/speclink-worktree-merge bulk-export",
  };
  const built = (done = 7) => board([started("bulk-export", done, { ...coded, completedTasks: done, worktree: COPY })]);

  it("附上算出它時的階段與任務數；agent 在忙時也先給，換了一步才再給一次", async () => {
    const { app, backend, setRows } = await openBoard(built(), [doing("bulk-export", "t18k", { state: "working" })]);
    await waitFor(() => expect(offered(app)).toEqual([[merge]]));
    await setRows([doing("bulk-export")]);
    expect(offered(app)).toHaveLength(1);
    backend.board = board([started("bulk-export", 8, ready)]);
    await app.sendWorkChanged("acme-web");
    await waitFor(() => expect(offered(app)).toHaveLength(2));
    expect(offered(app)[1]).toEqual([
      { ...merge, stage: "ready", completed: 8, label: "品質關卡", text: "/speclink-quality bulk-export" },
    ]);
  });

  it("不在主區的專案也給；沒有標記變更的 agent 沒有", async () => {
    const { app } = await openBoard(built(), [], {});
    expect(offered(app)).toEqual([]);
    await app.send(
      herdState({
        projects: [
          project("acme-web", [row({ address: "t21c", state: "idle", folder: COPY.path })]),
          project("acme-api", [doing("bulk-export", "t18k", { folder: "/work/acme-api" })]),
        ],
      }),
    );
    await waitFor(() => expect(offered(app, "/work/acme-api")).toEqual([[merge]]));
    expect(offered(app)).toEqual([]);
  });

  it("要開新的 agent 才能做的那一步不給", async () => {
    const { app } = await openBoard(built(), [doing("bulk-export", "t18k", { folder: COPY.path })]);
    expect(goesTo(button("bulk-export", "合併"))[0]).toBe("開新的 Claude Code");
    await waitFor(() => expect(offered(app)).toEqual([[]]));
  });
});
