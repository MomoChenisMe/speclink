import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { fakeTerminals, main } from "./fakeTerminals";
import { onMac } from "./onMac";
import { agentList, group, herdState, menuButton, menuLine, openApp, openLine, openMenu, project, row, rowsIn, select } from "./openApp";

const DISPLAY = { bg: "#ffffff", fg: "#1f2328", cursor: "#1f2328", cell: [1, 1] };
const two = (rows = [row()]) => herdState({ projects: [project("acme-web", rows), project("acme-api")] });
const plus = (name: string) => screen.findByRole<HTMLButtonElement>("button", { name: `在 ${name} 開新的 agent` });
/** 選單每一項的文字，依順序；不含最下面會打開子選單的（`openLine`，模型與思考程度見 models.test.tsx）。 */
const items = () => [...document.querySelectorAll("[role^=menuitem]:not([aria-haspopup])")].map((item) => item.textContent);

/** 開好 3 秒之後，後端回答每一個有沒有一開就以錯誤結束。 */
const opened = {
  answers: new Map<unknown, (failed: boolean) => void>(),
  wait: ({ address }: Record<string, unknown>) => new Promise((resolve) => opened.answers.set(address, resolve)),
  after3s: (address: string, failed: boolean) => act(async () => opened.answers.get(address)!(failed)),
};

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("按「＋」開預設的 agent", () => {
  it("開好之後選取它，並取得鍵盤焦點；等的時候不能重複按", async () => {
    const terminals = fakeTerminals();
    const app = openApp(two(), { ...terminals.commands, start_agent: () => "t18k" });
    await userEvent.click(await plus("acme-web"));
    // 沒有寫哪一種：由後端決定預設的是誰。
    expect(app.calls("start_agent")).toEqual([{ start: { project: "/work/acme-web", display: DISPLAY } }]);
    expect((await plus("acme-web")).disabled).toBe(true);
    expect((await plus("acme-web")).getAttribute("aria-busy")).toBe("true");
    expect((await plus("acme-api")).disabled).toBe(true);
    await app.expectAccessible();

    await app.send(two([row(), row({ address: "t18k", state: null })]));
    await terminals.ready("t18k");
    expect(rowsIn(await group("acme-web"))[1].getAttribute("aria-current")).toBe("page");
    await waitFor(() => expect(terminals.region("t18k").contains(document.activeElement)).toBe(true));
    expect((await plus("acme-web")).disabled).toBe(false);
  });

  it.each([
    ["留在原本的畫面", []],
    ["去了別的地方", ["acme-api", "設定", "離開設定"]],
  ])("開了 3 秒還沒出現在清單上，使用者%s：說明沒有開起來，也不會之後突然切過去", async (_, places) => {
    const app = openApp(two(), { start_agent: () => "t18k", failed_to_start: opened.wait });
    await userEvent.click(await plus("acme-web"));
    for (const name of places) await userEvent.click(screen.getByRole("button", { name }));
    // 開好之前不能再開別的。
    expect((await plus("acme-web")).disabled).toBe(true);
    expect(app.calls("failed_to_start")).toEqual([{ address: "t18k" }]);
    await opened.after3s("t18k", false);
    expect((await plus("acme-web")).disabled).toBe(false);
    expect(await screen.findByText("沒有開起來")).toBeTruthy();
    expect(screen.getByText("它可能一開就結束了。可以開一個終端機自己執行看看，原因會印在上面。")).toBeTruthy();
    await app.send(two([row(), row({ address: "t18k" })]));
    expect(rowsIn(await group("acme-web")).filter((one) => one.hasAttribute("aria-current"))).toEqual([]);
  });

  // 指令打錯字時要等 shell 讀完設定檔才會結束，左欄可能先看到它。
  it.each([
    ["以錯誤結束", true],
    ["是使用者關掉、自己離開或移出專案的", false],
  ])("先出現在清單上，3 秒內又不見了，%s：失敗時才說沒有開起來", async (_, failed) => {
    const app = openApp(two(), { ...fakeTerminals().commands, start_agent: () => "t18k", failed_to_start: opened.wait });
    await userEvent.click(await plus("acme-web"));
    await app.send(two([row(), row({ address: "t18k", state: null })]));
    // 出現之後就可以再開別的。
    expect((await plus("acme-web")).disabled).toBe(false);
    await app.send(two());
    await opened.after3s("t18k", failed);
    if (failed) expect(await screen.findByText("沒有開起來")).toBeTruthy();
    else expect(screen.queryByText("沒有開起來")).toBeNull();
  });

  it("3 秒內又開了另一個：前一個沒有開起來時照樣說明，後一個照樣切換過去", async () => {
    const addresses = ["t18k", "t18m"];
    const app = openApp(two(), {
      ...fakeTerminals().commands,
      start_agent: () => addresses.shift(),
      failed_to_start: opened.wait,
    });
    await userEvent.click(await plus("acme-web"));
    await app.send(two([row(), row({ address: "t18k" })]));
    await userEvent.click(await plus("acme-web"));
    await app.send(two());
    await opened.after3s("t18k", true);
    expect(await screen.findByText("沒有開起來")).toBeTruthy();
    expect((await plus("acme-web")).disabled).toBe(true);
    await app.send(two([row(), row({ address: "t18m" })]));
    expect(rowsIn(await group("acme-web"))[1].getAttribute("aria-current")).toBe("page");
  });

  it("等的時候點了別的 agent 的網址：從沒出現過的照樣說明沒有開起來", async () => {
    const terminals = fakeTerminals();
    const app = openApp(two(), { ...terminals.commands, start_agent: () => "t18k", failed_to_start: opened.wait });
    await userEvent.click(await plus("acme-web"));
    await app.openAgent("t17p");
    await terminals.ready("t17p");
    // 正常結束，但左欄來不及看到它。
    await opened.after3s("t18k", false);
    expect(await screen.findByText("沒有開起來")).toBeTruthy();
    expect(rowsIn(await group("acme-web"))[0].getAttribute("aria-current")).toBe("page");
  });

  it("等的時候 hc 停了：不說沒有開起來，接回來之後可以再開", async () => {
    const app = openApp(two(), { start_agent: () => "t18k", failed_to_start: opened.wait });
    await userEvent.click(await plus("acme-web"));
    await app.send(herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] }));
    await opened.after3s("t18k", false);
    await app.send(two());
    expect(screen.queryByText("沒有開起來")).toBeNull();
    expect((await plus("acme-web")).disabled).toBe(false);
  });

  it.each(["還在開", "開好了，還沒出現在清單上"])("%s的時候使用者自己點了別的：不搶走畫面", async (when) => {
    const terminals = fakeTerminals();
    let answer = (_: string) => {};
    const start_agent = () => new Promise((resolve) => (answer = resolve));
    const app = openApp(two(), { ...terminals.commands, start_agent });
    await userEvent.click(await plus("acme-web"));
    if (when !== "還在開") await act(async () => answer("t18k"));
    await userEvent.click(rowsIn(await group("acme-web"))[0]);
    await act(async () => answer("t18k"));
    await app.send(two([row(), row({ address: "t18k" })]));
    expect(rowsIn(await group("acme-web"))[0].getAttribute("aria-current")).toBe("page");
  });

  it("沒有安裝任何 agent：列出四種與安裝說明，仍可以開一般終端機", async () => {
    const none = { installed: false };
    const app = openApp(two(), {
      list_agents: () => agentList({ claude: none, codex: none, pi: none, antigravity: none }, { default: null }),
      start_agent: ({ start }) => ((start as { agent?: string }).agent ? "t18k" : Promise.reject({ kind: "notInstalled" })),
    });
    await userEvent.click(await plus("acme-web"));
    const dialog = within(await screen.findByRole("alertdialog", { name: "還沒安裝可以開的 agent" }));
    await app.expectAccessible();
    for (const [name, url] of [
      ["Claude Code", "https://code.claude.com/docs/en/setup"],
      ["Codex", "https://developers.openai.com/codex/cli"],
      ["Pi", "https://pi.dev/docs/latest/quickstart"],
      ["Antigravity", "https://antigravity.google/docs/cli"],
    ]) {
      await userEvent.click(dialog.getByRole("button", { name: `${name} 的安裝說明` }));
      expect(app.calls("open_url").pop()).toEqual({ url });
    }
    await userEvent.click(dialog.getByRole("button", { name: "開終端機" }));
    expect(app.calls("start_agent").pop()).toEqual({
      start: { project: "/work/acme-web", agent: "terminal", display: DISPLAY },
    });
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it.each([
    [{ kind: "folderMissing" }, "找不到這個資料夾"],
    [{ kind: "notConnected" }, "沒有連上 hc，沒有開啟"],
    [{ kind: "failed", reason: "too many terminals" }, "too many terminals"],
  ])("開不起來時說明原因：%j", async (reason, text) => {
    openApp(two(), { start_agent: () => Promise.reject(reason) });
    await userEvent.click(await plus("acme-web"));
    expect(await screen.findByText(text)).toBeTruthy();
    expect((await plus("acme-web")).disabled).toBe(false);
    expect(rowsIn(await group("acme-web"))).toHaveLength(1);
  });

  it("沒有連上 hc 時不能按", async () => {
    openApp(herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] }));
    expect((await plus("acme-web")).disabled).toBe(true);
  });
});

