import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { emit } from "@tauri-apps/api/event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { editorText, typeInEditor } from "../../../../packages/ui/src/__tests__/helpers/codemirror";
import type { Board } from "../board";
import type { ProjectSettings } from "../projectSettings";
import type { HerdState, Project } from "../herdState";
import { fakeTerminals, main } from "./fakeTerminals";
import { onMac, press } from "./onMac";
import { agentList, board, group, herdState, openApp, openMenu, project, row, scan, select, speclinkStatus } from "./openApp";
import { isClosed, OPEN, openByKeys, option, pick, picker, submit } from "./pickerParts";

type Commands = Parameters<typeof openApp>[1];

const ACME = "/work/acme-web";

/** 後端目前的設定檔。 */
function projectSettings(workflow: Partial<ProjectSettings["workflow"]> = {}, extra: Partial<ProjectSettings> = {}): ProjectSettings {
  return {
    specDir: "speclink",
    app: { tools: ["claude"], customTools: [], parseError: null },
    workflow: {
      locale: "tw",
      specLocale: null,
      tdd: true,
      audit: false,
      worktree: false,
      conversation: null,
      context: "這是原本的說明",
      rules: { tasks: ["先寫失敗測試"] },
      review: { baseline: "extend", critical: [], warning: [], suggestion: [] },
      reviewBaselineSmells: [],
      subagentModel: { review: {}, verify: {}, choices: {} },
      builtinSubagentModels: { claude: ["opus"] },
      schemaArtifacts: ["proposal", "tasks"],
      schemaName: "spec-driven",
      schemaKnown: true,
      parseError: null,
      ...workflow,
    },
    configAgents: ["claude"],
    ...extra,
  };
}

const projects = (acme: Partial<Project> = {}) =>
  herdState({ projects: [project("acme-web", [row()], acme), project("acme-api", [row({ address: "t18k" })])] });

/** 打開 app，並準備好可以換掉內容的設定檔。 */
function start(commands: Commands = {}, first = projectSettings(), state: HerdState = projects()) {
  const terminals = fakeTerminals();
  const file = { now: first };
  const app = openApp(state, { ...terminals.commands, read_project_settings: () => file.now, read_schemas: () => [], ...commands });
  return {
    app,
    terminals,
    /** 別人改了設定檔。 */
    change: async (workflow: Partial<ProjectSettings["workflow"]>, extra: Partial<ProjectSettings> = {}) => {
      file.now = projectSettings({ ...file.now.workflow, ...workflow }, extra);
      await app.sendChanged("acme-web");
    },
  };
}

const openPage = async (name = "acme-web") => userEvent.click(within(await group(name)).getByRole("button", { name }));
const button = (name: string | RegExp) => main().getByRole<HTMLButtonElement>("button", { name });
const heading = (name: string) => main().findByRole("heading", { name });
const page = (name: string) =>
  userEvent.click(within(main().getByRole("navigation", { name: "專案設定分類" })).getByRole("button", { name }));

/** 從看板打開專案設定。 */
async function open(...args: Parameters<typeof start>) {
  const started = start(...args);
  await openPage();
  await userEvent.click(await main().findByRole("button", { name: "專案設定" }));
  await heading("專案說明");
  return started;
}
/** 從左欄的選單打開。 */
const openFromMenu = async (name: string) =>
  userEvent.click(await (await openMenu(name)).findByRole("menuitem", { name: "專案設定…" }));

/** 編輯中的內容。 */
const draft = () => editorText(screen.getByRole("main"));
/** 改專案說明，不儲存。 */
async function edit(text = "我的說明") {
  await userEvent.click(button("編輯"));
  typeInEditor(screen.getByRole("main"), text);
}
const question = () => screen.findByRole("alertdialog", { name: "要捨棄未儲存的修改嗎？" });
const answer = async (name: string) => userEvent.click(within(await question()).getByRole("button", { name }));
const asked = () => screen.queryByRole("alertdialog");
/** 按 Esc 回去；焦點先離開編輯器，才不會當成正在打字。 */
const goBack = async () => {
  act(() => (document.activeElement as HTMLElement).blur());
  await userEvent.keyboard("{Escape}");
};
/** 上方那一列的頁籤，與選取中的那一個。 */
const bar = () => within(main().getByRole("tablist", { name: "專案的頁面" }));
const tabs = () => bar().getAllByRole("tab").map((tab) => tab.textContent);
const tab = (name: string | RegExp) => bar().getByRole("tab", { name });
const chosen = () => bar().queryByRole("tab", { selected: true })?.textContent;
/** 正在設定哪個專案。 */
const configured = () => document.querySelector("aside [aria-current]")!.textContent;

