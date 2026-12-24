import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

import type { AgentList } from "../agents";
import type { Model } from "../models";
import { agentList, herdState, openApp, openMenu, project } from "./openApp";

type Args = Record<string, unknown>;

const state = () => herdState({ projects: [project("acme-web"), project("acme-api")] });

/** 真的會記住選擇的後端。 */
function remembering(initial: AgentList = agentList()) {
  let list = initial;
  return {
    list_agents: () => list,
    set_agent_model: ({ agent, model, effort }: Args) => {
      const changed = { model: model || null, effort } as { model: string | null; effort: string | null };
      list = { ...list, agents: list.agents.map((one) => (one.id === agent ? { ...one, ...changed } : one)) };
      return list;
    },
  };
}

const CODEX: Model[] = [
  { id: "gpt-6-luna", name: "GPT-6-Luna", efforts: ["low", "high"] },
  { id: "gpt-6-sol", name: "GPT-6-Sol", efforts: ["low", "high", "ultra"] },
];

type Place = "「＋」的選單" | "設定";

const openSettings = async () => {
  await userEvent.click(await screen.findByRole("button", { name: "設定" }));
  await userEvent.click(within(screen.getByRole("navigation", { name: "設定分類" })).getByRole("button", { name: "Agent" }));
};

/** 每種 agent 旁邊那一個，寫著目前的選擇。選單開著時，後面的按鈕對螢幕閱讀器是隱藏的。 */
const trigger = (name: string, place: Place) =>
  screen.findByRole(place === "設定" ? "button" : "menuitem", {
    name: new RegExp(`^選 ${name} 的模型與思考程度`),
    hidden: true,
  });

/** 打開選模型的選單，回傳它的內容。 */
const openPicker = async (name: string, place: Place = "「＋」的選單") => {
  if (place === "設定") await openSettings();
  else await openMenu("acme-web");
  await userEvent.click(await trigger(name, place));
  return within(await screen.findByRole("menu", { name: new RegExp(`^選 ${name} 的模型`) }));
};

type Menu = ReturnType<typeof within>;
const group = (menu: Menu, name: "模型" | "思考程度") => within(menu.getByRole("group", { name }));
const names = (menu: Menu, name: "模型" | "思考程度") =>
  group(menu, name).getAllByRole("menuitemradio").map((item) => item.textContent);
const checked = (menu: Menu, name: "模型" | "思考程度") =>
  group(menu, name).getByRole("menuitemradio", { checked: true }).textContent;
const pick = (menu: Menu, name: "模型" | "思考程度", item: string) =>
  userEvent.click(group(menu, name).getByRole("menuitemradio", { name: item }));

describe.each<[Place, Place]>([
  ["「＋」的選單", "設定"],
  ["設定", "「＋」的選單"],
])("從%s選模型與思考程度", (place, other) => {
  it("兩項可以接著選，選了立刻保存；另一個地方也是這兩個值，別種 agent 不變", async () => {
    const app = openApp(state(), remembering());
    const menu = await openPicker("Claude Code", place);
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["照 agent 的預設", "照 agent 的預設"]);
    expect(names(menu, "思考程度")).toEqual(["照 agent 的預設", "低", "中", "高", "很高", "最高"]);
    await pick(menu, "模型", "opus");
    await pick(menu, "思考程度", "高");
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["opus", "高"]);
    expect(app.calls("set_agent_model")).toEqual([
      { agent: "claude", model: "opus", effort: null },
      { agent: "claude", model: "opus", effort: "high" },
    ]);
    expect(app.calls("start_agent")).toEqual([]);
    await userEvent.keyboard("{Escape}{Escape}");

    const again = await openPicker("Claude Code", other);
    expect([checked(again, "模型"), checked(again, "思考程度")]).toEqual(["opus", "高"]);
    expect((await trigger("Claude Code", other)).textContent).toBe("opus・高");
    const codex = await trigger("Codex", other);
    expect(codex.getAttribute("aria-label")).toBe("選 Codex 的模型與思考程度，目前是「照 agent 的預設」");
  });
});