describe("選擇要開哪一種", () => {
  it("列出已安裝、沒有隱藏的，加上自己加的與終端機，並標示預設", async () => {
    onMac();
    const reviewer = { id: "custom-1", name: "審查員", command: "claude --model opus" };
    const app = openApp(two(), {
      list_agents: () => agentList({ pi: { hidden: true }, antigravity: { installed: false } }, { custom: [reviewer] }),
    });
    const menu = await openMenu("acme-web");
    expect(items()).toEqual([
      "Claude Code 預設 ⌘T",
      "Codex",
      "審查員",
      "終端機 ⌘⇧T",
      "在 Finder 打開 /work/acme-web",
      "專案設定…",
      "移出清單 不刪檔案",
    ]);
    expect(menuLine("＋ 預設開")!.textContent).toBe("＋ 預設開 Claude Code");
    await app.expectAccessible({ menuOpen: true });
    const usual = await openLine("＋ 預設開");
    expect(usual.getAllByRole("menuitemradio").map((item) => item.textContent)).toEqual(["Claude Code", "Codex", "審查員"]);
    expect(usual.getByRole("menuitemradio", { checked: true }).textContent).toBe("Claude Code");
    // 說明不算在名稱裡，念完名稱才念。
    expect(menu.getByRole("menuitem", { name: "Claude Code", description: "預設 ⌘T", hidden: true })).toBeTruthy();
    // 按鍵和旁邊的「預設」、左欄底部的 ⌘, 同字型。
    const keys = menu.getByText("⌘T");
    expect(keys.tagName).toBe("KBD");
    expect(keys.classList).not.toContain("font-mono");
    // 選單開著時，小箭頭留著底色。
    expect(menuButton().classList).toContain("data-[state=open]:bg-foreground/5");
    await app.expectAccessible({ menuOpen: true });
  });

  it.each([
    ["Codex", "codex"],
    ["審查員", "custom-1"],
    ["終端機", "terminal"],
  ])("選「%s」：在那個專案開它，預設不變", async (name, id) => {
    const custom = [{ id: "custom-1", name: "審查員", command: "claude --model opus" }];
    const app = openApp(two(), { list_agents: () => agentList({}, { custom }), start_agent: () => "t18k" });
    await userEvent.click((await openMenu("acme-api")).getByRole("menuitem", { name }));
    expect(app.calls("start_agent")).toEqual([{ start: { project: "/work/acme-api", agent: id, display: DISPLAY } }]);
    expect(app.calls("set_default_agent")).toEqual([]);
  });

  /** 在專案的選單把預設改成 Codex；改完之後選單還開著。 */
  const useCodex = async () => {
    await openMenu("acme-web");
    await userEvent.click((await openLine("＋ 預設開")).getByRole("menuitemradio", { name: "Codex" }));
  };
  /** 另一個專案的選單寫的預設。 */
  const usualIn = async (name: string) => {
    await userEvent.keyboard("{Escape}{Escape}");
    await openMenu(name);
    return menuLine("＋ 預設開")!.textContent;
  };

  it("改預設：保存起來，每個專案的選單都換成新的", async () => {
    const app = openApp(two(), { set_default_agent: () => agentList({}, { default: "codex" }) });
    await useCodex();
    expect(app.calls("set_default_agent")).toEqual([{ agent: "codex" }]);
    expect(app.calls("start_agent")).toEqual([]);
    expect(items().slice(0, 2)).toEqual(["Claude Code", "Codex 預設"]);
    expect(await usualIn("acme-api")).toBe("＋ 預設開 Codex");
  });

  it("終端機與自己加的 agent 的圖示和選單其他項目同色", async () => {
    onMac();
    openApp(two(), { list_agents: () => agentList({}, { custom: [{ id: "custom-1", name: "審查員", command: "claude" }] }) });
    const menu = await openMenu("acme-web");
    /** 圖示到選單項之間，改變字色的樣式類別。 */
    const colors = (name: string) => {
      const item = menu.getByRole("menuitem", { name });
      const found: string[] = [];
      for (let one: Element = item.querySelector("svg")!; one !== item; one = one.parentElement!) {
        found.push(...[...one.classList].filter((name) => /text-(\w+-)?foreground/.test(name)));
      }
      return found;
    };
    for (const name of ["終端機", "審查員", "在 Finder 打開"]) expect([name, colors(name)]).toEqual([name, []]);
  });

  it("還沒存好就接著選另一個：先寫出新的選擇，一次存一個，留下最後選的", async () => {
    let list = agentList();
    const saves: (() => void)[] = [];
    const set_default_agent = ({ agent }: Record<string, unknown>) =>
      new Promise((done) => saves.push(() => done((list = agentList({}, { default: agent as string })))));
    const app = openApp(two(), { list_agents: () => list, set_default_agent, start_agent: () => "t18k" });
    await openMenu("acme-web");
    const usual = await openLine("＋ 預設開");
    await userEvent.click(usual.getByRole("menuitemradio", { name: "Codex" }));
    expect(usual.getByRole("menuitemradio", { checked: true }).textContent).toBe("Codex");
    await userEvent.click(usual.getByRole("menuitemradio", { name: "Pi" }));
    expect(menuLine("＋ 預設開")!.textContent).toBe("＋ 預設開 Pi");
    expect(app.calls("set_default_agent")).toEqual([{ agent: "codex" }]);

    // 按「＋」由後端決定預設的是誰，要等它存好。
    await userEvent.keyboard("{Escape}{Escape}");
    await userEvent.click(await plus("acme-web"));
    await act(async () => saves[0]());
    expect(app.calls("set_default_agent")).toEqual([{ agent: "codex" }, { agent: "pi" }]);
    expect(app.calls("start_agent")).toEqual([]);
    await act(async () => saves[1]());
    expect(app.calls("start_agent")).toHaveLength(1);
    await openMenu("acme-web");
    expect(menuLine("＋ 預設開")!.textContent).toBe("＋ 預設開 Pi");
  });

  it("後來才裝好的：打開選單時換成後端現在知道的清單，不必重開 app", async () => {
    let codex = false;
    const app = openApp(two(), { list_agents: () => agentList({ codex: { installed: codex } }) });
    expect((await openMenu("acme-web")).queryByRole("menuitem", { name: "Codex" })).toBeNull();
    await userEvent.keyboard("{Escape}");
    codex = true;
    expect(await (await openMenu("acme-web")).findByRole("menuitem", { name: "Codex" })).toBeTruthy();
    // 不為了打開選單重跑一次使用者的 shell。
    expect(app.calls("list_agents").every(({ recheck }) => recheck === false)).toBe(true);
  });

  it("重讀清單比改設定晚回來：留著剛改的", async () => {
    let slow = false;
    let late = () => {};
    openApp(two(), {
      list_agents: () => (slow ? new Promise((done) => (late = () => done(agentList()))) : agentList()),
      set_default_agent: () => agentList({}, { default: "codex" }),
    });
    await group("acme-web");
    slow = true;
    await useCodex();
    await act(async () => late());
    expect(menuLine("＋ 預設開")!.textContent).toBe("＋ 預設開 Codex");
  });

  it("設定寫不進去：說明原因，預設不變", async () => {
    openApp(two(), { set_default_agent: () => Promise.reject("error.settingsUnreadable") });
    await useCodex();
    expect(await screen.findByText("設定檔讀不出來，這次沒有更動它")).toBeTruthy();
    expect(menuLine("＋ 預設開")!.textContent).toBe("＋ 預設開 Claude Code");
  });
});