afterEach(() => vi.unstubAllGlobals());

describe("打開專案設定", () => {
  it("從看板進入：上方那一列還在，「專案設定」是選取的；左欄照常列出 agent，並標出正在設定的專案", async () => {
    const archived = [{ name: "2026-12-01-old", date: "2026-12-01" }] as Board["archivedChanges"];
    const { app } = await open({ read_board: () => board([], { archivedChanges: archived }) });
    expect(main().getByText("這是原本的說明")).toBeTruthy();
    await waitFor(() => expect(tabs()).toEqual(["變更", "已封存1", "規格", "手冊"]));
    expect(chosen()).toBeUndefined();
    expect(button("專案設定").getAttribute("aria-pressed")).toBe("true");
    expect(within(await group("acme-api")).getByRole("button", { name: / t18k / })).toBeTruthy();
    expect(configured()).toContain("acme-web");
    expect(app.calls("read_project_settings")[0]).toEqual({ project: ACME });
    await app.expectAccessible();

    await goBack();
    expect(await heading("提案中")).toBeTruthy();
    expect(chosen()).toBe("變更");
    expect(button("專案設定").getAttribute("aria-pressed")).not.toBe("true");
  });

  it("從別的專案的選單進入，按 Esc 回去時是原本的終端機，沒有重新連線", async () => {
    const { terminals } = start();
    await select("t17p");
    await terminals.ready("t17p");
    await openFromMenu("acme-api");
    await heading("專案說明");
    expect(configured()).toContain("acme-api");

    await goBack();
    expect(configured()).toContain("t17p");
    expect(terminals.opened).toHaveLength(1);
    expect(terminals.latest("t17p").closed).toBe(false);
  });

  it.each(["變更", "規格"])("按上方的「%s」：離開專案設定並打開那一頁", async (name) => {
    await open();
    await userEvent.click(tab(name));
    await waitFor(() => expect(chosen()).toBe(name));
    expect(main().queryByRole("heading", { name: "專案說明" })).toBeNull();
    expect(asked()).toBeNull();
  });

  it("從別的專案的終端機打開的，按上方的頁也是正在設定的那個專案", async () => {
    const { terminals } = start();
    await select("t17p");
    await terminals.ready("t17p");
    await openFromMenu("acme-api");
    await heading("專案說明");
    await userEvent.click(tab("規格"));
    await waitFor(() => expect(chosen()).toBe("規格"));
    expect(configured()).toContain("acme-api");
  });

  it("有修改時按上方的頁先問；「繼續編輯」留在原地，「捨棄」才過去", async () => {
    await open();
    await edit();
    await userEvent.click(tab("變更"));
    await answer("繼續編輯");
    expect(draft()).toBe("我的說明");
    expect(chosen()).toBeUndefined();
    await userEvent.click(tab("變更"));
    await answer("捨棄");
    expect(await heading("提案中")).toBeTruthy();
  });

  it("封存了一個變更：上方的數量跟著變", async () => {
    let archivedChanges: Board["archivedChanges"] = [];
    const { app } = await open({ read_board: () => board([], { archivedChanges }) });
    await waitFor(() => expect(tabs()[1]).toBe("已封存0"));
    archivedChanges = [{ name: "2026-12-01-old", date: "2026-12-01" }] as Board["archivedChanges"];
    await app.sendChanged("acme-web");
    await waitFor(() => expect(tabs()[1]).toBe("已封存1"));
  });

  it("要不要捨棄的對話框和「加入專案」是同一種樣子", async () => {
    await open();
    await edit();
    await userEvent.click(tab("變更"));
    const look = (dialog: HTMLElement, cancel: string) =>
      [within(dialog).getByRole("heading"), within(dialog).getByRole("button", { name: cancel })].map((one) => one.className);
    const asking = look(await question(), "繼續編輯");
    await answer("繼續編輯");
    await userEvent.click(screen.getByRole("button", { name: "加入專案" }));
    expect(look(await screen.findByRole("alertdialog", { name: "加入專案" }), "取消")).toEqual(asking);
    expect(asking[0]).toContain("text-lg");
  });

  it("鍵盤移到上方的頁籤時不會離開，按 Enter 才過去", async () => {
    await open();
    act(() => tab("規格").focus());
    expect(await heading("專案說明")).toBeTruthy();
    await userEvent.keyboard("{Enter}");
    await waitFor(() => expect(chosen()).toBe("規格"));
  });

  it("再按一次「專案設定」沒有作用；按「技能」打開跳窗，修改都留著", async () => {
    await open();
    await edit();
    await userEvent.click(button("專案設定"));
    expect(asked()).toBeNull();
    expect(draft()).toBe("我的說明");
    await userEvent.click(button("技能"));
    expect(picker().getByText("acme-web")).toBeTruthy();
    await userEvent.keyboard("{Escape}");
    await isClosed();
    expect(draft()).toBe("我的說明");
  });

  it("從專案設定打開 app 的設定，返回之後還在專案設定的同一頁；再按 Esc 回到原本的地方", async () => {
    await open();
    await page("產出規則");
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    expect(main().queryByRole("heading", { name: "產出規則" })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "離開設定" }));
    expect(await heading("產出規則")).toBeTruthy();
    await userEvent.keyboard("{Escape}");
    expect(await heading("提案中")).toBeTruthy();
  });

  it("按 Esc 也回去；正在打字時不會，有沒儲存的修改時先問", async () => {
    await open();
    await userEvent.keyboard("{Escape}");
    expect(await heading("提案中")).toBeTruthy();

    await userEvent.click(await main().findByRole("button", { name: "專案設定" }));
    await heading("專案說明");
    await edit();
    act(() => main().getByRole("textbox").focus());
    await userEvent.keyboard("{Escape}");
    expect(asked()).toBeNull();
    expect(draft()).toBe("我的說明");

    await goBack();
    await question();
    // 對話框先用掉這個 Esc，等於「繼續編輯」。
    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(asked()).toBeNull());
    expect(draft()).toBe("我的說明");
  });

  it("沒有技能的提示可以直接到那個專案的「AI 工具」；有沒儲存的修改時先問", async () => {
    await open({ start_agent: () => Promise.reject({ kind: "skillMissing", agent: "codex" }) });
    await userEvent.click(screen.getByRole("button", { name: "在 acme-api 開新的 agent" }));
    await screen.findByText("acme-api 沒有 Codex 的 Speclink 技能");
    await edit();
    await userEvent.click(screen.getByRole("button", { name: "到「AI 工具」安裝" }));
    await answer("捨棄");
    await heading("AI 工具");
    expect(configured()).toContain("acme-api");
  });

  it("提示說的就是正在設定的專案時，只換到「AI 工具」那一頁，修改留著", async () => {
    await open({ start_agent: () => Promise.reject({ kind: "skillMissing", agent: "codex" }) });
    await edit();
    await userEvent.click(screen.getByRole("button", { name: "在 acme-web 開新的 agent" }));
    await userEvent.click(await screen.findByRole("button", { name: "到「AI 工具」安裝" }));
    await waitFor(() => expect(screen.queryByText(/也可以在專案的 \.speclink\.yaml/)).toBeNull());
    await heading("AI 工具");
    expect(asked()).toBeNull();
    await page("專案說明");
    expect(draft()).toBe("我的說明");
  });

  it.each<[string, Commands]>([
    ["還沒送出就知道沒有", { read_skills: () => ({ ...scan("claude"), skills: [] }) }],
    ["送出時才發現沒有", { start_agent: () => Promise.reject({ kind: "skillMissing", agent: "claude" }) }],
  ])("技能跳窗%s：也可以直接到「AI 工具」，跳窗關掉，修改留著", async (_, commands) => {
    onMac();
    await open(commands);
    await edit();
    await openByKeys();
    await waitFor(() => option("discuss"));
    await pick("lookup");
    if (commands!.start_agent) await userEvent.click(submit(OPEN));
    await userEvent.click(await picker().findByRole("button", { name: "到「AI 工具」安裝" }));
    await isClosed();
    await heading("AI 工具");
    await page("專案說明");
    expect(draft()).toBe("我的說明");
  });

  it.each([{ state: "none" }, { state: "needsAdopt", renames: false }, { state: "remote" }])(
    "$state 的專案沒有這一項",
    async (status) => {
      start({ project_speclink: () => speclinkStatus(status as never) });
      await openPage();
      await main().findByRole("tablist", { name: "專案的頁面" });
      await waitFor(() => expect(main().queryByText("讀取中…")).toBeNull());
      expect(main().queryByRole("button", { name: "專案設定" })).toBeNull();
      expect((await openMenu("acme-web")).queryByRole("menuitem", { name: "專案設定…" })).toBeNull();
    },
  );

  it("讀不懂設定檔的專案也有，打開之後說明原因", async () => {
    const reason = "`remote:` 少了網址";
    start({
      project_speclink: () => speclinkStatus({ state: "broken", reason } as never),
      read_project_settings: () => Promise.reject(reason),
    });
    await openFromMenu("acme-web");
    expect(await main().findByText(reason)).toBeTruthy();
    // 沒有看板，上方只有「Agent」與開 agent 的按鈕。
    expect(tabs()).toEqual(["Agent1"]);
    expect([chosen(), button("專案設定").getAttribute("aria-pressed")]).toEqual([undefined, "true"]);
    expect(button("開 Claude Code")).toBeTruthy();
    await userEvent.click(tab(/^Agent/));
    await waitFor(() => expect(chosen()).toBe("Agent1"));
    expect(main().getByText("讀不懂這個專案的 Speclink 設定")).toBeTruthy();
  });

  it("設定檔壞掉時打開，修好之後上方換成四頁", async () => {
    let state = "broken";
    const { change } = start(
      { project_speclink: () => speclinkStatus({ state, reason: "第 3 行讀不懂" } as never) },
      projectSettings({ parseError: "第 3 行讀不懂" }),
    );
    await openFromMenu("acme-web");
    await heading("專案說明");
    expect(tabs()).toEqual(["Agent1"]);
    state = "ready";
    await change({ parseError: null });
    await waitFor(() => expect(tabs()).toEqual(["變更", "已封存0", "規格", "手冊"]));
    expect(main().queryByRole("button", { name: "開 Claude Code" })).toBeNull();
  });

  it("設定檔壞掉，hc 又停了：不能開 agent", async () => {
    const { app } = start({ project_speclink: () => speclinkStatus({ state: "broken", reason: "第 3 行讀不懂" } as never) });
    await openFromMenu("acme-web");
    await heading("專案說明");
    expect(button("開 Claude Code").disabled).toBe(false);
    await app.send({ ...projects(), connection: { state: "notRunning", version: null } });
    expect(button("開 Claude Code").disabled).toBe(true);
  });

  it("在終端機裡啟用之後，再打開選單就有這一項", async () => {
    let state = "none";
    start({ project_speclink: () => speclinkStatus({ state } as never) });
    expect((await openMenu("acme-web")).queryByRole("menuitem", { name: "專案設定…" })).toBeNull();
    await userEvent.keyboard("{Escape}");
    state = "ready";
    expect(await (await openMenu("acme-web")).findByRole("menuitem", { name: "專案設定…" })).toBeTruthy();
  });

  it("專案被移出清單：沒有修改時離開，有修改時留著", async () => {
    const { app } = await open();
    const removed = herdState({ projects: [project("acme-api")] });
    await edit();
    await app.send(removed);
    expect(draft()).toBe("我的說明");
    await userEvent.click(button("取消"));
    await waitFor(() => expect(main().queryByRole("heading", { name: "專案說明" })).toBeNull());
  });

  it("移出之後又放回來：修改還在，並重新監看、補讀一次", async () => {
    const { app } = await open();
    await edit();
    await app.send(herdState({ projects: [project("acme-api")] }));
    // 移出的這段期間檔案改變了：後端不看清單以外的專案，監看就停了。
    await app.sendChanged("acme-web");
    const count = (command: string) => app.calls(command).length;
    const before = [count("watch_board"), count("read_project_settings")];
    await app.send(projects());
    await waitFor(() => expect([count("watch_board"), count("read_project_settings")]).toEqual(before.map((n) => n + 1)));
    expect(app.calls("watch_board").pop()).toEqual({ project: ACME });
    expect(draft()).toBe("我的說明");
  });

  it("hc 停掉時設定還在", async () => {
    const { app } = await open();
    await app.send({ ...projects(), connection: { state: "notRunning", version: null } });
    expect(main().getByRole("heading", { name: "專案說明" })).toBeTruthy();
    expect(button("請 agent 更新").disabled).toBe(true);
  });

  it("⌘T 開在正在設定的專案", async () => {
    onMac();
    const { app } = start({ start_agent: () => new Promise(() => {}) });
    await openPage();
    await openFromMenu("acme-api");
    await heading("專案說明");
    await act(async () => void press("t"));
    await waitFor(() => expect(app.calls("start_agent")).toHaveLength(1));
    expect(app.calls("start_agent")[0]).toMatchObject({ start: { project: "/work/acme-api" } });
  });

  it("⌘⇧N 的技能跳窗用正在設定的專案", async () => {
    onMac();
    start();
    await openPage();
    await openFromMenu("acme-api");
    await heading("專案說明");
    await openByKeys();
    expect(picker().getByText("acme-api")).toBeTruthy();
    await waitFor(() => option("discuss"));
  });
});