it.each<Place>(["「＋」的選單", "設定"])("%s的模型與思考程度可以用螢幕閱讀器操作", async (place) => {
  const app = openApp(state(), remembering(agentList({ claude: { model: "claude-next-preview", effort: "high" } })));
  await openPicker("Claude Code", place);
  await app.expectAccessible({ menuOpen: true });
});

it.each([
  ["只選了模型", { model: "opus" }, "opus"],
  ["只選了思考程度", { effort: "high" }, "照 agent 的預設・高"],
])("%s：寫出目前的選擇", async (_, chosen, text) => {
  openApp(state(), { list_agents: () => agentList({ claude: chosen }) });
  await openMenu("acme-web");
  const item = await trigger("Claude Code", "「＋」的選單");
  expect(item.textContent).toBe(text);
  expect(item.getAttribute("aria-label")).toBe(`選 Claude Code 的模型與思考程度，目前是「${text}」`);
});

describe("模型的清單", () => {
  it("打開那一種 agent 的選單才問，讀取期間可以選別的；問到的在兩個地方共用，不再問第二次", async () => {
    let answer = (_: unknown) => {};
    const app = openApp(state(), {
      ...remembering(),
      list_models: () => new Promise((resolve) => (answer = resolve)),
    });
    await openMenu("acme-web");
    expect(app.calls("list_models")).toEqual([]);
    await userEvent.keyboard("{Escape}");

    const menu = await openPicker("Codex");
    expect(app.calls("list_models")).toEqual([{ agent: "codex" }]);
    expect(names(menu, "模型")).toEqual(["照 agent 的預設"]);
    expect(menu.getByRole("group", { name: "模型", description: "讀取中…" })).toBeTruthy();
    expect(menu.getByRole("menuitem", { name: "自己填…" }).getAttribute("aria-disabled")).toBeNull();
    await pick(menu, "思考程度", "最高");
    expect(checked(menu, "思考程度")).toBe("最高");

    await act(async () => answer({ models: CODEX }));
    expect(names(menu, "模型")).toEqual(["照 agent 的預設", "GPT-6-Luna", "GPT-6-Sol"]);
    expect(menu.queryByText("讀取中…")).toBeNull();
    await userEvent.keyboard("{Escape}{Escape}");
    expect(names(await openPicker("Codex", "設定"), "模型")).toHaveLength(3);
    expect(app.calls("list_models")).toHaveLength(1);
  });

  it.each([
    ["沒有清單", () => ({ models: null })],
    ["後端失敗", () => Promise.reject("no")],
  ])("取不到（%s）：說明，仍然可以自己填；下次打開再試一次", async (_, list_models) => {
    let answer: () => unknown = list_models;
    const app = openApp(state(), { ...remembering(agentList({ pi: { model: "openai/o9" } })), list_models: () => answer() });
    const menu = await openPicker("Pi");
    expect(await menu.findByRole("group", { name: "模型", description: "沒有取得清單，可以自己填" })).toBeTruthy();
    // 不知道有哪些，就不說它不在清單裡。
    expect(names(menu, "模型")).toEqual(["照 agent 的預設", "openai/o9"]);
    expect(names(menu, "思考程度")).toEqual(["照 agent 的預設", "無", "最少", "高"]);
    await app.expectAccessible({ menuOpen: true });
    await userEvent.keyboard("{Escape}{Escape}");
    answer = () => ({ models: [{ id: "openai/o9", name: "openai/o9", efforts: [] }] });
    const again = await openPicker("Pi");
    await waitFor(() => expect(again.queryByText("沒有取得清單，可以自己填")).toBeNull());
    expect(checked(again, "模型")).toBe("openai/o9");
    // 這個模型不會思考。
    expect(names(again, "思考程度")).toEqual(["照 agent 的預設"]);
  });

  it("選過的模型不在清單裡：仍是目前的選擇，並標示出來", async () => {
    openApp(state(), { ...remembering(agentList({ claude: { model: "claude-next-preview" } })) });
    const menu = await openPicker("Claude Code");
    expect(names(menu, "模型")).toEqual(["照 agent 的預設", "claude-next-preview不在清單裡", "opus"]);
    expect(checked(menu, "模型")).toBe("claude-next-preview不在清單裡");
  });

  it("只列出模型支援的思考程度；換成不支援目前這個的模型時，回到照 agent 的預設", async () => {
    const app = openApp(state(), { ...remembering(), list_models: () => ({ models: CODEX }) });
    const menu = await openPicker("Codex");
    // 還沒選模型時，是 Codex 接受的全部；沒有中文名稱的原樣顯示。
    expect(names(menu, "思考程度")).toEqual(["照 agent 的預設", "低", "高", "最高", "ultra"]);
    await pick(menu, "模型", "GPT-6-Sol");
    expect(names(menu, "思考程度")).toEqual(["照 agent 的預設", "低", "高", "ultra"]);
    await pick(menu, "思考程度", "ultra");
    await pick(menu, "模型", "GPT-6-Luna");
    expect(names(menu, "思考程度")).toEqual(["照 agent 的預設", "低", "高"]);
    expect(checked(menu, "思考程度")).toBe("照 agent 的預設");
    expect(app.calls("set_agent_model").pop()).toEqual({ agent: "codex", model: "gpt-6-luna", effort: null });
  });
});

