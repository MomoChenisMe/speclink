// 技能跳窗：挑技能、搭配的對象與要交給誰。哪些能選由 panelRules.ts 決定，見 panelRules.test.ts。
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Board } from "../board";
import type { Row } from "../herdState";
import { fakeTerminals, listed, main } from "./fakeTerminals";
import { onMac, press } from "./onMac";
import { agentList, board, openApp, row, scan, select, work } from "./openApp";
import { cardOf, change, column, COPY, flow, openBoard, ready, ROOT, started, talk } from "./openBoard";

afterEach(() => vi.unstubAllGlobals());

type Commands = Parameters<typeof openBoard>[2];

const picker = () => within(screen.getByRole("alertdialog", { name: "技能" }));
const isClosed = () => waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
const list = () => picker().getByRole("listbox", { name: "技能" });
const option = (name: string) => within(list()).getByRole("option", { name: new RegExp(`^${name}`) });
const pick = (name: string) => userEvent.click(option(name));
const way = (name: string) => within(picker().getByRole("radiogroup", { name: "做法" })).getByRole<HTMLInputElement>("radio", { name });
const target = (name: string) => picker().getByRole<HTMLButtonElement>("checkbox", { name });
const tick = async (...names: string[]) => {
  for (const name of names) await userEvent.click(target(name));
};
const isTicked = (name: string) => target(name).getAttribute("aria-checked") === "true";
const agents = () => within(picker().getByRole("radiogroup", { name: "交給誰" }));
const agent = (name: RegExp) => agents().getByRole<HTMLInputElement>("radio", { name });
const note = () => picker().getByRole<HTMLInputElement>("textbox", { name: "補一句話" });
/** 會送出的文字，一行一個。 */
const outgoing = () => within(picker().getByRole("list", { name: "會送出的文字" })).getAllByRole("listitem").map((one) => one.textContent);
const submit = (name: string | RegExp) => picker().getByRole<HTMLButtonElement>("button", { name });
const prompts = (app: ReturnType<typeof openApp>) =>
  app.calls("start_agent").map(({ start }) => (start as { prompt: string }).prompt);

/** 打開 acme-web 的看板，按右上角的「技能」。 */
async function openPicker(first: Board, rows: Row[] = [], commands: Commands = {}) {
  let next = 18;
  const opened = await openBoard(first, rows, { start_agent: () => `t${next++}k`, ...commands });
  await userEvent.click(main().getByRole("button", { name: "技能" }));
  await waitFor(() => list());
  return opened;
}

const done = started("bulk-export", 8, ready);
const free = (extra: Partial<Row> = {}) => row({ address: "t21c", state: "idle", ...extra });