describe("六頁", () => {
  it("每一頁都打得開，沒有無障礙問題", async () => {
    const { app } = await open();
    for (const name of ["產出規則", "審查規則", "子代理模型"]) {
      await page(name);
      await heading(name);
      await app.expectAccessible();
    }
    const named = (role: string, names: string[]) => {
      for (const name of names) expect(main().getByRole(role, { name })).toBeTruthy();
      expect(main().getAllByRole(role)).toHaveLength(names.length);
    };
    await page("產出流程");
    await heading("產出流程");
    named("combobox", ["使用中的產出流程", "locale", "spec_locale", "對話用語"]);
    named("switch", ["tdd", "audit", "worktree"]);
    await app.expectAccessible({ labelled: true });
    await page("AI 工具");
    named("switch", ["claude", "codex", "copilot", "pi", "cursor"]);
    await app.expectAccessible({ labelled: true });
  });

  it("改產出規則：只送出那一張卡", async () => {
    const { app } = await open();
    await page("產出規則");
    await userEvent.click(button("編輯"));
    typeInEditor(main().getByRole("region", { name: "tasks" }), "\n更新文件", { append: true });
    await userEvent.click(button(/^儲存/));
    await waitFor(() => expect(app.calls("write_workflow_content")).toHaveLength(1));
    expect(app.calls("write_workflow_content")).toEqual([
      { project: ACME, content: { rules: [["proposal", []], ["tasks", ["先寫失敗測試", "更新文件"]]] } },
    ]);
    expect(await main().findByText("更新文件")).toBeTruthy();
  });

  it("每一種儲存都交給對應的動作", async () => {
    const { app } = await open();
    await edit();
    await userEvent.click(button(/^儲存/));
    await waitFor(() => expect(app.calls("write_workflow_content")).toEqual([{ project: ACME, content: { context: "我的說明" } }]));
    await page("產出流程");
    await userEvent.click(main().getByRole("switch", { name: "audit" }));
    await userEvent.click(button("儲存"));
    await waitFor(() => expect(app.calls("write_workflow_fields")).toEqual([
      { project: ACME, fields: { locale: "tw", specLocale: null, tdd: true, audit: true, worktree: false, conversation: null } },
    ]));
    await page("AI 工具");
    await userEvent.click(main().getByRole("switch", { name: "codex" }));
    await userEvent.click(button("儲存"));
    await waitFor(() => expect(app.calls("write_tools")).toEqual([{ project: ACME, tools: ["claude", "codex"] }]));
  });

  it("設定檔有語法錯誤：前五頁說明原因、不能儲存，「AI 工具」照常可用", async () => {
    await open({}, projectSettings({ context: null, rules: {}, parseError: "第 3 行少了一個引號" }));
    for (const name of ["專案說明", "產出規則", "審查規則", "子代理模型"]) {
      await page(name);
      expect(main().getByText(/第 3 行少了一個引號/)).toBeTruthy();
      expect(button("編輯").disabled).toBe(true);
    }
    await page("產出流程");
    expect(main().getByText(/第 3 行少了一個引號/)).toBeTruthy();
    expect(button("儲存").disabled).toBe(true);
    await page("AI 工具");
    expect(main().queryByText(/第 3 行少了一個引號/)).toBeNull();
    expect(button("儲存").disabled).toBe(false);
  });

  it("寫不進去：說明原因，修改的內容還在", async () => {
    await open({ write_workflow_content: () => Promise.reject("error.noSpecs") });
    await edit();
    await userEvent.click(button(/^儲存/));
    expect(await main().findByText("這個專案的資料夾裡沒有規格")).toBeTruthy();
    expect(draft()).toBe("我的說明");
  });

  it("讀不到：整頁說明原因，可以重試", async () => {
    let broken = true;
    const read = () => (broken ? Promise.reject("error.notFolder") : projectSettings());
    const { app } = start({ read_project_settings: read });
    await openPage();
    await userEvent.click(await main().findByRole("button", { name: "專案設定" }));
    expect(await main().findByText("讀不到這個專案的設定")).toBeTruthy();
    expect(main().getByText("找不到這個資料夾")).toBeTruthy();
    await app.expectAccessible();
    broken = false;
    await userEvent.click(button("再試一次"));
    expect(await main().findByText("這是原本的說明")).toBeTruthy();
  });

  it("打開產出流程的資料夾", async () => {
    const custom = { name: "mine", source: "project", path: "/work/acme-web/speclink/schemas/mine", artifactIds: [], artifacts: [], error: null };
    const { app } = await open({ read_schemas: () => [custom] });
    await page("產出流程");
    await userEvent.click(await main().findByRole("button", { name: /資料夾/ }));
    expect(app.calls("reveal_schema")).toEqual([{ project: ACME, path: custom.path }]);
  });
});