describe("存不起來", () => {
  it("恢復成原本的選擇，說明原因", async () => {
    openApp(state(), {
      list_agents: () => agentList({ claude: { effort: "low" } }),
      set_agent_model: () => Promise.reject("error.settingsUnreadable"),
    });
    const menu = await openPicker("Claude Code");
    await pick(menu, "模型", "opus");
    expect(await screen.findByText("設定檔讀不出來，這次沒有更動它")).toBeTruthy();
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["照 agent 的預設", "低"]);
  });

  it("前一次還沒存好又選了別的：依序保存，最後留下的是最後選的", async () => {
    const backend = remembering();
    const answers: (() => void)[] = [];
    const app = openApp(state(), {
      ...backend,
      set_agent_model: (args) => new Promise((resolve) => answers.push(() => resolve(backend.set_agent_model(args)))),
    });
    const menu = await openPicker("Claude Code");
    await pick(menu, "模型", "opus");
    await pick(menu, "思考程度", "高");
    // 還沒存好就看得到；第二次等第一次存好才送出。
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["opus", "高"]);
    expect(app.calls("set_agent_model")).toHaveLength(1);
    await act(async () => answers[0]());
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["opus", "高"]);
    expect(app.calls("set_agent_model").pop()).toEqual({ agent: "claude", model: "opus", effort: "high" });
    await act(async () => answers[1]());
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["opus", "高"]);
  });
});

