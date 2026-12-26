// 技能跳窗：挑技能與搭配的對象，開新的 agent 來做，或放進主區的 agent 的輸入區。哪些能選由 panelRules.ts 決定，見 panelRules.test.ts。
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Board } from "../board";
import type { Row } from "../herdState";
import { fakeTerminals, listed, main, pasted } from "./fakeTerminals";
import { onMac } from "./onMac";
import { agent as guideOf, agentList, board, guideStatus, herdState, openApp, project, row, scan, select, work } from "./openApp";
import { cardOf, change, column, COPY, flow, openBoard, ready, ROOT, started, talk } from "./openBoard";
import {
  clickSkills,
  COLLAPSED,
  CMD_ENTER,
  CTRL_ENTER,
  give,
  isClosed,
  isTicked,
  list,
  MINE,
  note,
  OPEN,
  openAtAgent,
  openByKeys,
  option,
  outgoing,
  pick,
  picker,
  pressSkills,
  recipient,
  recipients,
  submit,
  target,
  why,
  type Commands,
} from "./pickerParts";

afterEach(() => vi.unstubAllGlobals());

const way = (name: string) => within(picker().getByRole("radiogroup", { name: "做法" })).getByRole<HTMLInputElement>("radio", { name });
const tick = async (...names: string[]) => {
  for (const name of names) await userEvent.click(target(name));
};
const prompts = (app: ReturnType<typeof openApp>) =>
  app.calls("start_agent").map(({ start }) => (start as { prompt: string }).prompt);

/** 打開 acme-web 的看板，按右上角的「技能」。 */
async function openPicker(first: Board, rows: Row[] = [], commands: Commands = {}) {
  let next = 18;
  const opened = await openBoard(first, rows, { start_agent: () => `t${next++}k`, ...commands });
  await clickSkills();
  await waitFor(() => list());
  return opened;
}


const done = started("bulk-export", 8, ready);
const free = (extra: Partial<Row> = {}) => row({ address: "t21c", state: "idle", ...extra });