it("主區正在看的那一個是收起來的：從專案設定回來不算換，仍是收起來的", async () => {
  const { terminals } = start({}, projectSettings(), herdState({ projects: [project("acme-web", [row({ address: "t1" }), row({ address: "t218", parent: "t1", depth: 1 })])] }));
  await select("t218");
  await terminals.ready("t218");
  await userEvent.click(screen.getByRole("button", { name: "收起 t1 開的終端機" }));
  await openFromMenu("acme-web");
  await goBack();
  expect(main().getByText("t218")).toBeTruthy();
  expect(screen.getByRole("button", { name: "展開 t1 開的終端機" })).toBeTruthy();
  expect(document.querySelector("aside [aria-current]")).toBeNull();
});

describe("沒有儲存的修改", () => {
  it("點左欄的 agent 先問；「繼續編輯」留在原地，「捨棄」才過去", async () => {
    const { app, terminals } = await open();
    await edit();
    await select("t17p");
    await question();
    await app.expectAccessible({ menuOpen: true });
    expect(terminals.opened).toEqual([]);
    await answer("繼續編輯");
    expect(draft()).toBe("我的說明");
    await select("t17p");
    await answer("捨棄");
    await terminals.ready("t17p");
    expect(main().queryByRole("heading", { name: "專案說明" })).toBeNull();
  });

  it("⌘J 要到收起來的 agent：選「繼續編輯」時不展開，選「捨棄」才展開", async () => {
    onMac();
    const state = herdState({
      projects: [project("acme-web", [row({ address: "t1" }), row({ address: "t218", parent: "t1", depth: 1, state: "blocked" })])],
    });
    await open({}, projectSettings(), state);
    const arrow = () => screen.getByRole("button", { name: /t1 開的終端機$/ }).getAttribute("aria-expanded");
    await userEvent.click(screen.getByRole("button", { name: "收起 t1 開的終端機" }));
    await edit();
    await act(async () => void press("j"));
    await answer("繼續編輯");
    expect([draft(), arrow()]).toEqual(["我的說明", "false"]);
    await act(async () => void press("j"));
    await answer("捨棄");
    expect(arrow()).toBe("true");
    expect(document.querySelector("aside [aria-current]")!.textContent).toContain("t218");
  });

  it("問的時候 agent 換到了別的專案：選「捨棄」後，在新的專案裡展開它", async () => {
    onMac();
    const t218 = row({ address: "t218", parent: "t1", state: "blocked" });
    const api = [row({ address: "t1" }), row({ address: "t2", parent: "t1", depth: 1 })];
    const { app } = await open({}, projectSettings(), herdState({ projects: [project("acme-web", [t218]), project("acme-api", api)] }));
    await userEvent.click(screen.getByRole("button", { name: "收起 t1 開的終端機" }));
    await edit();
    await act(async () => void press("j"));
    await question();
    await app.send(herdState({ projects: [project("acme-web"), project("acme-api", [...api, { ...t218, depth: 1 }])] }));
    await answer("捨棄");
    expect(within(await group("acme-api")).getByRole("button", { name: "收起 t1 開的終端機" })).toBeTruthy();
    expect(document.querySelector("aside [aria-current]")!.textContent).toContain("t218");
  });

  it.each<[string, () => Promise<unknown>]>([
    ["按 Esc 回去", goBack],
    ["打開別的專案", () => openPage("acme-api")],
    ["打開別的專案的設定", () => openFromMenu("acme-api")],
    ["打開設定", () => userEvent.click(screen.getByRole("button", { name: "設定" }))],
    ["打開在搜尋找到的 agent", async () => {
      await userEvent.click(screen.getByRole("button", { name: "搜尋" }));
      await userEvent.keyboard("t18k{Enter}");
    }],
  ])("%s之前先問", async (_, leave) => {
    await open();
    await edit();
    await leave();
    await answer("繼續編輯");
    expect(draft()).toBe("我的說明");
    await leave();
    await answer("捨棄");
    await waitFor(() => expect(main().queryByText("我的說明")).toBeNull());
    expect(asked()).toBeNull();
  });

  it.each(["j", ","] as const)("按 ⌘%s 之前先問；正在問的時候再按沒有作用", async (key) => {
    onMac();
    const state = projects();
    state.projects[1].rows = [row({ address: "t18k", state: "blocked", waiting: "permission" })];
    const { terminals } = await open({}, projectSettings(), state);
    await edit();
    const again = () => act(async () => void press(key));
    await again();
    await question();
    await again();
    await answer("繼續編輯");
    expect(draft()).toBe("我的說明");
    expect(terminals.opened).toEqual([]);
    await again();
    await answer("捨棄");
    await waitFor(() => expect(main().queryByRole("heading", { name: "專案說明" })).toBeNull());
    if (key === "j") await terminals.ready("t18k");
    else expect(screen.getByRole("button", { name: "離開設定" })).toBeTruthy();
  });

  it("點通知之前先問；選「捨棄」才到那個 agent", async () => {
    const { app, terminals } = await open();
    await edit();
    await app.openAgent("t18k");
    await answer("繼續編輯");
    expect(draft()).toBe("我的說明");
    expect(terminals.opened).toEqual([]);
    await app.openAgent("t18k");
    await answer("捨棄");
    await terminals.ready("t18k");
    expect(main().queryByRole("heading", { name: "專案說明" })).toBeNull();
  });

  it("六頁之間切換不問，修改留著；存好之後離開也不問", async () => {
    await open();
    await edit();
    await page("產出規則");
    expect(asked()).toBeNull();
    await page("專案說明");
    expect(draft()).toBe("我的說明");
    await userEvent.click(button(/^儲存/));
    await main().findByText("我的說明");
    await goBack();
    expect(asked()).toBeNull();
    expect(await heading("提案中")).toBeTruthy();
  });

  it("再選一次同一個專案的設定時不問，修改留著", async () => {
    await open();
    await edit();
    await openFromMenu("acme-web");
    expect(asked()).toBeNull();
    expect(draft()).toBe("我的說明");
  });

  it("這時開的 agent 出現了：先問，選「繼續編輯」就不再切過去", async () => {
    const { app } = await open({ start_agent: () => "t19m" });
    await edit();
    await userEvent.click(screen.getByRole("button", { name: "在 acme-api 開新的 agent" }));
    const appeared = projects();
    appeared.projects[1].rows.push(row({ address: "t19m" }));
    await app.send(appeared);
    await answer("繼續編輯");
    await app.send({ ...appeared });
    expect(asked()).toBeNull();
    expect(draft()).toBe("我的說明");
  });

  it("結束 app 之前先問：有修改時才請後端攔住，選「捨棄」才結束", async () => {
    const { app } = await open();
    expect(app.calls("hold_quit")).toEqual([{ hold: false }]);
    await edit();
    expect(app.calls("hold_quit").pop()).toEqual({ hold: true });
    await act(() => emit("quit-asked"));
    await answer("繼續編輯");
    expect(app.calls("quit_app")).toEqual([]);
    expect(draft()).toBe("我的說明");
    await act(() => emit("quit-asked"));
    await answer("捨棄");
    expect(app.calls("quit_app")).toHaveLength(1);
  });

  it("正在問要不要結束時，剛開的 agent 出現了：問的還是同一件事，捨棄之後就結束", async () => {
    const { app, terminals } = await open({ start_agent: () => "t19m" });
    await edit();
    await userEvent.click(screen.getByRole("button", { name: "在 acme-api 開新的 agent" }));
    await act(() => emit("quit-asked"));
    await question();
    const appeared = projects();
    appeared.projects[1].rows.push(row({ address: "t19m" }));
    await app.send(appeared);
    await answer("捨棄");
    expect(app.calls("quit_app")).toHaveLength(1);
    expect(terminals.opened).toEqual([]);
  });

  it("取消修改之後，後端不再攔住結束", async () => {
    const { app } = await open();
    await edit();
    await userEvent.click(button("取消"));
    expect(app.calls("hold_quit").pop()).toEqual({ hold: false });
  });
});