describe("自己填模型名稱", () => {
  const field = () => screen.findByRole<HTMLInputElement>("textbox", { name: "模型名稱" });

  it.each<Place>(["「＋」的選單", "設定"])("從%s填剛推出的模型：之後就用它，思考程度不變", async (place) => {
    const app = openApp(state(), remembering(agentList({ claude: { effort: "high" } })));
    const menu = await openPicker("Claude Code", place);
    await userEvent.click(menu.getByRole("menuitem", { name: "自己填…" }));
    const dialog = screen.getByRole("alertdialog", { name: "Claude Code 的模型" });
    await waitFor(async () => expect(document.activeElement).toBe(await field()));
    await app.expectAccessible();
    await userEvent.type(await field(), "claude-next-preview{Enter}");
    expect(app.calls("set_agent_model")).toEqual([{ agent: "claude", model: "claude-next-preview", effort: "high" }]);
    await waitFor(() => expect(dialog.isConnected).toBe(false));
    // 焦點回到打開它的地方。
    const opener = place === "設定" ? trigger("Claude Code", place) : screen.findByRole("button", { name: "acme-web 的選單" });
    expect(document.activeElement).toBe(await opener);
    expect(checked(await openPicker("Claude Code"), "模型")).toBe("claude-next-preview不在清單裡");
  });

  it("填了參數：不接受，在原地說明；改好再送就可以", async () => {
    const backend = remembering();
    const app = openApp(state(), {
      ...backend,
      set_agent_model: (args) =>
        String(args.model).startsWith("-") ? Promise.reject("error.modelName") : backend.set_agent_model(args),
    });
    await userEvent.click((await openPicker("Claude Code")).getByRole("menuitem", { name: "自己填…" }));
    await userEvent.type(await field(), "--dangerously-skip-permissions{Enter}");
    const reason = "這裡只能填模型名稱：不能有空白、不能以 - 開頭，最多 200 個字";
    expect((await screen.findByRole("alert")).textContent).toBe(reason);
    expect(screen.getByRole("textbox", { name: "模型名稱", description: reason }).getAttribute("aria-invalid")).toBe("true");
    expect(document.activeElement).toBe(await field());
    await app.expectAccessible();

    await userEvent.clear(await field());
    expect(screen.queryByRole("alert")).toBeNull();
    await userEvent.type(await field(), "opus");
    await userEvent.click(screen.getByRole("button", { name: "使用" }));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(app.calls("set_agent_model").pop()).toEqual({ agent: "claude", model: "opus", effort: null });
  });

  it("一開始填著目前的模型；清空就是照 agent 的預設，取消不改任何東西", async () => {
    const app = openApp(state(), remembering(agentList({ claude: { model: "sonnet" } })));
    const type = async () => (await openPicker("Claude Code")).getByRole("menuitem", { name: "自己填…" });
    await userEvent.click(await type());
    expect((await field()).value).toBe("sonnet");
    await userEvent.click(screen.getByRole("button", { name: "取消" }));
    expect(app.calls("set_agent_model")).toEqual([]);

    await userEvent.click(await type());
    await userEvent.clear(await field());
    await userEvent.keyboard("{Enter}");
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(checked(await openPicker("Claude Code"), "模型")).toBe("照 agent 的預設");
  });
});

describe("哪些有這兩項", () => {
  const reviewer = { id: "custom-1", name: "審查員", command: "claude --model opus" };
  const pickers = (role: "menuitem" | "button") =>
    screen.queryAllByRole(role, { name: /的模型與思考程度/ }).map((one) => /^選 (.+) 的模型/.exec(one.getAttribute("aria-label")!)![1]);

  it("自己加的 agent 與一般終端機沒有", async () => {
    openApp(state(), { list_agents: () => agentList({ pi: { installed: false } }, { custom: [reviewer] }) });
    const menu = await openMenu("acme-web");
    expect(menu.getByRole("menuitem", { name: "審查員" })).toBeTruthy();
    expect(menu.getByRole("menuitem", { name: /^終端機/ })).toBeTruthy();
    expect(pickers("menuitem")).toEqual(["Claude Code", "Codex", "Antigravity"]);
    await userEvent.keyboard("{Escape}");
    await openSettings();
    expect(await screen.findByText("claude --model opus")).toBeTruthy();
    expect(pickers("button")).toEqual(["Claude Code", "Codex", "Antigravity"]);
  });
});

it("只用鍵盤：方向鍵進到子選單選模型，再回到選單", async () => {
  const app = openApp(state(), remembering());
  const arrow = within(await screen.findByRole("region", { name: "acme-web" })).getByRole("button", { name: "acme-web 的選單" });
  act(() => arrow.focus());
  // 打開時停在第一種 agent，下一個是它的模型。
  await userEvent.keyboard("{Enter}");
  expect(document.activeElement!.textContent).toContain("Claude Code");
  await userEvent.keyboard("{ArrowDown}");
  expect(document.activeElement).toBe(await trigger("Claude Code", "「＋」的選單"));
  await userEvent.keyboard("{ArrowRight}");
  const menu = within(await screen.findByRole("menu", { name: /^選 Claude Code/ }));
  await waitFor(() => expect(menu.getByRole("menuitemradio", { name: "opus" })).toBeTruthy());
  await userEvent.keyboard("{ArrowDown}{Enter}");
  expect(app.calls("set_agent_model")).toEqual([{ agent: "claude", model: "opus", effort: null }]);
  expect(checked(menu, "模型")).toBe("opus");
  await userEvent.keyboard("{ArrowLeft}");
  expect(document.activeElement).toBe(await trigger("Claude Code", "「＋」的選單"));
  expect(document.activeElement!.textContent).toBe("opus");
});
