// 「全部做到封存」：什麼時候出現、開 Claude Code、等它閒置再把那一句放進輸入框。技能怎麼加入見 leadSkill.test.tsx。
import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { emit } from "@tauri-apps/api/event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { LEAD_PROMPT } from "../lead";
import { KNOWS_PASTE, listed, main, pasted, received } from "./fakeTerminals";
import { agentList, board, group, herdState, leadSkillStatus, project, row, select, work } from "./openApp";
import { change, cardOf, openBoard, openProject, ROOT, started, talk } from "./openBoard";

const START = "全部做到封存";
const ENTER = "進入統籌";
const leading = { work: work({ skill: "herdr-speclink-lead" }), step: { kind: "skill", skill: "herdr-speclink-lead" } } as const;
/** 標成統籌者的 Claude Code。 */
const lead = (extra: Partial<Row> = {}) => row({ address: "t18k", state: null, created: 5, ...leading, ...extra });
/** 標籤還在，但執行的是 shell：Claude Code 還沒起來，或已經結束了。 */
const shell = lead({ agent: "terminal", program: "zsh", step: { kind: "text", text: "zsh" } });
const other = row({ address: "t9", state: "idle" });
const three = board([change("add-export-queue"), started("bulk-export"), change("add-sso-login")]);
const cut = { discussion: "export-plan", cut: "1", title: "記錄匯出", changes: ["add-export-log"], unpromoted: ["add-export-log"] };

/** 名稱前面可能有 Claude Code 的標誌。 */
const button = (name = START) => main().queryByRole<HTMLButtonElement>("button", { name: new RegExp(`${name}$`) });
const press = async (name = START) => userEvent.click(await waitFor(() => button(name)!));
const show = (view: string) => userEvent.click(main().getByRole("tab", { name: new RegExp(`^${view}`) }));

/** 打開看板並按下按鈕；`list` 是之後左欄的列。 */
async function begin(rows: Row[] = [other], commands: Parameters<typeof openBoard>[2] = {}) {
  const opened = await openBoard(three, rows, { start_agent: () => "t18k", ...commands });
  await press();
  await waitFor(() => expect(opened.app.calls("start_agent")).toHaveLength(1));
  return opened;
}

/** 新開的出現在清單上，終端機接好了，也分得出貼上的文字。 */
async function appear({ setRows, terminals }: Awaited<ReturnType<typeof begin>>, extra: Partial<Row> = {}) {
  await setRows([other, lead(extra)]);
  await terminals.ready("t18k");
  await terminals.print("t18k", KNOWS_PASTE);
}