describe("檔案在這段期間改變", () => {
  it("說明檔案改變了，修改還在；儲存只寫專案說明", async () => {
    const { app, change } = await open();
    await edit();
    await change({ context: "agent 寫的說明", rules: { tasks: ["agent 加的規則"] } });
    expect(await main().findByText("設定檔剛剛被改過")).toBeTruthy();
    expect(draft()).toBe("我的說明");
    await app.expectAccessible();
    await userEvent.click(button(/^儲存/));
    await waitFor(() => expect(app.calls("write_workflow_content")).toEqual([{ project: ACME, content: { context: "我的說明" } }]));
    expect(app.calls("write_workflow_fields")).toEqual([]);
  });

  it("沒有修改時直接換成新的內容；別的專案的改變不理會", async () => {
    const { app, change } = await open();
    const reads = () => app.calls("read_project_settings").length;
    await waitFor(() => expect(app.calls("watch_board").pop()).toEqual({ project: ACME }));
    await change({ context: "agent 寫的說明" });
    expect(await main().findByText("agent 寫的說明")).toBeTruthy();
    const before = reads();
    await app.sendChanged("acme-api");
    expect(reads()).toBe(before);
  });

  it("重讀還沒回來時存檔：等它讀完才寫，舊的內容不會蓋掉剛存好的", async () => {
    let answerLate: ((settings: ProjectSettings) => void) | null = null;
    let late = false;
    const read = () => (late ? new Promise((resolve) => (answerLate = resolve)) : projectSettings());
    const { app } = await open({ read_project_settings: read });
    // 開始監看之後會補讀一次。
    await waitFor(() => expect(app.calls("read_project_settings")).toHaveLength(2));
    await edit();
    late = true;
    await app.sendChanged("acme-web");
    await waitFor(() => expect(answerLate).not.toBeNull());
    await userEvent.click(button(/^儲存/));
    expect(app.calls("write_workflow_content")).toEqual([]);
    await act(async () => answerLate!(projectSettings()));
    await waitFor(() => expect(app.calls("write_workflow_content")).toHaveLength(1));
    expect(await main().findByText("我的說明")).toBeTruthy();
    expect(main().queryByText("這是原本的說明")).toBeNull();
  });

  it("離開之後不再監看；回到看板時看板照常更新", async () => {
    const { app } = await open();
    await goBack();
    await heading("提案中");
    await waitFor(() => expect(app.calls("watch_board").pop()).toEqual({ project: ACME }));
    const reads = app.calls("read_project_settings").length;
    await app.sendChanged("acme-web");
    expect(app.calls("read_project_settings")).toHaveLength(reads);
  });
});

