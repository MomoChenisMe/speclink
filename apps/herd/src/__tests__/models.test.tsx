import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

import type { AgentList } from "../agents";
import type { Model } from "../models";
import { agentList, herdState, menuLine, openApp, openLine, openMenu, project } from "./openApp";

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

const openSettings = async () => {
  const categories = () => screen.queryByRole("navigation", { name: "設定分類" });
  if (!categories()) await userEvent.click(await screen.findByRole("button", { name: "設定" }));
  await userEvent.click(within(categories()!).getByRole("button", { name: "Agent" }));
};

/** 設定裡每種 agent 的那一個按鈕，寫著目前的選擇。選單開著時，後面的按鈕對螢幕閱讀器是隱藏的。 */
const trigger = (name: string) =>
  screen.findByRole("button", { name: new RegExp(`^選 ${name} 的模型與思考程度`), hidden: true });

/** 在設定打開選模型的選單，回傳它的內容。 */
const openPicker = async (name: string) => {
  await openSettings();
  await userEvent.click(await trigger(name));
  return within(await screen.findByRole("menu", { name: new RegExp(`^選 ${name} 的模型`) }));
};

/** 「＋」的選單寫著的模型與思考程度；沒有這兩列時是 undefined。 */
const lines = () => [menuLine("模型")?.textContent, menuLine("思考程度")?.textContent];

type Menu = ReturnType<typeof within>;
const group = (menu: Menu, name: "模型" | "思考程度") => within(menu.getByRole("group", { name }));
const names = (menu: Menu, name: "模型" | "思考程度") =>
  group(menu, name).getAllByRole("menuitemradio").map((item) => item.textContent);
const checked = (menu: Menu, name: "模型" | "思考程度") =>
  group(menu, name).getByRole("menuitemradio", { checked: true }).textContent;
const pick = (menu: Menu, name: "模型" | "思考程度", item: string) =>
  userEvent.click(group(menu, name).getByRole("menuitemradio", { name: item }));

describe("從設定選模型與思考程度", () => {
  it("兩項可以接著選，選了立刻保存；「＋」的選單也是這兩個值，別種 agent 不變", async () => {
    const app = openApp(state(), remembering());
    const menu = await openPicker("Claude Code");
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["照 agent 的預設", "照 agent 的預設"]);
    expect(names(menu, "思考程度")).toEqual(["照 agent 的預設", "低", "中", "高", "很高", "最高"]);
    await pick(menu, "模型", "opus");
    await pick(menu, "思考程度", "高");
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["opus", "高"]);
    expect(app.calls("set_agent_model")).toEqual([
      { agent: "claude", model: "opus", effort: null },
      { agent: "claude", model: "opus", effort: "high" },
    ]);
    const codex = await trigger("Codex");
    expect(codex.getAttribute("aria-label")).toBe("選 Codex 的模型與思考程度，目前是「照 agent 的預設」");
    await userEvent.keyboard("{Escape}{Escape}");
    await openMenu("acme-web");
    expect(lines()).toEqual(["模型 opus", "思考程度 高"]);
  });

  it("可以用螢幕閱讀器操作", async () => {
    const app = openApp(state(), remembering(agentList({ claude: { model: "claude-next-preview", effort: "high" } })));
    await openPicker("Claude Code");
    await app.expectAccessible({ menuOpen: true });
  });
});