describe("Speclink 的技能", () => {
  it("分成五組，每個技能寫出中文名稱與一行說明", async () => {
    const { app } = await openPicker(flow([done]));
    const groups = within(list()).getAllByRole("group").map((one) => one.getAttribute("aria-label"));
    expect(groups).toEqual(["規劃", "實作", "品質", "收尾", "專案"]);
    expect(option("品質關卡").textContent).toContain("兩站");
    expect(option("查規格").textContent).toContain("查規格現在怎麼寫");
    await app.expectAccessible();
  });

  it("品質關卡：做完的可以勾，沒做完的寫出還剩幾項；做法有三種", async () => {
    const { app } = await openPicker(flow([started("improve-search-ranking", 5, { codeRemaining: 3 }), done]));
    await pick("品質關卡");
    expect(target("bulk-export").disabled).toBe(false);
    expect(target("improve-search-ranking").disabled).toBe(true);
    expect(target("improve-search-ranking").getAttribute("aria-describedby")).toBeTruthy();
    expect(picker().getByText("還有 3 個程式任務沒做完")).toBeTruthy();
    expect(within(picker().getByRole("radiogroup", { name: "做法" })).getAllByRole("radio").map((one) => (one as HTMLInputElement).labels![0].textContent)).toEqual([
      "兩站都跑",
      "只跑審查",
      "只跑驗證",
    ]);
    await userEvent.click(way("只跑審查"));
    await tick("bulk-export");
    expect(outgoing()).toEqual(["/speclink-review bulk-export"]);
    await app.expectAccessible();
  });

  it("查規格：不必選變更，補一句話就能送出；主區不變", async () => {
    const { app, setRows } = await openPicker(flow([done]));
    await pick("查規格");
    expect(picker().queryByRole("checkbox")).toBeNull();
    await userEvent.type(note(), "頻率限制怎麼算");
    expect(outgoing()).toEqual(["/speclink-lookup 頻率限制怎麼算"]);
    await userEvent.click(submit("開新的 agent"));
    await isClosed();
    expect(app.calls("start_agent")).toEqual([
      { start: expect.objectContaining({ project: ROOT, agent: "claude", folder: ROOT, prompt: "/speclink-lookup 頻率限制怎麼算", work: { skill: "lookup" } }) },
    ]);
    await setRows([row({ address: "t18k", work: work({ skill: "speclink-lookup" }) })]);
    expect(column("proposed")).toBeTruthy();
  });

  it("用在整個專案的可以接連開好幾個", async () => {
    const { app } = await openPicker(flow([]));
    for (const skill of ["查規格", "查來龍去脈"]) {
      if (!screen.queryByRole("alertdialog")) await userEvent.click(main().getByRole("button", { name: "技能" }));
      await waitFor(() => list());
      await pick(skill);
      await userEvent.click(submit("開新的 agent"));
      await isClosed();
    }
    expect(prompts(app)).toEqual(["/speclink-lookup", "/speclink-trace"]);
  });

  it("沒有變更可以封存：不能送出，說明原因", async () => {
    const { app } = await openPicker(flow([change("add-team-invites")]));
    await pick("封存");
    expect(submit("開新的 agent").disabled).toBe(true);
    expect(picker().getByText("現在沒有可以用這個技能的變更")).toBeTruthy();
    expect(picker().getByText("還沒開始做")).toBeTruthy();
    await userEvent.type(note(), "{Enter}");
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("需要使用者說明的：主區換成那個 agent", async () => {
    const { app, setRows, terminals } = await openPicker(flow([]));
    await pick("找改善點");
    await userEvent.click(submit("開新的 agent"));
    await isClosed();
    expect(app.calls("start_agent")).toEqual([{ start: expect.objectContaining({ prompt: "/speclink-improve", work: { skill: "improve" } }) }]);
    await setRows([row({ address: "t18k" })]);
    await terminals.ready("t18k");
  });

  it("討論：一次接續一場，也可以不選", async () => {
    const talks = [talk("export-format"), talk("rate-limit")];
    await openPicker(flow([], { discussions: { active: talks, archived: [] } }));
    await pick("討論");
    expect(outgoing()).toEqual(["/speclink-discuss"]);
    await tick("export-format");
    expect(outgoing()).toEqual(["/speclink-discuss export-format"]);
    await tick("rate-limit");
    expect([isTicked("export-format"), isTicked("rate-limit")]).toEqual([false, true]);
  });

  it("讀不到看板：說明原因，還能用自己的技能", async () => {
    const { backend } = await openBoard(flow([]));
    backend.failure = "speclink/config.yaml 讀不懂";
    await userEvent.click(main().getByRole("button", { name: "技能" }));
    expect(await picker().findByText("speclink/config.yaml 讀不懂")).toBeTruthy();
    expect(picker().getByRole("tab", { name: "我的技能" })).toBeTruthy();
  });
});

describe("只用鍵盤", () => {
  it("方向鍵在清單移動，Enter 送出，Esc 關閉", async () => {
    const { app } = await openPicker(flow([]));
    await waitFor(() => expect(document.activeElement).toBe(list()));
    const chosen = () => within(list()).getByRole("option", { selected: true }).textContent;
    expect(list().getAttribute("aria-activedescendant")).toBe(option("討論").id);
    await userEvent.keyboard("{ArrowDown}");
    expect(chosen()).toContain("寫提案");
    await userEvent.keyboard("{ArrowUp}{ArrowUp}");
    expect(chosen()).toContain("討論");
    await userEvent.keyboard("{End}");
    expect(chosen()).toContain("整理專案說明");
    await userEvent.keyboard("{Enter}");
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-config"]);
  });

  it("左右鍵切換分頁時，焦點留在分頁上", async () => {
    await openPicker(flow([]));
    const tab = (name: string) => picker().getByRole("tab", { name });
    act(() => tab("Speclink").focus());
    await userEvent.keyboard("{ArrowRight}");
    expect(document.activeElement).toBe(tab("我的技能"));
    await userEvent.keyboard("{ArrowLeft}");
    expect(list()).toBeTruthy();
    expect(document.activeElement).toBe(tab("Speclink"));
  });

  it("輸入法選字時的 Enter 不送出，選完再按才送出", async () => {
    const { app } = await openPicker(flow([]));
    await pick("查規格");
    await userEvent.click(note());
    fireEvent.compositionStart(note());
    // 選字的 Enter 有兩種樣子：Safari 在選完字之後才送出按鍵。
    for (const composing of [{ isComposing: true }, { keyCode: 229 }]) {
      expect(fireEvent.keyDown(note(), { key: "Enter", ...composing })).toBe(false);
    }
    // 選字時的 Esc 是取消選字，不是關閉。
    fireEvent.keyDown(note(), { key: "Escape", keyCode: 229 });
    fireEvent.compositionEnd(note());
    expect(app.calls("start_agent")).toEqual([]);
    await userEvent.keyboard("{Enter}");
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-lookup"]);
  });
});

describe("交給誰", () => {
  const page = change("add-export-page");

  it("現有的寫出編號、在做什麼與狀態；在忙與在等使用者的不能選，寫出原因", async () => {
    const { app } = await openPicker(flow([page]), [
      free({ step: { kind: "text", text: "測試都通過了" } }),
      row({ address: "t17p", work: work({ change: "bulk-export", skill: "speclink-apply" }), step: { kind: "skill", skill: "speclink-apply" } }),
      row({ address: "t19a", state: "blocked", waiting: "permission" }),
      row({ address: "t20b", agent: "antigravity", state: "idle" }),
      row({ address: "t22d", agent: "terminal", state: null }),
    ]);
    const text = (address: string) => agent(new RegExp(address)).closest("label")!.textContent;
    expect(text("t21c")).toMatch(/測試都通過了.*閒著/);
    expect(agent(/t21c/).disabled).toBe(false);
    expect(text("t17p")).toMatch(/實作.*t17p 還在做事/);
    expect(text("t19a")).toContain("t19a 在等你回答");
    expect(text("t20b")).toContain("不能用技能");
    for (const address of [/t17p/, /t19a/, /t20b/]) expect(agent(address).disabled).toBe(true);
    expect(agents().queryByRole("radio", { name: /t22d/ })).toBeNull();
    await app.expectAccessible();
  });

  it("交給閒置的：它收到指令與標籤，跳窗關閉", async () => {
    const { app } = await openPicker(flow([page]), [free()]);
    await pick("檢查文件");
    await tick("add-export-page");
    await userEvent.click(agent(/t21c/));
    expect(outgoing()).toEqual(["/speclink-analyze add-export-page"]);
    await userEvent.click(submit("送給 t21c"));
    await isClosed();
    expect(app.calls("send_work")).toEqual([
      { project: ROOT, address: "t21c", text: "/speclink-analyze add-export-page", work: { change: "add-export-page", skill: "analyze" } },
    ]);
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("送出的瞬間它開始忙：跳窗留著，內容不變，說明它在忙", async () => {
    const { app } = await openPicker(flow([page]), [free()], { send_work: () => Promise.reject({ kind: "busy" }) });
    await pick("檢查文件");
    await tick("add-export-page");
    await userEvent.click(agent(/t21c/));
    await userEvent.type(note(), "只看規格");
    await userEvent.click(submit("送給 t21c"));
    const alert = await picker().findByRole("alert");
    expect(alert.textContent).toContain("t21c 沒有收到");
    expect(alert.textContent).toContain("剛開始做別的事");
    expect(note().value).toBe("只看規格");
    expect(isTicked("add-export-page")).toBe(true);
    // 改了內容之後，原本的說明就過時了。
    await userEvent.type(note(), "。");
    expect(picker().queryByRole("alert")).toBeNull();
    await app.expectAccessible();
  });

  it("選好之後它開始忙，或關掉了：不能送出，也不會改開新的", async () => {
    const { app, setRows } = await openPicker(flow([page]), [free()]);
    await pick("查規格");
    await userEvent.click(agent(/t21c/));
    await setRows([free({ state: "working" })]);
    expect(submit("送給 t21c").disabled).toBe(true);
    await setRows([]);
    expect(submit("送給 t21c").disabled).toBe(true);
    expect(picker().getByText("這個終端機已經結束")).toBeTruthy();
    await userEvent.type(note(), "{Enter}");
    expect([app.calls("send_work"), app.calls("start_agent")]).toEqual([[], []]);
  });

  it("專案沒有 Codex 的技能：不能送出，說明要安裝哪一份，附上可以複製的指令", async () => {
    const none = { ...scan("codex"), skills: [] };
    const { app } = await openPicker(flow([page]), [], { read_skills: ({ agent }) => (agent === "codex" ? none : scan("claude")) });
    await pick("查規格");
    expect(submit("開新的 agent").disabled).toBe(false);
    await userEvent.click(agent(/Codex/));
    expect(await picker().findByText("acme-web 沒有 Codex 的 Speclink 技能")).toBeTruthy();
    expect(submit("開新的 agent").disabled).toBe(true);
    expect(picker().getByText(/tools 加上 codex/)).toBeTruthy();
    expect(picker().getByText("speclink update")).toBeTruthy();
    expect(picker().getByRole("button", { name: /複製/ })).toBeTruthy();
    await app.expectAccessible();
  });

  it("每種 agent 的技能只掃一次", async () => {
    const { app } = await openPicker(flow([page]));
    for (const name of [/Codex/, /Claude Code/, /Codex/]) await userEvent.click(agent(name));
    expect(app.calls("read_skills")).toEqual([{ project: ROOT, agent: "claude" }, { project: ROOT, agent: "codex" }]);
  });

  it("只列裝了、沒有隱藏、能用技能的；先選預設的", async () => {
    const chosen = agentList({ claude: { hidden: true } }, { default: "pi" });
    await openPicker(flow([page]), [], { list_agents: () => chosen });
    const names = agents().getAllByRole<HTMLInputElement>("radio").map((one) => [one.labels![0].textContent, one.checked]);
    expect(names).toEqual([["開新的 Codex", false], ["開新的 Pi", true]]);
  });

  it("開不起來：跳窗留著，內容不變，說明原因", async () => {
    const failing = { start_agent: () => Promise.reject({ kind: "folderMissing" }) };
    const { app } = await openPicker(flow([page]), [], failing);
    await pick("檢查文件");
    await tick("add-export-page");
    await userEvent.click(submit("開新的 agent"));
    expect((await picker().findByRole("alert")).textContent).toContain("找不到這個資料夾");
    expect(isTicked("add-export-page")).toBe(true);
    expect(submit("開新的 agent").disabled).toBe(false);
    // 主區要換過去的那一種也一樣。
    await pick("討論");
    await userEvent.click(submit("開新的 agent"));
    expect((await picker().findByRole("alert")).textContent).toContain("找不到這個資料夾");
    expect(app.calls("start_agent")).toHaveLength(2);
  });

  it("還在送出時不能再按，也不能關閉", async () => {
    let answer = (_: string) => {};
    const slow = { start_agent: () => new Promise<string>((done) => (answer = done)) };
    const { app } = await openPicker(flow([page]), [], slow);
    await pick("查規格");
    await userEvent.type(note(), "{Enter}{Enter}{Escape}");
    expect(app.calls("start_agent")).toHaveLength(1);
    expect(submit("送出中").disabled).toBe(true);
    await act(async () => answer("t18k"));
    await isClosed();
  });
});

describe("一次好幾個變更", () => {
  const names = ["add-export-page", "add-sso-login", "bulk-export"];

  it("兩個都跑品質關卡：按鈕寫出會開 2 個，各開一個", async () => {
    const { app } = await openPicker(flow(names.slice(0, 2).map((name) => started(name, 8, ready))));
    await pick("品質關卡");
    await tick("add-export-page", "add-sso-login");
    expect(outgoing()).toEqual(["/speclink-quality add-export-page", "/speclink-quality add-sso-login"]);
    await userEvent.click(submit("開 2 個 agent"));
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-quality add-export-page", "/speclink-quality add-sso-login"]);
  });

  it("在主資料夾實作兩個：不能送出，說明可以改用 worktree；改了就可以", async () => {
    await openPicker(flow(names.slice(0, 2).map((name) => change(name))));
    await pick("實作");
    await tick("add-export-page", "add-sso-login");
    expect(submit("開 2 個 agent").disabled).toBe(true);
    expect(picker().getByText("主資料夾一次只能做一個，可以改用 worktree")).toBeTruthy();
    await userEvent.click(way("用 worktree"));
    expect(submit("開 2 個 agent").disabled).toBe(false);
  });

  it("用 worktree 實作：前一個建好才開下一個", async () => {
    const { app, backend, setRows } = await openPicker(flow(names.slice(0, 2).map((name) => change(name))));
    await pick("實作");
    await userEvent.click(way("用 worktree"));
    await tick("add-export-page", "add-sso-login");
    await userEvent.click(submit("開 2 個 agent"));
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-apply-with-worktree add-export-page"]);
    const copy = { branch: "speclink/add-export-page", path: "/work/acme-web.worktrees/add-export-page" };
    backend.board = flow([started("add-export-page", 0, { worktree: copy }), change("add-sso-login")]);
    await setRows([row({ address: "t18k", work: work({ change: "add-export-page", skill: "speclink-apply-with-worktree" }) })]);
    await app.sendWorkChanged("acme-web");
    await waitFor(() => expect(prompts(app)).toHaveLength(2));
    expect(prompts(app)[1]).toBe("/speclink-apply-with-worktree add-sso-login");
  });

  it("前一批還在開：不能再開另一批，只開一個可以", async () => {
    const four = [...names, "add-team-invites"];
    await openPicker(flow(four.map((name) => change(name))));
    const choose = async (...chosen: string[]) => {
      await pick("實作");
      await userEvent.click(way("用 worktree"));
      await tick(...chosen);
    };
    await choose("add-export-page", "add-sso-login");
    await userEvent.click(submit("開 2 個 agent"));
    await isClosed();
    await userEvent.click(main().getByRole("button", { name: "技能" }));
    await waitFor(() => list());
    await choose("bulk-export", "add-team-invites");
    expect(submit("開 2 個 agent").disabled).toBe(true);
    expect(picker().getByText("前一批還在開，等它開完再按")).toBeTruthy();
    await tick("add-team-invites");
    expect(submit("開新的 agent").disabled).toBe(false);
  });

  it("第二個開不起來：說明是哪一個與原因，已經開的不動，還沒開的不再開", async () => {
    let count = 0;
    const second = { start_agent: () => (++count === 2 ? Promise.reject({ kind: "failed", reason: "名稱重複" }) : "t18k") };
    const { app } = await openPicker(flow(names.map((name) => started(name, 8, ready))), [], second);
    await pick("品質關卡");
    await tick(...names);
    await userEvent.click(submit("開 3 個 agent"));
    const alert = await picker().findByRole("alert");
    expect(alert.textContent).toContain("add-sso-login 沒有開起來");
    expect(alert.textContent).toContain("名稱重複");
    expect(alert.textContent).toContain("bulk-export");
    expect(app.calls("start_agent")).toHaveLength(2);
    // 已經開的不再勾著，直接再按一次就是把剩下的開完。
    expect(names.map(isTicked)).toEqual([false, true, true]);
    await userEvent.click(submit("開 2 個 agent"));
    await isClosed();
    expect(prompts(app).slice(2)).toEqual(["/speclink-quality add-sso-login", "/speclink-quality bulk-export"]);
  });

  it("整批用 worktree 的第一個就開不起來：跳窗留著", async () => {
    const failing = { start_agent: () => Promise.reject({ kind: "notConnected" }) };
    await openPicker(flow(names.slice(0, 2).map((name) => change(name))), [], failing);
    await pick("實作");
    await userEvent.click(way("用 worktree"));
    await tick("add-export-page", "add-sso-login");
    await userEvent.click(submit("開 2 個 agent"));
    const alert = await picker().findByRole("alert");
    expect(alert.textContent).toContain("add-export-page 沒有開起來");
    expect(alert.textContent).toContain("沒有連上 hc");
    // 跳窗已經說明，看板上不再說一次。
    expect(document.querySelector("main")!.textContent).not.toContain("沒有開起來");
  });

  it("交給現有的：只能選一個，再選就換成那一個", async () => {
    await openPicker(flow(names.map((name) => started(name, 8, ready))), [free()]);
    await pick("品質關卡");
    await tick("add-export-page", "add-sso-login");
    await userEvent.click(agent(/t21c/));
    expect(submit("送給 t21c").disabled).toBe(true);
    expect(picker().getByText(/一次只能選一個/)).toBeTruthy();
    await tick("bulk-export");
    expect(names.map(isTicked)).toEqual([false, false, true]);
    expect(submit("送給 t21c").disabled).toBe(false);
  });
});

describe("從三個地方打開", () => {
  it("在終端機按 ⌘⇧N：搭配它在做的變更；關閉後回到終端機", async () => {
    onMac();
    const terminals = fakeTerminals();
    const mine = row({ work: work({ change: "bulk-export", skill: "speclink-apply" }) });
    const copy = started("bulk-export", 3, { worktree: COPY });
    const app = openApp(listed([mine]), { ...terminals.commands, read_board: () => flow([change("add-sso-login"), copy]) });
    await select("t17p");
    await terminals.ready("t17p");
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    const before = document.activeElement;
    await act(async () => void press("n", { key: "N", shiftKey: true }));
    await waitFor(() => expect(isTicked("bulk-export")).toBe(true));
    // 它正在做這個變更，所以現在不能再交給別人；寫得出原因。
    expect(picker().getAllByText(/已經有 agent 在做/).length).toBeGreaterThan(0);
    // 開著時再按一次沒有作用，也沒有送進終端機。
    expect(press("n", { key: "N", shiftKey: true })).toBe(true);
    expect(screen.getAllByRole("alertdialog")).toHaveLength(1);
    await userEvent.keyboard("{Escape}");
    await isClosed();
    await waitFor(() => expect(document.activeElement).toBe(before));
    expect(app.calls("terminal_input")).toEqual([]);
  });

  it("右上角的「技能」與小箭頭：關閉後焦點回到按下的按鈕", async () => {
    await openBoard(flow([change("add-export-queue"), change("add-export-storage")]));
    const buttons = [
      main().getByRole("button", { name: "技能" }),
      within(column("proposed")).getByRole("button", { name: "選要開工的變更" }),
    ];
    for (const button of buttons) {
      // Safari 點按鈕不會給它焦點。
      fireEvent.click(button);
      await waitFor(() => list());
      await userEvent.keyboard("{Escape}");
      await isClosed();
      await waitFor(() => expect(document.activeElement).toBe(button));
    }
  });

  it("主區換到新的 agent：焦點在它的終端機，不回到打開前的地方", async () => {
    onMac();
    const terminals = fakeTerminals();
    let answer = (_: string) => {};
    const start_agent = () => new Promise<string>((done) => (answer = done));
    const app = openApp(listed([row()]), { ...terminals.commands, start_agent, read_board: () => flow([]) });
    await select("t17p");
    await terminals.ready("t17p");
    screen.getByRole("complementary").querySelector<HTMLElement>("[aria-current]")!.focus();
    await act(async () => void press("n", { key: "N", shiftKey: true }));
    await waitFor(() => expect(document.activeElement).toBe(list()));
    await userEvent.keyboard("{Enter}");
    // 狀態比 command 的回應先到。
    await app.send(listed([row(), row({ address: "t18k" })]));
    await act(async () => answer("t18k"));
    await isClosed();
    await terminals.ready("t18k");
    await waitFor(() => expect(terminals.region("t18k").contains(document.activeElement)).toBe(true));
    await act(() => new Promise((done) => setTimeout(done, 20)));
    expect(terminals.region("t18k").contains(document.activeElement)).toBe(true);
  });

  it("主區是在談討論的 agent：搭配那場討論", async () => {
    onMac();
    const terminals = fakeTerminals();
    const talking = row({ state: "idle", work: work({ discussion: "export-format", skill: "speclink-discuss" }) });
    const discussions = { active: [talk("export-format", { status: "concluded" })], archived: [] };
    openApp(listed([talking]), { ...terminals.commands, read_board: () => flow([], { discussions }) });
    await select("t17p");
    await act(async () => void press("n", { key: "N", shiftKey: true }));
    await waitFor(() => expect(isTicked("export-format")).toBe(true));
    expect(outgoing()).toEqual(["/speclink-propose --from-discussion export-format"]);
  });

  it("卡片「⋯」的「更多技能」：搭配那個變更；關閉後焦點回到「⋯」", async () => {
    await openBoard(flow([done, started("improve-search-ranking")]));
    const more = within(cardOf("bulk-export")).getByRole("button", { name: "bulk-export 的選單" });
    await userEvent.click(more);
    await userEvent.click(await screen.findByRole("menuitem", { name: "更多技能" }));
    await waitFor(() => expect(isTicked("bulk-export")).toBe(true));
    expect(option("品質關卡").getAttribute("aria-selected")).toBe("true");
    await userEvent.click(submit("取消"));
    await isClosed();
    await waitFor(() => expect(document.activeElement).toBe(more));
  });

  it("討論卡片也有；沒有其他技能可以列的卡片一樣能打開", async () => {
    const discussions = { active: [talk("export-format")], archived: [] };
    await openBoard(flow([], { discussions }));
    await userEvent.click(within(cardOf("export-format")).getByRole("button", { name: "export-format 的選單" }));
    await userEvent.click(await screen.findByRole("menuitem", { name: "更多技能" }));
    await waitFor(() => expect(isTicked("export-format")).toBe(true));
  });

  it("「全部開工」的小箭頭：勾好能同時做的；取消一個之後，開另外兩個", async () => {
    const names = ["add-export-queue", "add-export-storage", "add-team-invites"];
    const later = change("add-export-page", { wave: 2, blockedBy: ["add-export-queue"] });
    const { app } = await openBoard(flow([...names.map((name) => change(name)), later]), [], { start_agent: () => "t18k" });
    await userEvent.click(within(column("proposed")).getByRole("button", { name: "選要開工的變更" }));
    await waitFor(() => list());
    expect([...names, "add-export-page"].map(isTicked)).toEqual([true, true, true, false]);
    expect(way("用 worktree").checked).toBe(true);
    await tick("add-team-invites");
    await userEvent.click(submit("開 2 個 agent"));
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-apply-with-worktree add-export-queue"]);
    expect(await main().findByText(/add-export-queue/, { selector: "[role=status] *" })).toBeTruthy();
  });

  it("沒有專案時快捷鍵沒有作用；專案移出清單時跳窗關閉", async () => {
    onMac();
    const app = openApp(listed([]), { read_board: () => board() });
    await app.send({ ...listed([]), projects: [] });
    expect(press("n", { key: "N", shiftKey: true })).toBe(false);
    await app.send(listed([]));
    await act(async () => void press("n", { key: "N", shiftKey: true }));
    await waitFor(() => list());
    await app.send({ ...listed([]), projects: [] });
    await isClosed();
  });
});