describe("請 agent 更新專案說明", () => {
  const ask = () => button("請 agent 更新");

  it("開一個新的 agent 執行更新設定的技能，範圍是專案說明，並進入它的終端機", async () => {
    const { app, terminals } = await open({ start_agent: () => "t19m" });
    await userEvent.click(ask());
    expect(app.calls("start_agent")).toEqual([
      { start: { project: ACME, agent: "claude", prompt: "/speclink-config 只更新專案說明", display: expect.anything() } },
    ]);
    const appeared = projects();
    appeared.projects[0].rows.push(row({ address: "t19m" }));
    await app.send(appeared);
    await terminals.ready("t19m");
    expect(main().queryByRole("heading", { name: "專案說明" })).toBeNull();
  });

  it("預設的 agent 沒有這個技能時，用有技能的那一種，寫法跟著換", async () => {
    const { app } = await open({ start_agent: () => new Promise(() => {}) }, projectSettings({}, { configAgents: ["codex"] }));
    await userEvent.click(ask());
    expect(app.calls("start_agent")[0]).toMatchObject({ start: { agent: "codex", prompt: "$speclink-config 只更新專案說明" } });
    await waitFor(() => expect(ask().disabled).toBe(true));
  });

  it("改到一半時不能按，旁邊寫出先儲存或捨棄", async () => {
    const { app } = await open();
    await edit();
    expect(ask().disabled).toBe(true);
    expect(main().getByText("先儲存或捨棄修改")).toBeTruthy();
    await app.expectAccessible();
  });

  it("專案沒有這個技能：說明要替哪一種 agent 安裝；到「AI 工具」裝好之後就能按", async () => {
    const { change } = await open({}, projectSettings({}, { configAgents: [] }));
    expect(ask().disabled).toBe(true);
    expect(main().getByText("acme-web 沒有 Claude Code 的 Speclink 技能")).toBeTruthy();
    await userEvent.click(button("到「AI 工具」安裝"));
    await heading("AI 工具");
    await change({}, { configAgents: ["claude"] });
    await page("專案說明");
    await waitFor(() => expect(ask().disabled).toBe(false));
  });

  it("預設是還沒有技能可以裝的 agent：說明要裝的是另一種", async () => {
    const list = agentList({ claude: { installed: false } }, { default: "antigravity" });
    await open({ list_agents: () => list }, projectSettings({}, { configAgents: ["claude"] }));
    expect(await main().findByText("acme-web 沒有 Codex 的 Speclink 技能")).toBeTruthy();
    expect(ask().disabled).toBe(true);
  });

  it("不會開使用者隱藏的 agent：說明預設的那一種沒有技能", async () => {
    const list = agentList({ codex: { hidden: true } });
    await open({ list_agents: () => list }, projectSettings({}, { configAgents: ["codex"] }));
    expect(await main().findByText("acme-web 沒有 Claude Code 的 Speclink 技能")).toBeTruthy();
    expect(ask().disabled).toBe(true);
  });

  it("專案有技能，但沒有能用它的 agent：不請使用者去安裝技能", async () => {
    const gone = { installed: false };
    const list = agentList({ claude: gone, codex: { hidden: true }, pi: gone }, { default: "antigravity" });
    const { app } = await open({ list_agents: () => list });
    expect(await main().findByText("找不到有 speclink 技能的 agent")).toBeTruthy();
    expect(ask().disabled).toBe(true);
    expect(main().queryByRole("button", { name: "到「AI 工具」安裝" })).toBeNull();
    await app.expectAccessible();
  });
});