describe("從「＋」的選單替預設的 agent 選", () => {
  it("一開始都是照 agent 的預設；選了立刻保存、選單不關，設定也是這兩個值", async () => {
    const app = openApp(state(), remembering());
    await openMenu("acme-web");
    expect(lines()).toEqual(["模型 照 agent 的預設", "思考程度 照 agent 的預設"]);
    await pick(await openLine("模型"), "模型", "opus");
    const efforts = await openLine("思考程度");
    expect(names(efforts, "思考程度")).toEqual(["照 agent 的預設", "低", "中", "高", "很高", "最高"]);
    await pick(efforts, "思考程度", "高");
    expect(lines()).toEqual(["模型 opus", "思考程度 高"]);
    expect(app.calls("set_agent_model")).toEqual([
      { agent: "claude", model: "opus", effort: null },
      { agent: "claude", model: "opus", effort: "high" },
    ]);
    expect(app.calls("start_agent")).toEqual([]);
    await app.expectAccessible({ menuOpen: true });
    await userEvent.keyboard("{Escape}{Escape}");
    const menu = await openPicker("Claude Code");
    expect([checked(menu, "模型"), checked(menu, "思考程度")]).toEqual(["opus", "高"]);
    expect((await trigger("Claude Code")).textContent).toBe("opus・高");
  });

  it("換了預設：同一個選單換成新的那一種的選擇，原本的仍記著", async () => {
    const backend = remembering(agentList({ claude: { model: "opus" } }));
    openApp(state(), {
      ...backend,
      set_default_agent: ({ agent }) => ({ ...backend.list_agents(), default: agent }),
    });
    const use = async (name: string) =>
      userEvent.click((await openLine("＋ 預設開")).getByRole("menuitemradio", { name }));
    await openMenu("acme-web");
    expect(lines()).toEqual(["模型 opus", "思考程度 照 agent 的預設"]);
    await use("Codex");
    expect(lines()).toEqual(["模型 照 agent 的預設", "思考程度 照 agent 的預設"]);
    await use("Claude Code");
    expect(lines()).toEqual(["模型 opus", "思考程度 照 agent 的預設"]);
  });

  it("存不起來：恢復成原本的值，說明原因", async () => {
    openApp(state(), {
      list_agents: () => agentList({ claude: { effort: "low" } }),
      set_agent_model: () => Promise.reject("error.settingsUnreadable"),
    });
    await openMenu("acme-web");
    await pick(await openLine("模型"), "模型", "opus");
    expect(await screen.findByText("設定檔讀不出來，這次沒有更動它")).toBeTruthy();
    expect(lines()).toEqual(["模型 照 agent 的預設", "思考程度 低"]);
  });

  it("預設的是自己加的 agent：沒有模型與思考程度", async () => {
    const reviewer = { id: "custom-1", name: "審查員", command: "claude --model opus" };
    openApp(state(), { list_agents: () => agentList({}, { custom: [reviewer], default: "custom-1" }) });
    await openMenu("acme-web");
    expect(menuLine("＋ 預設開")!.textContent).toBe("＋ 預設開 審查員");
    expect(lines()).toEqual([undefined, undefined]);
  });
});

it.each([
  ["只選了模型", { model: "opus" }, "opus"],
  ["只選了思考程度", { effort: "high" }, "照 agent 的預設・高"],
])("%s：寫出目前的選擇", async (_, chosen, text) => {
  openApp(state(), { list_agents: () => agentList({ claude: chosen }) });
  await openSettings();
  const item = await trigger("Claude Code");
  expect(item.textContent).toBe(text);
  expect(item.getAttribute("aria-label")).toBe(`選 Claude Code 的模型與思考程度，目前是「${text}」`);
});