describe("每個專案只有一個選單", () => {
  it("標題列依序是分支、「＋」與小箭頭；兩個做完的 agent 寫出數量", async () => {
    onMac();
    const done = [row({ address: "t1", state: "done" }), row({ address: "t2", state: "done" }), row({ address: "t3" })];
    openApp(herdState({ projects: [project("acme-web", done, { branch: { name: "main", ahead: 0 } })] }));
    const title = within((await group("acme-web")).firstElementChild as HTMLElement);
    const [, add, arrow] = title.getAllByRole("button");
    expect(title.getAllByRole("button")).toHaveLength(3);
    expect(add).toBe(await plus("acme-web"));
    expect(arrow.getAttribute("aria-haspopup")).toBe("menu");
    expect(title.getByText("main").compareDocumentPosition(add)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    // 一直看得到，不是滑鼠移上去才出現。
    for (const one of [add, arrow]) expect(one.className).not.toContain("opacity-0");

    await openMenu("acme-web");
    expect(items()).toEqual([
      "Claude Code 預設 ⌘T",
      "Codex",
      "Antigravity",
      "Pi",
      "終端機 ⌘⇧T",
      "關閉做完的 agent 2 個",
      "在 Finder 打開 /work/acme-web",
      "專案設定…",
      "移出清單 不刪檔案",
    ]);
  });

  it("最上面寫出在哪個專案開；項目的說明看得到，也念得出來", async () => {
    onMac();
    const app = openApp(herdState({ projects: [project("acme-web", [row({ state: "done" })])] }));
    const menu = await openMenu("acme-web");
    const title = menu.getByText("在 acme-web 開");
    expect(title.compareDocumentPosition(menu.getAllByRole("menuitem")[0])).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    for (const [name, description] of [
      ["Claude Code", "預設 ⌘T"],
      ["終端機", "⌘⇧T"],
      ["關閉做完的 agent", "1 個"],
      ["在 Finder 打開", "/work/acme-web"],
      ["移出清單", "不刪檔案"],
    ]) {
      expect(menu.getByRole("menuitem", { name, description })).toBeTruthy();
    }
    // 不刪任何東西，還可以放回來：不用警告的顏色。
    expect(menu.getByRole("menuitem", { name: "移出清單" }).classList).not.toContain("text-destructive");
    await app.expectAccessible({ menuOpen: true });
  });

  it("專案在家目錄裡：打開資料夾的那一項寫短的路徑，停住滑鼠才寫完整的", async () => {
    const path = "/Users/me/work/acme-web";
    const app = openApp(herdState({ projects: [project("acme-web", [], { path, shortPath: "~/work/acme-web" })] }));
    const item = (await openMenu("acme-web")).getByRole("menuitem", { description: "~/work/acme-web" });
    const shown = within(item).getByText("~/work/acme-web");
    expect([shown.classList.contains("truncate"), shown.title]).toEqual([true, path]);
    await userEvent.click(item);
    expect(app.calls("open_folder")).toEqual([{ path }]);
  });

  it("沒有快捷鍵的平台：不寫按鍵，預設的那一個仍寫著「預設」", async () => {
    openApp(herdState({ projects: [project("acme-web")] }));
    const menu = await openMenu("acme-web");
    expect(items().filter((text) => text!.includes("⌘"))).toEqual([]);
    expect(menu.getByRole("menuitem", { name: "Claude Code" }).textContent).toBe("Claude Code 預設");
    expect(menu.getByRole("menuitem", { name: "終端機" }).textContent).toBe("終端機");
  });

  it("專案的資料夾不見了：不能開任何東西，仍可以移出", async () => {
    onMac();
    openApp(herdState({ projects: [project("acme-web", [], { missing: true })] }));
    const menu = await openMenu("acme-web");
    const disabled = (name: RegExp) => menu.getByRole("menuitem", { name }).getAttribute("aria-disabled") === "true";
    expect([/^Claude Code/, /^Codex/, /^Pi/, /^Antigravity/, /^終端機/, /^在 Finder 打開/].every(disabled)).toBe(true);
    expect(disabled(/^移出清單/)).toBe(false);
  });
});

const openAgentPage = async () => {
  await userEvent.click(await screen.findByRole("button", { name: "設定" }));
  await userEvent.click(within(screen.getByRole("navigation", { name: "設定分類" })).getByRole("button", { name: "Agent" }));
};

describe("設定的「Agent」", () => {
  it("列出找到的 agent 與預設值；打開這一頁時重新找一次", async () => {
    const app = openApp(two(), { list_agents: () => agentList({ codex: { installed: false } }) });
    await openAgentPage();
    expect(app.calls("list_agents").pop()).toEqual({ recheck: true });
    expect(screen.getAllByRole("switch").map((one) => one.getAttribute("aria-label"))).toEqual([
      "Claude Code",
      "Antigravity",
      "Pi",
    ]);
    expect(screen.getByRole("combobox", { name: "按「＋」時開" }).textContent).toBe("Claude Code");
    await app.expectAccessible();
  });

  it("改預設", async () => {
    const app = openApp(two(), { set_default_agent: () => agentList({}, { default: "pi" }) });
    await openAgentPage();
    await userEvent.click(screen.getByRole("combobox", { name: "按「＋」時開" }));
    await userEvent.click(await screen.findByRole("option", { name: "Pi" }));
    expect(app.calls("set_default_agent")).toEqual([{ agent: "pi" }]);
    expect(screen.getByRole("combobox", { name: "按「＋」時開" }).textContent).toBe("Pi");
  });

  it("沒有安裝任何 agent：說明沒有找到，不顯示空的下拉選單", async () => {
    const none = { installed: false };
    const app = openApp(two(), {
      list_agents: () => agentList({ claude: none, codex: none, pi: none, antigravity: none }, { default: null }),
    });
    await openAgentPage();
    expect(await screen.findByText("沒有找到已安裝的 agent")).toBeTruthy();
    expect(screen.queryByRole("combobox", { name: "按「＋」時開" })).toBeNull();
    await app.expectAccessible();
  });
});

describe("自己加一種 agent", () => {
  const field = (name: string) => screen.getByRole<HTMLInputElement>("textbox", { name });
  const reviewer = { id: "custom-1", name: "審查員", command: "claude --model opus" };

  it("加入之後列在這一頁與每個專案的選單，輸入框清空", async () => {
    const app = openApp(two(), { add_custom_agent: () => agentList({}, { custom: [reviewer] }) });
    await openAgentPage();
    await userEvent.type(field("名稱"), "審查員");
    await userEvent.type(field("指令"), "claude --model opus{Enter}");
    expect(app.calls("add_custom_agent")).toEqual([{ name: "審查員", command: "claude --model opus" }]);
    expect(await screen.findByText("claude --model opus")).toBeTruthy();
    expect([field("名稱").value, field("指令").value]).toEqual(["", ""]);
    await app.expectAccessible();
    await userEvent.click(screen.getByRole("button", { name: "離開設定" }));
    expect((await openMenu("acme-api")).getByRole("menuitem", { name: "審查員" })).toBeTruthy();
  });

  it.each([
    ["指令", "名稱", "審查員", "要填指令"],
    ["名稱", "指令", "claude --model opus", "要填名稱"],
  ])("沒有填%s：沒有加入，指出要填什麼", async (missing, filled, text, message) => {
    const app = openApp(two());
    await openAgentPage();
    await userEvent.type(field(filled), text);
    await userEvent.click(screen.getByRole("button", { name: "加入" }));
    expect(app.calls("add_custom_agent")).toEqual([]);
    expect(field(missing).getAttribute("aria-invalid")).toBe("true");
    expect(document.getElementById(field(missing).getAttribute("aria-describedby")!)!.textContent).toBe(message);
    expect(document.activeElement).toBe(field(missing));
    expect(field(filled).value).toBe(text);
    await app.expectAccessible();
    // 補上之後不再說它沒填。
    await userEvent.type(field(missing), "x");
    expect(field(missing).getAttribute("aria-invalid")).toBeNull();
  });

  it("移除", async () => {
    const app = openApp(two(), {
      list_agents: () => agentList({}, { custom: [reviewer] }),
      remove_custom_agent: () => agentList(),
    });
    await openAgentPage();
    await userEvent.click(await screen.findByRole("button", { name: "移除 審查員" }));
    expect(app.calls("remove_custom_agent")).toEqual([{ agent: "custom-1" }]);
    expect(screen.queryByText("claude --model opus")).toBeNull();
  });
});

describe("把某種 agent 從選單拿掉", () => {
  it("關掉 Pi：選單沒有它，正在執行的照常列出", async () => {
    const app = openApp(two([row({ agent: "pi" })]), { set_agent_hidden: () => agentList({ pi: { hidden: true } }) });
    await openAgentPage();
    await userEvent.click(await screen.findByRole("switch", { name: "Pi" }));
    expect(app.calls("set_agent_hidden")).toEqual([{ agent: "pi", hidden: true }]);
    expect(screen.getByRole("switch", { name: "Pi" }).getAttribute("aria-checked")).toBe("false");
    await userEvent.click(screen.getByRole("button", { name: "離開設定" }));
    expect(rowsIn(await group("acme-web"))).toHaveLength(1);
    expect((await openMenu("acme-web")).queryByText("Pi")).toBeNull();
  });

  it("剛換掉的預設，還沒存好就關掉它：等新的預設存好才送出", async () => {
    let saved = () => {};
    const app = openApp(two(), {
      set_default_agent: () => new Promise((done) => (saved = () => done(agentList({}, { default: "codex" })))),
      set_agent_hidden: () => agentList({ claude: { hidden: true } }, { default: "codex" }),
    });
    await openAgentPage();
    await userEvent.click(await screen.findByRole("combobox", { name: "按「＋」時開" }));
    await userEvent.click(await screen.findByRole("option", { name: "Codex" }));
    await userEvent.click(screen.getByRole("switch", { name: "Claude Code" }));
    expect(app.calls("set_agent_hidden")).toEqual([]);
    await act(async () => saved());
    expect(app.calls("set_agent_hidden")).toEqual([{ agent: "claude", hidden: true }]);
    expect(screen.getByRole("switch", { name: "Claude Code" }).getAttribute("aria-checked")).toBe("false");
    expect(screen.getByRole<HTMLButtonElement>("switch", { name: "Codex" }).disabled).toBe(true);
  });

  it("目前的預設不能關，旁邊說明要先換預設", async () => {
    openApp(two());
    await openAgentPage();
    const claude = await screen.findByRole<HTMLButtonElement>("switch", { name: "Claude Code" });
    expect([claude.disabled, claude.getAttribute("aria-checked")]).toEqual([true, "true"]);
    expect(screen.getByText("這是目前的預設。要先把預設換成別的，才能關掉。").closest("[role=group]")!.contains(claude)).toBe(true);
    expect(screen.getByRole<HTMLButtonElement>("switch", { name: "Codex" }).disabled).toBe(false);
  });
});

describe("從網址回到一個 agent", () => {
  it("app 開著時：切換到它，不開啟或關閉任何東西", async () => {
    const terminals = fakeTerminals();
    const app = openApp(two(), terminals.commands);
    await plus("acme-web");
    await app.openAgent("t17p");
    await terminals.ready("t17p");
    expect(rowsIn(await group("acme-web"))[0].getAttribute("aria-current")).toBe("page");
    expect(app.calls("start_agent")).toEqual([]);
    expect(app.calls("close_agents")).toEqual([]);
  });

  it("app 是被網址打開的：等清單讀完再切換", async () => {
    const terminals = fakeTerminals();
    const app = openApp(herdState({ projects: [project("acme-web")], reading: true }), {
      ...terminals.commands,
      asked_agent: () => "t17p",
    });
    await group("acme-web");
    expect(screen.queryByText("t17p 已經結束")).toBeNull();
    await app.send(two());
    await terminals.ready("t17p");
  });

  it("那個 agent 已經關掉：說明它已經結束，主區不變", async () => {
    const app = openApp(two());
    await plus("acme-web");
    await app.openAgent("t99z");
    expect(await screen.findByText("t99z 已經結束")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "從左欄選一個 agent" })).toBeTruthy();
    expect(app.calls("close_agents")).toEqual([]);
  });
});