describe("Speclink 的技能", () => {
  it("分成五組，用指令的名稱列出，標題前有自己顏色的點；選了之後用中文寫出用途", async () => {
    const { app } = await openPicker(flow([done]));
    const groups = within(list()).getAllByRole("group").map((one) => [
      one.getAttribute("aria-label"),
      one.querySelector("[class*=rounded-full]")?.className.match(/bg-[\w-]+/)?.[0],
      within(one).getAllByRole("option").map((item) => item.getAttribute("aria-label") ?? item.textContent),
    ]);
    expect(groups).toEqual([
      ["規劃", "bg-stage-discussion", ["discuss", "propose", "ingest"]],
      ["實作", "bg-stage-in-progress", ["apply", "analyze", "drift"]],
      ["品質", "bg-status-warning", ["quality"]],
      ["收尾", "bg-stage-ready", ["archive", "worktree-merge", "commit"]],
      ["專案", "bg-muted-foreground", [COLLAPSED]],
    ]);
    expect(within(list()).queryByText("跑 review 和 verify 兩站")).toBeNull();
    await pick("quality");
    expect(picker().getByText("跑 review 和 verify 兩站")).toBeTruthy();
    await app.expectAccessible();
  });

  it("名稱右邊寫出現在能搭配幾個；沒有的與不必搭配的不寫", async () => {
    const discussions = { active: [talk("export-format"), talk("rate-limit")], archived: [] };
    await openPicker(flow([started("improve-search-ranking", 5, { codeRemaining: 3 }), done, change("add-export-page")], { discussions }));
    const shown = (name: string) => option(name).textContent!.slice(name.length);
    expect(["discuss", "ingest", "quality", "worktree-merge"].map(shown)).toEqual(["2", "3", "1", ""]);
    // 用聽的時候也知道用途與個數。
    expect(picker().getByRole("option", { name: "quality", description: "跑 review 和 verify 兩站，現在能搭配 1 個" })).toBeTruthy();
    expect(picker().getByRole("option", { name: "worktree-merge", description: "把 worktree 合回主分支" })).toBeTruthy();
    await pick("lookup");
    expect(shown("lookup")).toBe("");
  });

  it("看板變了，能搭配幾個也跟著變", async () => {
    const { app, backend } = await openPicker(flow([done]));
    expect(option("quality").textContent).toBe("quality1");
    backend.board = flow([done, started("improve-search-ranking", 8, ready)]);
    await app.sendChanged("acme-web");
    await waitFor(() => expect(option("quality").textContent).toBe("quality2"));
  });

  it("「專案」組先收成一行；點它就展開並選第一個，選了別組又收起來", async () => {
    const { app } = await openPicker(flow([]));
    const inProject = () => within(within(list()).getByRole("group", { name: "專案" })).getAllByRole("option");
    expect(inProject().map((one) => one.textContent)).toEqual([COLLAPSED]);
    await userEvent.click(option(COLLAPSED));
    expect(inProject().map((one) => one.textContent)).toEqual(["improve", "audit", "trace", "lookup", "manual", "baseline", "config"]);
    expect(option("improve").getAttribute("aria-selected")).toBe("true");
    await app.expectAccessible();
    await pick("discuss");
    expect(inProject()).toHaveLength(1);
  });

  it("方向鍵移到「專案」組就展開，移出去就收起來", async () => {
    await openPicker(flow([]));
    await pick("commit");
    act(() => list().focus());
    await userEvent.keyboard("{ArrowDown}");
    expect(option("improve").getAttribute("aria-selected")).toBe("true");
    expect(list().getAttribute("aria-activedescendant")).toBe(option("improve").id);
    await userEvent.keyboard("{ArrowUp}");
    expect(option("commit").getAttribute("aria-selected")).toBe("true");
    expect(option(COLLAPSED)).toBeTruthy();
  });

  it("能搭配的寫出階段與進度；不能的沒有勾選框，寫出原因", async () => {
    const discussions = { active: [talk("export-format", { topic: "匯出要用哪一種格式" })], archived: [] };
    await openPicker(flow([done, started("improve-search-ranking", 5, { codeRemaining: 3 })], { discussions }));
    await pick("quality");
    const row = (name: string) => picker().getByText(name, { selector: "[role=group] span" }).parentElement!.textContent;
    expect(row("bulk-export")).toBe("bulk-export已就緒 8/8");
    expect(row("improve-search-ranking")).toBe("improve-search-ranking還有 3 個程式任務沒做完");
    expect(picker().getAllByRole("checkbox")).toHaveLength(1);
    await pick("discuss");
    expect(row("export-format")).toBe("export-format討論中");
    expect(picker().getByTitle("匯出要用哪一種格式")).toBeTruthy();
  });

  it("每個技能都能補充說明；討論的是主題，放在清單上面", async () => {
    const discussions = { active: [talk("export-format")], archived: [] };
    await openPicker(flow([done], { discussions }));
    const isFirst = () => Boolean(note().compareDocumentPosition(picker().getAllByRole("checkbox")[0]) & Node.DOCUMENT_POSITION_FOLLOWING);
    expect([note().placeholder, isFirst()]).toEqual(["討論的主題", true]);
    await userEvent.type(note(), "匯出");
    await pick("quality");
    expect([note().placeholder, isFirst(), note().value]).toEqual(["補充說明，可以不填", false, "匯出"]);
    await pick("lookup");
    expect(note().placeholder).toBe("補充說明，可以不填");
  });

  it("品質關卡：做完的可以勾，沒做完的寫出還剩幾項；做法有三種", async () => {
    const { app } = await openPicker(flow([started("improve-search-ranking", 5, { codeRemaining: 3 }), done]));
    await pick("quality");
    expect(target("bulk-export").disabled).toBe(false);
    expect(picker().queryByRole("checkbox", { name: "improve-search-ranking" })).toBeNull();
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
    await pick("lookup");
    expect(picker().queryByRole("checkbox")).toBeNull();
    await userEvent.type(note(), "頻率限制怎麼算");
    expect(outgoing()).toEqual(["/speclink-lookup 頻率限制怎麼算"]);
    await userEvent.click(submit(OPEN));
    await isClosed();
    expect(app.calls("start_agent")).toEqual([
      { start: expect.objectContaining({ project: ROOT, agent: "claude", folder: ROOT, prompt: "/speclink-lookup 頻率限制怎麼算", work: { skill: "lookup" } }) },
    ]);
    await setRows([row({ address: "t18k", work: work({ skill: "speclink-lookup" }) })]);
    expect(column("proposed")).toBeTruthy();
  });

  it("用在整個專案的可以接連開好幾個", async () => {
    const { app } = await openPicker(flow([]));
    for (const skill of ["lookup", "trace"]) {
      if (!screen.queryByRole("alertdialog")) await clickSkills();
      await waitFor(() => list());
      await pick(skill);
      await userEvent.click(submit(OPEN));
      await isClosed();
    }
    expect(prompts(app)).toEqual(["/speclink-lookup", "/speclink-trace"]);
  });

  it("沒有變更可以封存：不能送出，說明原因", async () => {
    const { app } = await openPicker(flow([change("add-team-invites")]));
    await pick("archive");
    expect(submit(OPEN).disabled).toBe(true);
    expect(picker().getByText("現在沒有可以用這個技能的變更")).toBeTruthy();
    expect(picker().getByText("還沒開始做")).toBeTruthy();
    await userEvent.type(note(), CTRL_ENTER);
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("需要使用者說明的：主區換成那個 agent", async () => {
    const { app, setRows, terminals } = await openPicker(flow([]));
    await pick("improve");
    await userEvent.click(submit(OPEN));
    await isClosed();
    expect(app.calls("start_agent")).toEqual([{ start: expect.objectContaining({ prompt: "/speclink-improve", work: { skill: "improve" } }) }]);
    await setRows([row({ address: "t18k" })]);
    await terminals.ready("t18k");
  });

  it("討論：一次接續一場，也可以不選", async () => {
    const talks = [talk("export-format"), talk("rate-limit")];
    await openPicker(flow([], { discussions: { active: talks, archived: [] } }));
    await pick("discuss");
    expect(outgoing()).toEqual(["/speclink-discuss"]);
    await tick("export-format");
    expect(outgoing()).toEqual(["/speclink-discuss export-format"]);
    await tick("rate-limit");
    expect([isTicked("export-format"), isTicked("rate-limit")]).toEqual([false, true]);
  });

  it("讀不到看板：說明原因，還能用自己的技能", async () => {
    const { app, backend } = await openBoard(flow([]), [], {
      start_agent: () => "t18k",
      read_skills: () => scan("claude", [{ name: "release-notes" }]),
    });
    backend.failure = "speclink/config.yaml 讀不懂";
    await clickSkills();
    expect(await picker().findByText("speclink/config.yaml 讀不懂")).toBeTruthy();
    await userEvent.click(picker().getByRole("tab", { name: /^我的技能/ }));
    await waitFor(() => option("release-notes"));
    await userEvent.click(option("release-notes"));
    await userEvent.click(submit(OPEN));
    await isClosed();
    expect(prompts(app)).toEqual(["/release-notes"]);
  });

  it("開著的時候變更不見了：清單跟著更新，後面的看板也是", async () => {
    const { app, backend } = await openPicker(flow([done, change("add-sso-login")]));
    await pick("analyze");
    await tick("add-sso-login");
    backend.board = flow([done]);
    await app.sendChanged("acme-web");
    await waitFor(() => expect(picker().queryByRole("checkbox", { name: "add-sso-login" })).toBeNull());
    expect(submit(OPEN).disabled).toBe(true);
    await userEvent.click(submit("關閉"));
    await isClosed();
    // 跳窗關掉之後，後面的看板繼續更新。
    backend.board = flow([done, change("add-team-invites")]);
    await app.sendChanged("acme-web");
    await waitFor(() => expect(cardOf("add-team-invites")).toBeTruthy());
    expect(app.calls("watch_board")).not.toContainEqual({ project: null });
  });
});

describe("跳窗的按鍵", () => {
  it("從看板打開：方向鍵在清單移動，Enter 沒有作用，Ctrl+Enter 開一個", async () => {
    const { app } = await openPicker(flow([]));
    await waitFor(() => expect(document.activeElement).toBe(list()));
    const chosen = () => within(list()).getByRole("option", { selected: true }).textContent;
    expect(list().getAttribute("aria-activedescendant")).toBe(option("discuss").id);
    await userEvent.keyboard("{ArrowDown}");
    expect(chosen()).toContain("propose");
    await userEvent.keyboard("{ArrowUp}{ArrowUp}");
    expect(chosen()).toContain("discuss");
    await userEvent.keyboard("{End}");
    expect(chosen()).toContain("config");
    await userEvent.keyboard("{Enter}");
    await userEvent.type(note(), "{Enter}");
    expect(app.calls("start_agent")).toEqual([]);
    await userEvent.type(note(), CTRL_ENTER);
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-config"]);
  });

  it("能用技能的 agent 都隱藏了：不能開，也不會開成隱藏的那一種", async () => {
    const hidden = { hidden: true };
    const list_agents = () => agentList({ claude: hidden, codex: hidden, pi: hidden }, { default: "antigravity" });
    await openPicker(flow([]), [], { list_agents });
    await pick("lookup");
    expect(picker().queryByRole("radiogroup", { name: "給" })).toBeNull();
    expect(submit(OPEN).disabled).toBe(true);
    expect(why(submit(OPEN))).toBe("找不到有 speclink 技能的 agent");
  });

  it("還不知道裝了哪些 agent：先不能開", async () => {
    let answer = (_: ReturnType<typeof agentList>) => {};
    await openPicker(flow([]), [], { list_agents: () => new Promise<ReturnType<typeof agentList>>((done) => (answer = done)) });
    await pick("lookup");
    expect(why(submit(OPEN))).toBe("還在確認可用的 agent");
    await act(async () => answer(agentList()));
    await waitFor(() => expect(submit(OPEN).disabled).toBe(false));
  });

  it("主區是 agent：全程用鍵盤，Enter 把指令放進它的輸入區", async () => {
    const { app, terminals, input } = await openAtAgent({ work: work({ change: MINE }) });
    await waitFor(() => expect(document.activeElement).toBe(list()));
    await userEvent.keyboard("{Home}");
    for (let step = 0; step < 5; step++) await userEvent.keyboard("{ArrowDown}");
    expect(option("drift").getAttribute("aria-selected")).toBe("true");
    await userEvent.keyboard("{Enter}");
    await isClosed();
    await waitFor(() => expect(input()).toBe(pasted("/speclink-drift bulk-export")));
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("主區是 agent：按住 Enter 不放，指令也只放進去一次，沒有送出", async () => {
    const { terminals, input } = await openAtAgent();
    await pick("lookup");
    const enter = { key: "Enter", code: "Enter", keyCode: 13 };
    act(() => list().focus());
    fireEvent.keyDown(list(), enter);
    await isClosed();
    const box = terminals.region("t17p").querySelector("textarea")!;
    await waitFor(() => expect(document.activeElement).toBe(box));
    // 還按著：重複的那幾下現在由終端機收到。
    for (let times = 0; times < 3; times++) fireEvent.keyDown(box, { ...enter, repeat: true });
    fireEvent.keyUp(box, enter);
    await waitFor(() => expect(input()).toBe(pasted("/speclink-lookup")));
    fireEvent.keyDown(box, enter);
    await waitFor(() => expect(input()).toBe(`${pasted("/speclink-lookup")}\r`));
  });

  describe.each([
    ["macOS", CMD_ENTER, CTRL_ENTER, "⌘↩", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)"],
    ["其他平台", CTRL_ENTER, CMD_ENTER, "Ctrl+↩", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"],
  ])("%s", (_, keys, others, label, userAgent) => {
    /** 只有 macOS 能用快捷鍵從終端機打開，打開之後才換平台。 */
    const openOn = async (...args: Parameters<typeof openAtAgent>) => {
      const opened = await openAtAgent(...args);
      vi.spyOn(navigator, "userAgent", "get").mockReturnValue(userAgent);
      await pick("lookup");
      return opened;
    };

    it("Enter 放到輸入框，加上修飾鍵是開新的；都寫在按鈕上", async () => {
      const { app, input } = await openOn();
      const keysOn = (button: HTMLElement) => button.querySelector("kbd")!.textContent!.replace("\uFE0E", "");
      expect(keysOn(give()!)).toBe("↩");
      expect(keysOn(submit(OPEN))).toBe(label);
      // 不是這個平台的組合、多按了別的修飾鍵的，都不算。
      await userEvent.type(note(), `${others}{Shift>}{Enter}{/Shift}{Alt>}{Enter}{/Alt}`);
      expect([app.calls("start_agent"), input()]).toEqual([[], ""]);
      await userEvent.type(note(), keys);
      await isClosed();
      expect(prompts(app)).toEqual(["/speclink-lookup"]);
      expect(input()).toBe("");
    });

    it("在補充說明按 Enter：放到輸入框，沒有開新的", async () => {
      const { app, input } = await openOn();
      await userEvent.type(note(), "頻率限制{Enter}");
      await isClosed();
      await waitFor(() => expect(input()).toBe(pasted("/speclink-lookup 頻率限制")));
      expect(app.calls("start_agent")).toEqual([]);
    });

    it("按鈕停用時，它的按鍵也沒有作用", async () => {
      const { app, input, setRows } = await openOn({ state: "blocked", waiting: "question" });
      await userEvent.type(note(), "{Enter}");
      expect([picker().queryByRole("alert"), input()]).toEqual([null, ""]);
      await setRows([row()]);
      await pick("quality");
      await userEvent.type(note(), `{Enter}${keys}`);
      expect([app.calls("start_agent"), input()]).toEqual([[], ""]);
      expect(picker()).toBeTruthy();
    });

    it("輸入法選字與按住不放的不算", async () => {
      const { app, input } = await openOn();
      await userEvent.click(note());
      fireEvent.compositionStart(note());
      const held = keys === CMD_ENTER ? { metaKey: true } : { ctrlKey: true };
      for (const mods of [{}, held]) {
        // 選字的 Enter 有兩種樣子：Safari 在選完字之後才送出按鍵。
        for (const ignored of [{ isComposing: true }, { keyCode: 229 }, { repeat: true }]) {
          expect(fireEvent.keyDown(note(), { key: "Enter", ...mods, ...ignored })).toBe(false);
          expect(fireEvent.keyDown(list(), { key: "Enter", ...mods, ...ignored })).toBe(false);
        }
      }
      // 選字時的 Esc 是取消選字，不是關閉。
      fireEvent.keyDown(note(), { key: "Escape", keyCode: 229 });
      fireEvent.compositionEnd(note());
      expect([app.calls("start_agent"), input()]).toEqual([[], ""]);
      await userEvent.keyboard("{Enter}");
      await isClosed();
      await waitFor(() => expect(input()).toBe(pasted("/speclink-lookup")));
    });

    it("焦點在按鈕或勾選框上：Enter 是它自己的動作，加上修飾鍵一樣是開新的", async () => {
      const { app, input } = await openOn({}, flow([done]));
      await pick("quality");
      await tick("bulk-export");
      expect(document.activeElement).toBe(target("bulk-export"));
      await userEvent.keyboard("{Enter}");
      act(() => picker().getByRole("tab", { name: "Speclink" }).focus());
      await userEvent.keyboard("{Enter}");
      expect([app.calls("start_agent"), input()]).toEqual([[], ""]);
      act(() => target("bulk-export").focus());
      await userEvent.keyboard(keys);
      await isClosed();
      expect(prompts(app)).toEqual(["/speclink-quality bulk-export"]);
    });
  });

  it("左右鍵切換分頁時，焦點留在分頁上", async () => {
    await openPicker(flow([]));
    const tab = (name: string) => picker().getByRole("tab", { name: new RegExp(`^${name}`) });
    act(() => tab("Speclink").focus());
    await userEvent.keyboard("{ArrowRight}");
    expect(document.activeElement).toBe(tab("我的技能"));
    await userEvent.keyboard("{ArrowLeft}");
    expect(list()).toBeTruthy();
    expect(document.activeElement).toBe(tab("Speclink"));
  });
});

const page = change("add-export-page");

describe("給哪一種 agent", () => {
  it("只列出種類，不列現有的 agent", async () => {
    const { app } = await openPicker(flow([page]), [free(), row({ address: "t17p" })]);
    expect(recipients().getAllByRole<HTMLInputElement>("radio").map((one) => [one.labels![0].textContent, one.checked])).toEqual([
      ["Claude Code", true],
      ["Codex", false],
      ["Pi", false],
    ]);
    expect(picker().queryByText(/t21c|t17p/)).toBeNull();
    await app.expectAccessible();
  });

  it("選了 Codex：開一個新的 Codex，用它的寫法", async () => {
    const { app } = await openPicker(flow([page]));
    await pick("ingest");
    await tick("add-export-page");
    await userEvent.click(recipient(/Codex/));
    await userEvent.click(submit(OPEN));
    await isClosed();
    const work = { change: "add-export-page", skill: "ingest" };
    expect(app.calls("start_agent")).toEqual([{ start: expect.objectContaining({ agent: "codex", prompt: "$speclink-ingest add-export-page", work }) }]);
  });

  it("斷線時不能送出，接回來才可以", async () => {
    const { app } = await openPicker(flow([page]), [free()]);
    await pick("lookup");
    await app.send({ ...listed([]), connection: { state: "notRunning", version: null } });
    expect(picker().getByText("沒有連上 hc，接回來之後才能送出")).toBeTruthy();
    expect(submit(OPEN).disabled).toBe(true);
    await app.send(listed([free()]));
    expect(submit(OPEN).disabled).toBe(false);
  });

  it("連上了、還在讀清單：說讀取中，不說沒有連上；讀好就能送出", async () => {
    const { app } = await openPicker(flow([page]));
    await pick("lookup");
    await app.send({ ...listed([]), reading: true });
    expect(picker().getByRole("status").textContent).toBe("讀取中…");
    expect(submit(OPEN).disabled).toBe(true);
    await app.send(listed([]));
    expect(submit(OPEN).disabled).toBe(false);
  });

  it("討論正在談：不能再開一個來談，說明原因", async () => {
    const discussions = { active: [talk("export-format")], archived: [] };
    const talking = row({ work: work({ discussion: "export-format", skill: "speclink-discuss" }) });
    const { app } = await openPicker(flow([], { discussions }), [talking]);
    await pick("discuss");
    expect(picker().queryByRole("checkbox", { name: "export-format" })).toBeNull();
    expect(picker().getByText("已經有 agent 在做")).toBeTruthy();
    // 不選就是談新的。
    await userEvent.click(submit(OPEN));
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-discuss"]);
  });

  it("剛開來談的討論：左欄看得到它之前，卡片上也不能再開一個", async () => {
    const discussions = { active: [talk("export-format")], archived: [] };
    const { app } = await openPicker(flow([], { discussions }));
    await pick("discuss");
    await tick("export-format");
    await userEvent.click(submit(OPEN));
    await isClosed();
    expect(app.calls("start_agent")).toHaveLength(1);
    const pending = within(cardOf("export-format")).getByRole<HTMLButtonElement>("button", { name: "正在開 agent" });
    expect(pending.disabled).toBe(true);
  });

  it("專案沒有 Codex 的技能：不能送出，說明要安裝哪一份，附上可以複製的指令", async () => {
    const none = { ...scan("codex"), skills: [] };
    const { app } = await openPicker(flow([page]), [], { read_skills: ({ agent }) => (agent === "codex" ? none : scan("claude")) });
    await pick("lookup");
    expect(submit(OPEN).disabled).toBe(false);
    await userEvent.click(recipient(/Codex/));
    expect(await picker().findByText("acme-web 沒有 Codex 的 Speclink 技能")).toBeTruthy();
    expect(submit(OPEN).disabled).toBe(true);
    expect(picker().getByText(/tools 加上 codex/)).toBeTruthy();
    expect(picker().getByText("speclink update")).toBeTruthy();
    expect(picker().getByRole("button", { name: /複製/ })).toBeTruthy();
    await app.expectAccessible();
  });

  it("每種 agent 的技能只掃一次", async () => {
    const { app } = await openPicker(flow([page]));
    for (const name of [/Codex/, /Claude Code/, /Codex/]) await userEvent.click(recipient(name));
    expect(app.calls("read_skills")).toEqual([{ project: ROOT, agent: "claude" }, { project: ROOT, agent: "codex" }]);
  });

  it("只列裝了、沒有隱藏、能用技能的；先選預設的", async () => {
    const chosen = agentList({ claude: { hidden: true } }, { default: "pi" });
    await openPicker(flow([page]), [], { list_agents: () => chosen });
    const names = recipients().getAllByRole<HTMLInputElement>("radio").map((one) => [one.labels![0].textContent, one.checked]);
    expect(names).toEqual([["Codex", false], ["Pi", true]]);
  });

  it("開不起來：跳窗留著，內容不變，說明原因", async () => {
    const failing = { start_agent: () => Promise.reject({ kind: "folderMissing" }) };
    const { app } = await openPicker(flow([page]), [], failing);
    await pick("analyze");
    await tick("add-export-page");
    await userEvent.click(submit(OPEN));
    expect((await picker().findByRole("alert")).textContent).toContain("找不到這個資料夾");
    expect(isTicked("add-export-page")).toBe(true);
    expect(submit(OPEN).disabled).toBe(false);
    // 主區要換過去的那一種也一樣。
    await pick("discuss");
    await userEvent.click(submit(OPEN));
    expect((await picker().findByRole("alert")).textContent).toContain("找不到這個資料夾");
    expect(app.calls("start_agent")).toHaveLength(2);
  });

  it("還在送出時不能再按，也不能關閉", async () => {
    let answer = (_: string) => {};
    const slow = { start_agent: () => new Promise<string>((done) => (answer = done)) };
    const { app } = await openPicker(flow([page]), [], slow);
    await pick("lookup");
    await userEvent.type(note(), `${CTRL_ENTER}${CTRL_ENTER}{Escape}`);
    expect(app.calls("start_agent")).toHaveLength(1);
    expect(submit("送出中").disabled).toBe(true);
    await act(async () => answer("t18k"));
    await isClosed();
  });

  it("送出中的畫面是按下時的內容，不說成別人在做", async () => {
    let answer = (_: string) => {};
    const slow = { start_agent: () => new Promise<string>((done) => (answer = done)) };
    await openPicker(flow([page, change("add-sso-login")]), [], slow);
    await pick("analyze");
    await tick("add-export-page");
    await userEvent.click(submit(OPEN));
    expect(submit("送出中")).toBeTruthy();
    expect(outgoing()).toEqual(["/speclink-analyze add-export-page"]);
    expect(picker().queryByText("已經有 agent 在做")).toBeNull();
    await userEvent.type(note(), "只看規格");
    expect(note().value).toBe("");
    await act(async () => answer("t18k"));
    await isClosed();
  });
});

describe("放到目前的 agent", () => {
  const doing = work({ change: MINE, skill: "speclink-apply" });
  const talks = { discussions: { active: [talk("export-format")], archived: [] } };

  it("補幾個字再送出：放進它的輸入區，沒有送出，焦點在它的終端機", async () => {
    const { app, terminals, input } = await openAtAgent({ work: doing });
    await pick("ingest");
    await userEvent.type(note(), "只看規格");
    expect(outgoing()).toEqual(["/speclink-ingest bulk-export 只看規格"]);
    await userEvent.click(give()!);
    await isClosed();
    const box = terminals.region("t17p").querySelector("textarea");
    await waitFor(() => expect(document.activeElement).toBe(box));
    await act(() => new Promise((done) => setTimeout(done, 20)));
    expect(document.activeElement).toBe(box);
    await waitFor(() => expect(input()).toBe(pasted("/speclink-ingest bulk-export 只看規格")));
    expect([app.calls("send_work"), app.calls("start_agent")]).toEqual([[], []]);
  });

  it("它正在做的變更可以給它自己，但不能再開一個新的來做", async () => {
    const { app } = await openAtAgent({ work: doing });
    await pick("ingest");
    expect(isTicked(MINE)).toBe(true);
    expect(give()!.disabled).toBe(false);
    expect(submit(OPEN).disabled).toBe(true);
    expect(why(submit(OPEN))).toBe("bulk-export：已經有 agent 在做");
    await tick(MINE);
    await tick(MINE);
    expect(isTicked(MINE)).toBe(true);
    await app.expectAccessible();
  });

  it.each<[string, Partial<Row>]>([
    ["在變更的 worktree 裡", { folder: `${COPY.path}/src`, inWorktree: true }],
    ["最後碰過那個變更", { work: work({ focus: MINE }) }],
  ])("它正在工作、沒有標籤、%s：先勾好的變更也可以給它自己", async (where, extra) => {
    const worktree = where.includes("worktree") ? COPY : null;
    await openAtAgent({ state: "working", ...extra }, flow([started(MINE, 3, { worktree })]));
    await pick("ingest");
    expect(isTicked(MINE)).toBe(true);
    expect([why(give()!), give()!.disabled]).toEqual([null, false]);
    expect(why(submit(OPEN))).toBe("bulk-export：已經有 agent 在做");
  });

  it.each(["done", "idle", "error"] as const)("狀態是 %s 也可以放", async (state) => {
    const { input } = await openAtAgent({ state });
    await pick("lookup");
    await userEvent.click(give()!);
    await isClosed();
    await waitFor(() => expect(input()).toBe(pasted("/speclink-lookup")));
  });

  it("它在等使用者回答：不能放，寫出要先回答它；還是可以開新的", async () => {
    await openAtAgent({ state: "blocked", waiting: "question" });
    await pick("lookup");
    expect(give()!.disabled).toBe(true);
    expect(why(give()!)).toBe("t17p 在等你回答，請先在終端機回答它。");
    expect(submit(OPEN).disabled).toBe(false);
  });

  it("它離開了專案的資料夾：什麼技能都不能放，寫出原因；開新的照常，開在專案裡", async () => {
    // 它同時停在「要不要信任這個資料夾」：先說它不在這裡，回答完也不能放。
    const away = { away: true, folder: "/work/playground", state: "blocked", waiting: "permission" } as const;
    const { app } = await openAtAgent(away);
    for (const skill of ["quality", "lookup"]) {
      await pick(skill);
      expect(give()!.disabled).toBe(true);
      expect(why(give()!)).toBe("t17p 不在這個專案的資料夾裡，請開新的 agent");
    }
    await app.expectAccessible();
    await userEvent.type(note(), "匯出");
    await userEvent.click(submit(OPEN));
    await isClosed();
    expect(app.calls("start_agent")).toMatchObject([{ start: { project: ROOT, prompt: "/speclink-lookup 匯出" } }]);
  });

  it("選了別種 agent：不能放，寫出它是哪一種；改回來就可以", async () => {
    await openAtAgent();
    await pick("lookup");
    expect(recipient(/Claude Code/).checked).toBe(true);
    await userEvent.click(recipient(/Codex/));
    expect(give()!.disabled).toBe(true);
    expect(why(give()!)).toBe("t17p 是 Claude Code，上面選的是 Codex");
    expect(submit(OPEN).disabled).toBe(false);
    await userEvent.click(recipient(/Claude Code/));
    expect(give()!.disabled).toBe(false);
  });

  it("程式分不出貼上的文字：什麼都沒放，跳窗與選好的內容都還在，寫出原因", async () => {
    const { app, input } = await openAtAgent({ work: doing }, undefined, {}, "\x1b[?2004l");
    await pick("ingest");
    await userEvent.type(note(), "只看規格");
    await userEvent.click(give()!);
    expect((await picker().findByRole("alert")).textContent).toBe("這個終端機裡的程式收到換行就會送出，所以沒有放進去。");
    expect(input()).toBe("");
    expect(option("ingest").getAttribute("aria-selected")).toBe("true");
    expect(isTicked(MINE)).toBe(true);
    expect(note().value).toBe("只看規格");
    await app.expectAccessible();
    // 改了內容之後，原本的說明就過時了。
    await userEvent.type(note(), "。");
    expect(picker().queryByRole("alert")).toBeNull();
  });

  it("只有那個終端機在重新連線：按下去之後寫出原因，內容都還在", async () => {
    const { terminals, input } = await openAtAgent();
    await pick("lookup");
    await terminals.emit("t17p", { kind: "end", reason: "lost" });
    fireEvent.click(give()!);
    expect((await picker().findByRole("alert")).textContent).toBe("終端機正在重新連線，接回來之後再按一次。");
    expect(input()).toBe("");
    expect(option("lookup").getAttribute("aria-selected")).toBe("true");
  });

  it("按下去時主區已經換到別的終端機：寫出原因，內容都還在", async () => {
    const { app, input, terminals } = await openAtAgent({}, undefined, { asked_agent: () => null });
    await pick("lookup");
    await app.send(listed([row(), row({ address: "t18k" })]));
    // 例如從 flockbell 的卡片點開另一個 agent。
    await app.openAgent("t18k");
    await terminals.ready("t18k");
    await userEvent.click(give()!);
    expect((await picker().findByRole("alert")).textContent).toBe("你已經離開 t17p，所以沒有放進去。");
    expect(input()).toBe("");
    expect(option("lookup").getAttribute("aria-selected")).toBe("true");
  });

  it("跳窗開著時它結束了：不能放，選好的內容還在，可以開新的", async () => {
    const { app, setRows } = await openAtAgent({ work: doing });
    await pick("ingest");
    await setRows([]);
    expect(give()!.disabled).toBe(true);
    expect(why(give()!)).toBe("這個終端機已經結束");
    expect(isTicked(MINE)).toBe(true);
    await userEvent.click(submit(OPEN));
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-ingest bulk-export"]);
  });

  it.each([
    ["另一個專案", { projects: [project("acme-web"), project("acme-api", [row()])] }],
    ["清單以外的資料夾", { projects: [project("acme-web")], unlisted: [{ address: "t17p", folder: "~/work/playground" }] }],
  ])("跳窗開著時它換到%s：不能放，說它不在這個專案裡，不說它結束了", async (_, state) => {
    const { app } = await openAtAgent({ work: doing });
    await pick("ingest");
    await app.send(herdState(state));
    expect(give()!.disabled).toBe(true);
    expect(why(give()!)).toBe("t17p 不在這個專案的資料夾裡，請開新的 agent");
    expect(submit(OPEN).disabled).toBe(false);
  });

  it("跳窗開著時它改跑 Codex：跟著換成 Codex 的寫法", async () => {
    const { setRows } = await openAtAgent();
    await pick("lookup");
    expect(outgoing()).toEqual(["/speclink-lookup"]);
    await setRows([row({ agent: "codex" })]);
    await waitFor(() => expect(outgoing()).toEqual(["$speclink-lookup"]));
    expect(give()!.disabled).toBe(false);
  });

  it("agent 結束，只剩一般終端機：也不能放", async () => {
    const { setRows } = await openAtAgent();
    await pick("lookup");
    await setRows([row({ agent: "terminal", state: null })]);
    expect(why(give()!)).toBe("這個終端機已經結束");
  });

  it("斷線：兩個都不能按，不說它結束了；接回來就可以", async () => {
    const { app, setRows } = await openAtAgent();
    await pick("lookup");
    await app.send({ ...listed([]), connection: { state: "notRunning", version: null } });
    expect([give()!.disabled, submit(OPEN).disabled]).toEqual([true, true]);
    expect(why(give()!)).toBe("終端機正在重新連線，接回來之後再按一次。");
    expect(why(submit(OPEN))).toBe("沒有連上 hc，接回來之後才能送出");
    await setRows([row()]);
    expect([give()!.disabled, submit(OPEN).disabled]).toEqual([false, false]);
  });

  it("勾了兩個變更：一次只能放一個，開新的寫出會開 2 個", async () => {
    await openAtAgent({}, flow([done, started("cleanup", 8, ready)]));
    await pick("quality");
    await tick("bulk-export", "cleanup");
    expect(give()!.disabled).toBe(true);
    expect(why(give()!)).toBe("一次只能放一個，要一起做請開新的 agent");
    expect(submit("開 2 個 agent 並開工").disabled).toBe(false);
    await tick("cleanup");
    expect(give()!.disabled).toBe(false);
  });

  it("它的工作資料夾不是那個變更所在的地方：不能放，可以開新的", async () => {
    await openAtAgent({}, flow([started(MINE, 8, { ...ready, worktree: COPY })]));
    await pick("quality");
    await tick(MINE);
    expect(give()!.disabled).toBe(true);
    expect(why(give()!)).toContain("它的工作資料夾不是這個變更所在的地方");
    expect(submit(OPEN).disabled).toBe(false);
  });

  it("專案沒有它的這個技能：兩個都不能按，說明怎麼安裝", async () => {
    await openAtAgent({}, undefined, { read_skills: () => ({ ...scan("claude"), skills: [] }) });
    await pick("lookup");
    expect(await picker().findByText("acme-web 沒有 Claude Code 的 Speclink 技能")).toBeTruthy();
    expect([give()!.disabled, submit(OPEN).disabled]).toEqual([true, true]);
  });

  it("還沒看完專案有哪些技能：不能放；看完就可以", async () => {
    let answer = (_: ReturnType<typeof scan>) => {};
    const read_skills = () => new Promise<ReturnType<typeof scan>>((done) => (answer = done));
    const { input } = await openAtAgent({}, undefined, { read_skills });
    await pick("lookup");
    expect(why(give()!)).toBe("讀取中…");
    await userEvent.type(note(), "{Enter}");
    expect([picker().queryByRole("alert"), input()]).toEqual([null, ""]);
    await act(async () => answer(scan("claude")));
    expect(give()!.disabled).toBe(false);
  });

  it("讀不到專案的技能：不能放，寫出原因；開新的由後端檢查", async () => {
    await openAtAgent({}, undefined, { read_skills: () => Promise.reject("start.folderMissing") });
    await pick("lookup");
    await waitFor(() => expect(why(give()!)).toBe("讀不到 Claude Code 的技能"));
    expect(give()!.disabled).toBe(true);
    expect(submit(OPEN).disabled).toBe(false);
  });

  it("主區是 Codex，預設是 Claude Code：上面選好的是 Codex，放的是它的寫法", async () => {
    const { input } = await openAtAgent({ address: "t21c", agent: "codex" });
    expect(recipient(/Codex/).checked).toBe(true);
    await pick("lookup");
    expect(outgoing()).toEqual(["$speclink-lookup"]);
    await userEvent.click(give()!);
    await isClosed();
    await waitFor(() => expect(input()).toBe(pasted("$speclink-lookup")));
  });

  it("主區的 agent 不能用技能：選的是預設的，只能開新的", async () => {
    await openAtAgent({ agent: "antigravity" });
    await pick("lookup");
    expect(recipient(/Claude Code/).checked).toBe(true);
    expect(why(give()!)).toBe("t17p 是 Antigravity，上面選的是 Claude Code");
    expect(submit(OPEN).disabled).toBe(false);
  });

  it("主區的那一種在設定裡隱藏了：還是選好它，開新的也是它", async () => {
    const hidden = { list_agents: () => agentList({ claude: { hidden: true } }, { default: "codex" }) };
    const { app } = await openAtAgent({}, undefined, hidden);
    await pick("lookup");
    expect(recipient(/Claude Code/).checked).toBe(true);
    expect(give()!.disabled).toBe(false);
    await userEvent.click(submit(OPEN));
    await isClosed();
    expect(app.calls("start_agent")).toEqual([{ start: expect.objectContaining({ agent: "claude", prompt: "/speclink-lookup" }) }]);
  });

  it("主區的那一種不在能開的裡面：放的是它的寫法，不會開成別種", async () => {
    const gone = { list_agents: () => agentList({ codex: { installed: false } }) };
    const { app, input } = await openAtAgent({ agent: "codex" }, undefined, gone);
    await pick("lookup");
    expect(why(submit(OPEN))).toBe("找不到 Codex，不能開新的");
    expect(outgoing()).toEqual(["$speclink-lookup"]);
    await userEvent.type(note(), CMD_ENTER);
    await userEvent.click(give()!);
    await isClosed();
    await waitFor(() => expect(input()).toBe(pasted("$speclink-lookup")));
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("它在談的討論可以給它自己", async () => {
    const { input } = await openAtAgent({ work: work({ discussion: "export-format", skill: "speclink-discuss" }) }, flow([], talks));
    await pick("discuss");
    expect(isTicked("export-format")).toBe(true);
    expect(why(submit(OPEN))).toBe("export-format：已經有 agent 在做");
    await userEvent.click(give()!);
    await isClosed();
    await waitFor(() => expect(input()).toBe(pasted("/speclink-discuss export-format")));
  });

  it("從看板打開：沒有「放到輸入框」", async () => {
    await openPicker(flow([page]), [free()]);
    expect(give()).toBeNull();
  });

  it("主區是一般終端機：沒有「放到輸入框」", async () => {
    await openAtAgent({ agent: "terminal", state: null });
    expect(give()).toBeNull();
  });
});

describe("一次好幾個變更", () => {
  const names = ["add-export-page", "add-sso-login", "bulk-export"];

  it("兩個都跑品質關卡：按鈕寫出會開 2 個，各開一個", async () => {
    const { app } = await openPicker(flow(names.slice(0, 2).map((name) => started(name, 8, ready))));
    await pick("quality");
    await tick("add-export-page", "add-sso-login");
    expect(outgoing()).toEqual(["/speclink-quality add-export-page", "/speclink-quality add-sso-login"]);
    await userEvent.click(submit("開 2 個 agent 並開工"));
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-quality add-export-page", "/speclink-quality add-sso-login"]);
  });

  it("在主資料夾實作兩個：不能送出，說明可以改用 worktree；改了就可以", async () => {
    await openPicker(flow(names.slice(0, 2).map((name) => change(name))));
    await pick("apply");
    await tick("add-export-page", "add-sso-login");
    expect(submit("開 2 個 agent 並開工").disabled).toBe(true);
    expect(picker().getByText("主資料夾一次只能做一個，可以改用 worktree")).toBeTruthy();
    await userEvent.click(way("worktree"));
    expect(submit("開 2 個 agent 並開工").disabled).toBe(false);
  });

  it("用 worktree 實作：前一個建好才開下一個", async () => {
    const { app, backend, setRows } = await openPicker(flow(names.slice(0, 2).map((name) => change(name))));
    await pick("apply");
    await userEvent.click(way("worktree"));
    await tick("add-export-page", "add-sso-login");
    await userEvent.click(submit("開 2 個 agent 並開工"));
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
      await pick("apply");
      await userEvent.click(way("worktree"));
      await tick(...chosen);
    };
    await choose("add-export-page", "add-sso-login");
    await userEvent.click(submit("開 2 個 agent 並開工"));
    await isClosed();
    await clickSkills();
    await waitFor(() => list());
    await choose("bulk-export", "add-team-invites");
    expect(submit("開 2 個 agent 並開工").disabled).toBe(true);
    expect(picker().getByText("前一批還在開，等它開完再按")).toBeTruthy();
    await tick("add-team-invites");
    expect(submit(OPEN).disabled).toBe(false);
  });

  it("前一批還在開：選「主資料夾」勾兩個已經有 worktree 的，也不能送出", async () => {
    const copyOf = (name: string) => ({ branch: `speclink/${name}`, path: `/work/acme-web.worktrees/${name}` });
    const copied = ["bulk-export", "cleanup"].map((name) => started(name, 3, { worktree: copyOf(name) }));
    const { app } = await openPicker(flow([change("add-export-page"), change("add-sso-login"), ...copied]));
    await pick("apply");
    await userEvent.click(way("worktree"));
    await tick("add-export-page", "add-sso-login");
    await userEvent.click(submit("開 2 個 agent 並開工"));
    await isClosed();
    await clickSkills();
    await waitFor(() => list());
    await pick("apply");
    expect(way("主資料夾").checked).toBe(true);
    await tick("bulk-export", "cleanup");
    expect(submit("開 2 個 agent 並開工").disabled).toBe(true);
    expect(picker().getByText("前一批還在開，等它開完再按")).toBeTruthy();
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("一批裡有一個在主資料夾做：先開它，不等它建 worktree", async () => {
    const copyOf = (name: string) => ({ branch: `speclink/${name}`, path: `/work/acme-web.worktrees/${name}` });
    const [first, last] = ["bulk-export", "cleanup"].map((name) => started(name, 3, { worktree: copyOf(name) }));
    const { app, setRows } = await openPicker(flow([first, started("add-sso-login"), last]));
    await pick("apply");
    await tick("bulk-export", "add-sso-login", "cleanup");
    await userEvent.click(submit("開 3 個 agent 並開工"));
    await isClosed();
    await setRows([row({ address: "t19k", work: work({ change: "bulk-export", skill: "speclink-apply-with-worktree" }) })]);
    await waitFor(() => expect(prompts(app)).toHaveLength(3));
    expect(prompts(app)).toEqual([
      "/speclink-apply add-sso-login",
      "/speclink-apply-with-worktree bulk-export",
      "/speclink-apply-with-worktree cleanup",
    ]);
  });

  it("第二個開不起來：說明是哪一個與原因，已經開的不動，還沒開的不再開", async () => {
    let count = 0;
    const second = { start_agent: () => (++count === 2 ? Promise.reject({ kind: "failed", reason: "名稱重複" }) : "t18k") };
    const { app } = await openPicker(flow(names.map((name) => started(name, 8, ready))), [], second);
    await pick("quality");
    await tick(...names);
    await userEvent.click(submit("開 3 個 agent 並開工"));
    const alert = await picker().findByRole("alert");
    expect(alert.textContent).toContain("add-sso-login 沒有開起來");
    expect(alert.textContent).toContain("名稱重複");
    expect(alert.textContent).toContain("bulk-export");
    expect(app.calls("start_agent")).toHaveLength(2);
    // 已經開的不再勾著，直接再按一次就是把剩下的開完。
    expect(picker().queryByRole("checkbox", { name: "add-export-page" })).toBeNull();
    expect(names.slice(1).map(isTicked)).toEqual([true, true]);
    await userEvent.click(submit("開 2 個 agent 並開工"));
    await isClosed();
    expect(prompts(app).slice(2)).toEqual(["/speclink-quality add-sso-login", "/speclink-quality bulk-export"]);
  });

  it("整批用 worktree 的第一個就開不起來：跳窗留著", async () => {
    const failing = { start_agent: () => Promise.reject({ kind: "notConnected" }) };
    await openPicker(flow(names.slice(0, 2).map((name) => change(name))), [], failing);
    await pick("apply");
    await userEvent.click(way("worktree"));
    await tick("add-export-page", "add-sso-login");
    await userEvent.click(submit("開 2 個 agent 並開工"));
    const alert = await picker().findByRole("alert");
    expect(alert.textContent).toContain("add-export-page 沒有開起來");
    expect(alert.textContent).toContain("沒有連上 hc");
    // 跳窗已經說明，看板上不再說一次。
    expect(document.querySelector("main")!.textContent).not.toContain("沒有開起來");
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
    await openByKeys();
    await waitFor(() => expect(isTicked("bulk-export")).toBe(true));
    // 它正在做這個變更，所以現在不能再交給別人；寫得出原因。
    expect(picker().getAllByText(/已經有 agent 在做/).length).toBeGreaterThan(0);
    // 開著時再按一次沒有作用，也沒有送進終端機。
    expect(pressSkills()).toBe(true);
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
    await openByKeys();
    await waitFor(() => expect(document.activeElement).toBe(list()));
    await userEvent.keyboard(CMD_ENTER);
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
    await openByKeys();
    await waitFor(() => expect(isTicked("export-format")).toBe(true));
    expect(outgoing()).toEqual(["/speclink-propose --from-discussion export-format"]);
  });

  it.each<[string, Partial<Row>]>([
    ["在變更的 worktree 裡", { folder: `${COPY.path}/src` }],
    ["最後碰過那個變更", { work: work({ focus: "bulk-export" }) }],
  ])("主區的 agent 沒有標籤、%s：和看板一樣算它在做", async (_, extra) => {
    onMac();
    const terminals = fakeTerminals();
    const copy = started("bulk-export", 8, { ...ready, worktree: COPY });
    openApp(listed([row({ state: "idle", ...extra })]), {
      ...terminals.commands,
      read_board: () => flow([change("add-sso-login"), copy]),
    });
    await select("t17p");
    await openByKeys();
    await waitFor(() => expect(isTicked("bulk-export")).toBe(true));
    // 建議的下一步，不是沒有對象時的「討論」。
    expect(option("worktree-merge").getAttribute("aria-selected")).toBe("true");
  });

  it("新的 agent 一開就結束：主區沒有換，焦點才回到打開前的地方", async () => {
    let answer = (_: boolean) => {};
    const failed_to_start = () => new Promise<boolean>((done) => (answer = done));
    await openPicker(flow([]), [], { failed_to_start });
    await pick("improve");
    await userEvent.click(submit(OPEN));
    await isClosed();
    // 還在等它出現：這時打的字不能送到別的地方。
    await act(() => new Promise((done) => setTimeout(done, 20)));
    expect(document.activeElement).toBe(document.body);
    await act(async () => answer(true));
    expect(document.activeElement).toBe(main().getByRole("button", { name: "技能" }));
  });

  it("規則檔的詢問窗等跳窗關掉才出現", async () => {
    const asking = guideStatus([guideOf("claude", { enabled: null, state: "absent" })]);
    let status = guideStatus();
    const { app } = await openPicker(flow([]), [], { guide_status: () => status });
    status = asking;
    // hc 接回來時會再看一次。
    await app.send({ ...listed([]), connection: { state: "notRunning", version: null } });
    await app.send(listed([]));
    await waitFor(() => expect(app.calls("guide_status").length).toBeGreaterThan(1));
    expect(screen.getAllByRole("alertdialog")).toHaveLength(1);
    await userEvent.click(submit("關閉"));
    await waitFor(() => expect(screen.getByRole("alertdialog").getAttribute("aria-labelledby")).toBeTruthy());
    expect(screen.queryByRole("alertdialog", { name: "技能" })).toBeNull();
  });

  it("送出中專案移出清單，又在別的專案打開：前一次的回應不會關掉後來的", async () => {
    onMac();
    let answer = (_: string) => {};
    const [web, api] = [project("acme-web"), project("acme-api")];
    const app = openApp({ ...listed([]), projects: [web, api] }, {
      ...fakeTerminals().commands,
      read_board: () => flow([]),
      start_agent: () => new Promise<string>((done) => (answer = done)),
    });
    await screen.findByRole("main");
    await openByKeys();
    await waitFor(() => list());
    await pick("lookup");
    await userEvent.click(submit(OPEN));
    await app.send({ ...listed([]), projects: [api] });
    await isClosed();
    await openByKeys();
    await waitFor(() => list());
    await act(async () => answer("t18k"));
    expect(picker().getByText("acme-api")).toBeTruthy();
  });

  it("卡片「⋯」的「更多技能」：搭配那個變更；關閉後焦點回到「⋯」", async () => {
    await openBoard(flow([done, started("improve-search-ranking")]));
    const more = within(cardOf("bulk-export")).getByRole("button", { name: "bulk-export 的選單" });
    await userEvent.click(more);
    await userEvent.click(await screen.findByRole("menuitem", { name: "更多技能" }));
    await waitFor(() => expect(isTicked("bulk-export")).toBe(true));
    expect(option("quality").getAttribute("aria-selected")).toBe("true");
    await userEvent.click(submit("關閉"));
    await isClosed();
    await waitFor(() => expect(document.activeElement).toBe(more));
  });

  it("卡片的項目併在忙著的 agent 的「⋯」裡：從那裡打開，關閉後焦點回到那顆「⋯」", async () => {
    await openBoard(flow([done]), [
      free({ address: "t18k", state: "working", work: work({ change: "bulk-export", skill: "speclink-apply" }) }),
    ]);
    const more = within(cardOf("bulk-export")).getByRole("button", { name: "t18k 的選單" });
    await userEvent.click(more);
    await userEvent.click(await screen.findByRole("menuitem", { name: "更多技能" }));
    await waitFor(() => expect(isTicked("bulk-export")).toBe(true));
    await userEvent.click(submit("關閉"));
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
    expect(names.map(isTicked)).toEqual([true, true, true]);
    expect(picker().queryByRole("checkbox", { name: "add-export-page", checked: true })).toBeNull();
    expect(way("worktree").checked).toBe(true);
    await tick("add-team-invites");
    await userEvent.click(submit("開 2 個 agent 並開工"));
    await isClosed();
    expect(prompts(app)).toEqual(["/speclink-apply-with-worktree add-export-queue"]);
    expect(await main().findByText(/add-export-queue/, { selector: "[role=status] *" })).toBeTruthy();
  });

  it("沒有專案時快捷鍵沒有作用；專案移出清單時跳窗關閉", async () => {
    onMac();
    const app = openApp(listed([]), { read_board: () => board() });
    await app.send({ ...listed([]), projects: [] });
    expect(pressSkills()).toBe(false);
    await app.send(listed([]));
    await openByKeys();
    await waitFor(() => list());
    await app.send({ ...listed([]), projects: [] });
    await isClosed();
  });
});