const wait = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("按鈕什麼時候出現", () => {
  const header = () => button()!.closest<HTMLElement>("[data-page-header]")!;

  it("有變更還沒封存：看板在搜尋框旁邊", async () => {
    const { app } = await openBoard(three);
    const search = within(header()).getByPlaceholderText("搜尋看板卡片…");
    expect(button()!.compareDocumentPosition(search) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(within(button()!).getByRole("img", { name: "Claude Code" })).toBeTruthy();
    expect(button()!.title).toBe("開一個新的 Claude Code，把要做的事放進輸入框。你看過再按 Enter。");
    await app.expectAccessible();
  });

  it.each(["路線圖", "手動驗收"])("%s的標題列也有", async (view) => {
    const { app } = await openBoard(three);
    await show(view);
    expect(within(header()).getByRole("tab", { name: new RegExp(`^${view}`) }).getAttribute("aria-selected")).toBe("true");
    await app.expectAccessible();
  });

  it("只剩沒轉出的刀：仍然出現；都沒有時不出現", async () => {
    const plan = { active: [talk("export-plan", { concluded: true })], archived: [] };
    const { backend, app } = await openBoard(board([], { discussions: plan, unpromotedCuts: [cut] }));
    expect(button()).toBeTruthy();
    backend.board = board([], { discussions: plan });
    await app.sendChanged("acme-web");
    await waitFor(() => expect(button()).toBeNull());
  });

  it("還沒讀完各專案的 agent：不知道有沒有統籌者，不出現；已經看得到的還是可以進入", async () => {
    const reading = (rows: Row[]) => herdState({ projects: [project("acme-web", rows)], reading: true });
    const { app } = await openBoard(three);
    expect(button()).toBeTruthy();
    await app.send(reading([]));
    expect(button()).toBeNull();
    await app.send(reading([lead()]));
    expect(button(ENTER)).toBeTruthy();
    await app.send(listed([]));
    expect(button()).toBeTruthy();
  });

  it("沒有安裝 Claude Code：不能按，旁邊寫出原因", async () => {
    const list = agentList({ claude: { installed: false } }, { default: "codex" });
    const { app } = await openBoard(three, [], { list_agents: () => list });
    const start = await waitFor(() => button()!);
    expect(start.disabled).toBe(true);
    const why = document.getElementById(start.getAttribute("aria-describedby")!)!;
    expect(why.textContent).toBe("沒有安裝 Claude Code");
    await app.expectAccessible();
  });
});

describe("已經有統籌者", () => {
  it("按下後進入它的終端機，沒有多開，也沒有放進任何文字", async () => {
    const { app, terminals } = await openBoard(three, [other, lead({ address: "t12", state: "working" })]);
    expect(button()).toBeNull();
    expect(button(ENTER)!.title).toContain("t12");
    await press(ENTER);
    await terminals.ready("t12");
    await terminals.print("t12", KNOWS_PASTE);
    await app.send(listed([other, lead({ address: "t12", state: "idle" })]));
    expect(app.calls("start_agent")).toEqual([]);
    expect(received(app)).toBe("");
  });

  it("沒有事情可以統籌時，還是可以進入它；有好幾個時是最早開的那一個", async () => {
    const both = [lead({ address: "t30", created: 9 }), lead({ address: "t12", created: 3 })];
    await openBoard(board(), both);
    expect(button(ENTER)!.title).toContain("t12");
  });

  it("別的專案在統籌、或它的 agent 已經結束只剩終端機：不算", async () => {
    const { app } = await openBoard(three, [shell]);
    expect(button()).toBeTruthy();
    await app.send(herdState({ projects: [project("acme-web"), project("docs-site", [lead()])] }));
    expect(button()).toBeTruthy();
    await openProject("docs-site");
    await waitFor(() => expect(button(ENTER)).toBeTruthy());
  });

  it("它切到專案以外的資料夾：還是它在統籌，不會開出第二個", async () => {
    await openBoard(three, [lead({ state: "working", folder: "/work/playground", away: true, work: work() })]);
    expect(button()).toBeNull();
    expect(button(ENTER)!.title).toContain("t18k");
  });

  it("做完並清掉了自己的標籤：又可以開始", async () => {
    const { setRows } = await openBoard(three, [lead({ state: "working" })]);
    await setRows([lead({ state: "done", work: work(), step: null })]);
    expect(button()).toBeTruthy();
  });
});

describe("開好 Claude Code 並填好那一句", () => {
  it("開在專案的主資料夾，標成統籌者；閒置後那一句在輸入框裡，沒有送出，也只填一次", async () => {
    const opened = await begin();
    const { app, setRows, terminals } = opened;
    const [{ start }] = app.calls("start_agent") as { start: Record<string, unknown> }[];
    expect(start).toEqual({ project: ROOT, agent: "claude", work: { lead: true }, display: expect.anything() });
    // 還沒出現在清單上，不能再按一次。
    expect(button()!.disabled).toBe(true);
    await appear(opened);
    expect(received(app)).toBe("");
    await setRows([other, lead({ state: "idle" })]);
    await waitFor(() => expect(received(app)).toBe(pasted(LEAD_PROMPT)));
    expect(terminals.region("t18k").contains(document.activeElement)).toBe(true);
    await setRows([other, lead({ state: "working" })]);
    await setRows([other, lead({ state: "idle" })]);
    expect(received(app)).toBe(pasted(LEAD_PROMPT));
  });

  it("那一句逐字是規格寫的", () => {
    expect(LEAD_PROMPT).toBe(
      "/goal 用 herdr-speclink-lead 技能，把這個專案還沒封存的變更全部做到封存並提交，討論裡還沒轉出的刀也轉出做完。一律不推送。",
    );
  });

  it("預設的是別種 agent：開的還是 Claude Code", async () => {
    const { app } = await begin([], { list_agents: () => agentList({}, { default: "codex" }) });
    expect(app.calls("start_agent")).toMatchObject([{ start: { agent: "claude" } }]);
  });

  it("專案沒有 Claude Code 用的 Speclink 技能：說明並可以去安裝，之後開別的也不會填", async () => {
    const start_agent = vi.fn().mockRejectedValueOnce({ kind: "skillMissing", agent: "claude" }).mockReturnValue("t21c");
    const { app, setRows, terminals } = await begin([other], { start_agent });
    expect(await screen.findByText("acme-web 沒有 Claude Code 的 Speclink 技能")).toBeTruthy();
    expect(screen.getByRole("button", { name: "到「AI 工具」安裝" })).toBeTruthy();
    expect(button()!.disabled).toBe(false);
    await userEvent.click(within(await group("acme-web")).getByRole("button", { name: "在 acme-web 開新的 agent" }));
    await setRows([other, row({ address: "t21c", state: "idle" })]);
    await terminals.ready("t21c");
    await terminals.print("t21c", KNOWS_PASTE);
    expect(received(app)).toBe("");
  });

  it("正在開別的 agent 時不能按", async () => {
    const { app } = await openBoard(three, [], { start_agent: () => new Promise(() => {}) });
    await userEvent.click(within(await group("acme-web")).getByRole("button", { name: "在 acme-web 開新的 agent" }));
    expect(button()!.disabled).toBe(true);
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  /** 按下之後停在讀技能的狀態，由測試決定什麼時候讀完。 */
  async function pressWhileChecking(commands: Parameters<typeof openBoard>[2] = {}) {
    let isPressed = false;
    let read = () => {};
    const lead_skill_status = () => {
      const status = leadSkillStatus();
      return isPressed ? new Promise((done) => (read = () => done(status))) : status;
    };
    const opened = await openBoard(three, [other], { start_agent: () => "t18k", ...commands, lead_skill_status });
    isPressed = true;
    await press();
    return { ...opened, finish: () => act(async () => read()) };
  }

  it("讀技能的狀態時去看別的 agent：照樣開，但不搶走畫面；進入它之後才填", async () => {
    const opened = await pressWhileChecking();
    const { app, setRows, terminals, finish } = opened;
    await select("t9");
    await finish();
    await waitFor(() => expect(app.calls("start_agent")).toHaveLength(1));
    await setRows([other, lead({ state: "idle" })]);
    await terminals.ready("t9");
    expect(terminals.region("t9").hidden).toBe(false);
    expect(received(app)).toBe("");
    await select("t18k");
    await terminals.ready("t18k");
    await terminals.print("t18k", KNOWS_PASTE);
    await waitFor(() => expect(received(app)).toBe(pasted(LEAD_PROMPT)));
  });

  it("讀技能的狀態時按了「＋」：說明正在開別的，沒有開第二個", async () => {
    const { app, finish } = await pressWhileChecking({ start_agent: () => new Promise(() => {}) });
    await userEvent.click(within(await group("acme-web")).getByRole("button", { name: "在 acme-web 開新的 agent" }));
    await finish();
    expect(await screen.findByText("正在開 agent")).toBeTruthy();
    expect(app.calls("start_agent")).toMatchObject([{ start: {} }]);
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("讀技能的狀態時去看別的，又開了別的 agent：開好之後照樣切到那一個", async () => {
    const { setRows, terminals, finish } = await pressWhileChecking({ start_agent: () => "t21c" });
    await select("t9");
    await userEvent.click(within(await group("acme-web")).getByRole("button", { name: "在 acme-web 開新的 agent" }));
    await finish();
    await setRows([other, row({ address: "t21c", state: "idle" })]);
    await terminals.ready("t21c");
    expect(terminals.region("t21c").hidden).toBe(false);
  });
});

describe("等它準備好才填", () => {
  it("登入用的 shell 還沒載入完：繼續等，起來之後才填", async () => {
    const opened = await begin();
    const { app, setRows } = opened;
    await appear(opened, shell);
    expect(received(app)).toBe("");
    await setRows([other, lead({ state: "idle" })]);
    await waitFor(() => expect(received(app)).toBe(pasted(LEAD_PROMPT)));
  });

  it("登入用的 shell 還沒載入完：按鈕已經是「進入統籌」，不會開出第二個", async () => {
    const opened = await begin();
    await appear(opened, shell);
    await openProject("acme-web");
    expect(button()).toBeNull();
    await press(ENTER);
    expect(opened.terminals.region("t18k")).toBeTruthy();
    expect(opened.app.calls("start_agent")).toHaveLength(1);
  });

  it("先問是否信任資料夾：同意之前沒有任何文字送進去，想多久都可以", async () => {
    const opened = await begin();
    const { app, setRows } = opened;
    await appear(opened, { state: "blocked", waiting: "question" });
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await wait(60_000);
    expect(received(app)).toBe("");
    await setRows([other, lead({ state: "idle" })]);
    await wait(300);
    expect(received(app)).toBe(pasted(LEAD_PROMPT));
  });

  it("等的時候去看別的 agent：別的沒有收到；回來之後才填", async () => {
    const opened = await begin();
    const { app, setRows, terminals } = opened;
    await select("t9");
    await terminals.ready("t9");
    await terminals.print("t9", KNOWS_PASTE);
    await setRows([other, lead({ state: "idle" })]);
    expect(app.calls("terminal_input")).toEqual([]);
    await select("t18k");
    await terminals.ready("t18k");
    await terminals.print("t18k", KNOWS_PASTE);
    await waitFor(() => expect(received(app)).toBe(pasted(LEAD_PROMPT)));
    expect(app.calls("terminal_input").every(({ view }) => view === terminals.latest("t18k").view)).toBe(true);
  });

  it("還沒出現在清單上時，使用者從通知打開別的 agent：之後進入它還是會填", async () => {
    const opened = await begin();
    const { app, setRows, terminals } = opened;
    await act(() => emit("open-agent", "t9"));
    await terminals.ready("t9");
    await setRows([other, lead({ state: "idle" })]);
    await select("t18k");
    await terminals.ready("t18k");
    await terminals.print("t18k", KNOWS_PASTE);
    await waitFor(() => expect(received(app)).toBe(pasted(LEAD_PROMPT)));
  });

  it("使用者正在對話框裡打字：不搶走焦點，關掉之後才填，也不算在 10 秒裡", async () => {
    const opened = await begin();
    const { app, setRows } = opened;
    await appear(opened);
    await userEvent.click(screen.getByRole("button", { name: /^搜尋/ }));
    const search = await screen.findByRole("combobox");
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await setRows([other, lead({ state: "idle" })]);
    await wait(15_000);
    expect(received(app)).toBe("");
    expect(document.activeElement).toBe(search);
    fireEvent.keyDown(search, { key: "Escape" });
    await wait(1000);
    expect(received(app)).toBe(pasted(LEAD_PROMPT));
    expect(screen.queryByText("要做的事沒有放進 t18k 的輸入框")).toBeNull();
  });

  it("使用者正在別的輸入框打字：離開之後才填", async () => {
    const opened = await begin();
    const { app, setRows } = opened;
    await appear(opened);
    const field = document.body.appendChild(document.createElement("textarea"));
    field.focus();
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await setRows([other, lead({ state: "idle" })]);
    await wait(1000);
    expect(received(app)).toBe("");
    expect(document.activeElement).toBe(field);
    field.remove();
    await wait(300);
    expect(received(app)).toBe(pasted(LEAD_PROMPT));
  });

  it.each<[string, Row[]]>([
    ["使用者已經自己送出別的話", [lead({ state: "working" })]],
    ["它不見了", []],
  ])("%s：不再填", async (_, next) => {
    const opened = await begin();
    const { app, setRows } = opened;
    await appear(opened, { state: "blocked" });
    await setRows([other, ...next]);
    await setRows([other, lead({ state: "idle" })]);
    if (next.length === 0) await select("t18k");
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await wait(1000);
    expect(received(app)).toBe("");
  });
});

describe("填不進去時可以複製", () => {
  const explained = () => screen.queryByText("要做的事沒有放進 t18k 的輸入框");

  it("閒置之後和 hc 斷線超過 10 秒：說明原因，可以複製；終端機留著，接回來也不再試", async () => {
    const writeText = vi.fn(async () => {});
    const opened = await begin();
    const { app, setRows, terminals } = opened;
    await appear(opened);
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await terminals.emit("t18k", { kind: "end", reason: "lost" });
    await setRows([other, lead({ state: "idle" })]);
    await app.send(herdState({ connection: { state: "notRunning", version: null } }));
    await wait(9000);
    expect(explained()).toBeNull();
    await wait(1500);
    expect(explained()).toBeTruthy();
    expect(screen.getByText("終端機斷線了，還沒有接回來。你可以複製那一句，再自己貼上去。")).toBeTruthy();
    expect(terminals.region("t18k")).toBeTruthy();
    vi.stubGlobal("navigator", Object.assign(Object.create(navigator), { clipboard: { writeText } }));
    fireEvent.click(screen.getByRole("button", { name: "複製那一句" }));
    vi.unstubAllGlobals();
    expect(writeText).toHaveBeenCalledWith(LEAD_PROMPT);
    await setRows([other, lead({ state: "idle" })]);
    await wait(3000);
    await terminals.ready("t18k", 2);
    await terminals.print("t18k", KNOWS_PASTE);
    await wait(1000);
    expect(received(app)).toBe("");
  });

  it("還分不出貼上的文字：每一刻再試，分得出來就填", async () => {
    const opened = await begin();
    const { app, setRows, terminals } = opened;
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await setRows([other, lead({ state: "idle" })]);
    await terminals.ready("t18k");
    await wait(5000);
    expect(received(app)).toBe("");
    await terminals.print("t18k", KNOWS_PASTE);
    await wait(300);
    expect(received(app)).toBe(pasted(LEAD_PROMPT));
    await wait(10_000);
    expect(explained()).toBeNull();
  });
});

describe("看得出誰在統籌", () => {
  it("左欄的第二行是「統籌」，前面沒有圖示與進度", async () => {
    await openBoard(three, [lead({ state: "working", name: { kind: "text", text: "統籌 acme-web 剩下的變更" } })]);
    const line = within(await group("acme-web")).getByText("統籌").parentElement!;
    expect(within(await group("acme-web")).getByText("統籌 acme-web 剩下的變更")).toBeTruthy();
    expect(line.querySelector("svg")).toBeNull();
  });

  it("看板的卡片不把工作交給它", async () => {
    const { app } = await openBoard(board([change("add-export-queue")]), [lead({ state: "idle" })], { start_agent: () => "t40" });
    await userEvent.click(within(cardOf("add-export-queue")).getByRole("button", { name: /開工$/ }));
    expect(app.calls("send_text")).toEqual([]);
    expect(app.calls("start_agent")).toHaveLength(1);
  });
});