describe("模型的清單", () => {
  it("打開那一種 agent 的選單才問，讀取期間可以選別的；問到的在兩個地方共用，不再問第二次", async () => {
    let answer = (_: unknown) => {};
    const app = openApp(state(), {
      ...remembering(agentList({}, { default: "codex" })),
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
    await openMenu("acme-web");
    expect(names(await openLine("模型"), "模型")).toHaveLength(3);
    expect(app.calls("list_models")).toHaveLength(1);
  });

  it("只打開「思考程度」：清單還在讀或取不到時也說明，取得之後只留模型支援的", async () => {
    const chosen = agentList({ codex: { model: "gpt-6-luna" } }, { default: "codex" });
    let answer = (_: unknown) => {};
    const app = openApp(state(), { ...remembering(chosen), list_models: () => new Promise((resolve) => (answer = resolve)) });
    await openMenu("acme-web");
    const efforts = await openLine("思考程度");
    const described = (description: string) => efforts.queryByRole("group", { name: "思考程度", description });
    expect(described("讀取中…")).toBeTruthy();
    await app.expectAccessible({ menuOpen: true });
    await act(async () => answer({ models: null }));
    expect(described("沒有取得清單，不知道這個模型支援哪些")).toBeTruthy();
    expect(names(efforts, "思考程度")).toEqual(["照 agent 的預設", "低", "高", "最高", "ultra"]);

    await userEvent.keyboard("{Escape}{Escape}");
    await openMenu("acme-web");
    const again = await openLine("思考程度");
    await act(async () => answer({ models: CODEX }));
    expect(names(again, "思考程度")).toEqual(["照 agent 的預設", "低", "高"]);
    expect(again.queryByText(/讀取中|沒有取得清單/)).toBeNull();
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

describe("讀取期間就選了或停在某一項，清單才回來", () => {
  const chosen = { model: "gpt-6-luna", effort: "high" };
  const reading = async () => {
    let answer = (_: unknown) => {};
    const app = openApp(state(), {
      ...remembering(agentList({ codex: chosen })),
      list_models: () => new Promise((resolve) => (answer = resolve)),
    });
    const menu = await openPicker("Codex");
    return { app, menu, answer: () => act(async () => answer({ models: CODEX })) };
  };
  const item = (menu: Menu, name: "模型" | "思考程度", text: string) =>
    group(menu, name).getByRole("menuitemradio", { name: text });

  it("選的思考程度模型不支援：仍是目前的選擇，並標示出來；換成別的之後就不列了", async () => {
    const { app, menu, answer } = await reading();
    await pick(menu, "思考程度", "ultra");
    await answer();
    expect(names(menu, "思考程度")).toEqual(["照 agent 的預設", "低", "高", "ultra這個模型不支援"]);
    expect(checked(menu, "思考程度")).toBe("ultra這個模型不支援");
    expect(app.calls("set_agent_model")).toEqual([{ agent: "codex", model: "gpt-6-luna", effort: "ultra" }]);
    await app.expectAccessible({ menuOpen: true });
    await pick(menu, "思考程度", "低");
    expect(names(menu, "思考程度")).toEqual(["照 agent 的預設", "低", "高"]);
  });

  it.each([
    ["停在目前的模型：留在原處", "模型", "gpt-6-luna", "GPT-6-Luna"],
    ["停在支援的思考程度：留在原處", "思考程度", "低", "低"],
    ["停在不支援的思考程度：那一項不見了，回到目前的", "思考程度", "ultra", "高"],
  ] as const)("鍵盤%s", async (_, name, before, after) => {
    const { menu, answer } = await reading();
    act(() => item(menu, name, before).focus());
    await answer();
    expect(document.activeElement).toBe(item(menu, name, after));
  });
});

describe("開新的 agent", () => {
  it.each([
    ["存好", false],
    ["存不起來", true],
  ])("選了模型馬上按「＋」：等到%s才開，畫面寫的和開起來的才相同", async (_, fails) => {
    const backend = remembering();
    let settle = () => {};
    const app = openApp(state(), {
      ...backend,
      set_agent_model: (args) =>
        new Promise((resolve, reject) => {
          settle = () => (fails ? reject("error.settingsUnreadable") : resolve(backend.set_agent_model(args)));
        }),
      start_agent: () => "t18k",
    });
    await openMenu("acme-web");
    await pick(await openLine("模型"), "模型", "opus");
    await userEvent.keyboard("{Escape}{Escape}");
    const plus = await screen.findByRole<HTMLButtonElement>("button", { name: "在 acme-web 開新的 agent" });
    await userEvent.click(plus);
    expect(plus.disabled).toBe(true);
    expect(app.calls("start_agent")).toEqual([]);
    await act(async () => settle());
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  const HINT = /可能是選的模型或思考程度不能用，可以改回「照 agent 的預設」再試/;
  it.each<[string, Parameters<typeof agentList>[0], string, boolean]>([
    ["選過模型", { pi: { model: "no-such-model" } }, "Pi", true],
    ["選過思考程度，按「＋」開預設的", { claude: { effort: "high" } }, "＋", true],
    ["選的是別種 agent 的", { claude: { model: "opus" } }, "Pi", false],
    ["一般終端機", { claude: { model: "opus" } }, "終端機", false],
  ])("一開就以錯誤結束，%s：說明有沒有提到選擇；選擇不變", async (_, changes, what, hinted) => {
    const app = openApp(state(), {
      list_agents: () => agentList(changes),
      start_agent: () => "t18k",
      failed_to_start: () => true,
    });
    if (what === "＋") await userEvent.click(await screen.findByRole("button", { name: "在 acme-web 開新的 agent" }));
    else await userEvent.click((await openMenu("acme-web")).getByRole("menuitem", { name: what }));
    expect(await screen.findByText("沒有開起來")).toBeTruthy();
    expect(screen.queryByText(HINT) !== null).toBe(hinted);
    expect(app.calls("set_agent_model")).toEqual([]);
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

  it.each(["「＋」的選單", "設定"])("從%s填剛推出的模型：之後就用它，思考程度不變", async (place) => {
    const app = openApp(state(), remembering(agentList({ claude: { effort: "high" } })));
    if (place !== "設定") await openMenu("acme-web");
    const menu = place === "設定" ? await openPicker("Claude Code") : await openLine("模型");
    await userEvent.click(menu.getByRole("menuitem", { name: "自己填…" }));
    const dialog = screen.getByRole("alertdialog", { name: "Claude Code 的模型" });
    await waitFor(async () => expect(document.activeElement).toBe(await field()));
    await app.expectAccessible();
    await userEvent.type(await field(), "claude-next-preview{Enter}");
    expect(app.calls("set_agent_model")).toEqual([{ agent: "claude", model: "claude-next-preview", effort: "high" }]);
    await waitFor(() => expect(dialog.isConnected).toBe(false));
    // 焦點回到打開它的地方。
    const opener = place === "設定" ? trigger("Claude Code") : screen.findByRole("button", { name: "acme-web 的選單" });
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

  /** 送出 `opus`，還沒存好的那一刻。 */
  const submitted = async () => {
    let settle = (_?: string) => {};
    const backend = remembering();
    const app = openApp(state(), {
      ...backend,
      set_agent_model: (args) =>
        new Promise((resolve, reject) => {
          settle = (reason) => (reason ? reject(reason) : resolve(backend.set_agent_model(args)));
        }),
    });
    await userEvent.click((await openPicker("Claude Code")).getByRole("menuitem", { name: "自己填…" }));
    await userEvent.type(await field(), "opus{Enter}");
    return { app, settle: (reason?: string) => act(async () => settle(reason)) };
  };

  it("輸入法選字時的 Esc 是取消選字，不關閉", async () => {
    openApp(state(), remembering());
    await userEvent.click((await openPicker("Claude Code")).getByRole("menuitem", { name: "自己填…" }));
    fireEvent.keyDown(await field(), { key: "Escape", keyCode: 229 });
    expect(screen.getByRole("alertdialog")).toBeTruthy();
    fireEvent.keyDown(await field(), { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
  });

  it("還沒存好時不能改字，也不能再送一次", async () => {
    const { app, settle } = await submitted();
    await userEvent.type(await field(), "[[1m]{Enter}");
    expect((await field()).value).toBe("opus");
    expect(screen.getByRole<HTMLButtonElement>("button", { name: "使用" }).disabled).toBe(true);
    await app.expectAccessible();
    await settle("error.modelName");
    expect(document.activeElement).toBe(await field());
    await userEvent.type(await field(), "[[1m]{Enter}");
    await settle();
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(app.calls("set_agent_model").map(({ model }) => model)).toEqual(["opus", "opus[1m]"]);
  });

  it.each([
    ["存不起來：仍然說明原因", "error.settingsUnreadable"],
    ["存好了：不關掉後來打開的對話框", undefined],
  ])("還沒存好就關掉對話框，之後%s", async (_, reason) => {
    const { settle } = await submitted();
    await userEvent.click(screen.getByRole("button", { name: "取消" }));
    await userEvent.click((await openPicker("Codex")).getByRole("menuitem", { name: "自己填…" }));
    await settle(reason);
    expect(screen.getByRole("alertdialog", { name: "Codex 的模型" })).toBeTruthy();
    expect(screen.queryByText("設定檔讀不出來，這次沒有更動它") !== null).toBe(reason !== undefined);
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

  it("設定裡自己加的 agent 沒有", async () => {
    openApp(state(), { list_agents: () => agentList({ pi: { installed: false } }, { custom: [reviewer] }) });
    await openSettings();
    expect(await screen.findByText("claude --model opus")).toBeTruthy();
    const pickers = screen
      .queryAllByRole("button", { name: /的模型與思考程度/ })
      .map((one) => /^選 (.+) 的模型/.exec(one.getAttribute("aria-label")!)![1]);
    expect(pickers).toEqual(["Claude Code", "Codex", "Antigravity"]);
  });
});

it("只用鍵盤：方向鍵進到子選單選模型，再回到選單", async () => {
  const app = openApp(state(), remembering());
  const arrow = within(await screen.findByRole("region", { name: "acme-web" })).getByRole("button", { name: "acme-web 的選單" });
  act(() => arrow.focus());
  await userEvent.keyboard("{Enter}");
  expect(document.activeElement!.textContent).toContain("Claude Code");
  // 最後三列依序是預設、模型與思考程度。
  await userEvent.keyboard("{End}{ArrowUp}");
  expect(document.activeElement).toBe(menuLine("模型"));
  await userEvent.keyboard("{ArrowRight}");
  const menu = within(await screen.findByRole("menu", { name: /^模型/ }));
  await waitFor(() => expect(menu.getByRole("menuitemradio", { name: "opus" })).toBeTruthy());
  await userEvent.keyboard("{ArrowDown}{Enter}");
  expect(app.calls("set_agent_model")).toEqual([{ agent: "claude", model: "opus", effort: null }]);
  expect(checked(menu, "模型")).toBe("opus");
  await userEvent.keyboard("{ArrowLeft}");
  expect(document.activeElement).toBe(menuLine("模型"));
  expect(document.activeElement!.textContent).toBe("模型 opus");
});