describe("只有真的結束才說已經結束", () => {
  const elsewhere = [{ address: "t17p", folder: "~/work/acme-web" }];
  const [title, description] = ["t17p 的專案不在清單上", "它還在 ~/work/acme-web 執行。把那個專案加入清單，就能在這裡看到它。"];
  const isListedAt = (name: string) => herdState({ projects: [project("acme-api"), project(name, [row()])] });

  it("專案已經移出清單，再從 flockbell 點它：說專案不在清單上與它在哪裡，不開也不關任何東西", async () => {
    const app = openApp(herdState({ projects: [project("acme-api")], unlisted: elsewhere }));
    await plus("acme-api");
    await app.openAgent("t17p");
    expect(await screen.findByText(title)).toBeTruthy();
    expect(screen.getByText(description)).toBeTruthy();
    expect(screen.queryByText(/已經結束/)).toBeNull();
    for (const command of ["start_agent", "close_agents", "add_project"]) expect(app.calls(command)).toEqual([]);
  });

  it("真的結束了：只說它已經結束", async () => {
    const app = openApp(herdState({ projects: [project("acme-api")], unlisted: elsewhere }));
    await plus("acme-api");
    await app.openAgent("t99z");
    const toast = (await screen.findByText("t99z 已經結束")).closest("li")!;
    expect(toast.textContent).toBe("t99z 已經結束");
  });

  it("正在看的時候移出它的專案：主區離開它，兩種說明都沒有", async () => {
    const terminals = fakeTerminals();
    const app = openApp(isListedAt("acme-web"), terminals.commands);
    await select("t17p");
    await app.send(herdState({ projects: [project("acme-api")], unlisted: elsewhere }));
    expect(screen.getByRole("heading", { name: "從左欄選一個 agent" })).toBeTruthy();
    expect(screen.queryByText(/已經結束|不在清單上/)).toBeNull();
  });

  it("正在看的那一個不再屬於任何專案：主區說它在哪裡；加入那個專案後接回來，真的結束才說已經結束", async () => {
    const terminals = fakeTerminals();
    const app = openApp(isListedAt("acme-web"), terminals.commands);
    await select("t17p");
    await terminals.ready("t17p");
    await app.send(herdState({ projects: [project("acme-api"), project("acme-web")], unlisted: elsewhere }));
    expect(main().getByRole("heading", { name: title })).toBeTruthy();
    expect(main().getByText(description)).toBeTruthy();
    expect(document.querySelector("[aria-current]")).toBeNull();
    await app.expectAccessible();

    await app.send(herdState({ projects: [project("acme-web"), project("playground", [row()])] }));
    expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
    expect(rowsIn(await group("playground"))[0].getAttribute("aria-current")).toBe("page");

    await app.send(herdState({ projects: [project("acme-web"), project("playground")] }));
    expect(main().getByRole("heading", { name: "t17p 已經結束" })).toBeTruthy();
    expect(main().queryByText(/清單/)).toBeNull();
  });

  it("說它的專案不在清單上時 hc 停了：說明連線的狀況，不留下空的終端機；接回來之後照樣說它在哪裡", async () => {
    const terminals = fakeTerminals();
    const app = openApp(isListedAt("acme-web"), terminals.commands);
    await select("t17p");
    await terminals.ready("t17p");
    const away = herdState({ projects: [project("acme-api"), project("acme-web")], unlisted: elsewhere });
    await app.send(away);
    await app.send(herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] }));
    expect(main().getByRole("heading", { name: "hc 沒在執行" })).toBeTruthy();
    expect(main().queryByRole("region", { name: "t17p 的畫面" })).toBeNull();
    expect(main().queryByText(title)).toBeNull();

    await app.send(away);
    expect(main().getByRole("heading", { name: title })).toBeTruthy();
    await app.send(isListedAt("acme-web"));
    expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
  });
});
