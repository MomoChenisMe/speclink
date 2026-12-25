import { act, cleanup, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { emit } from "@tauri-apps/api/event";
import { describe, expect, it, vi } from "vitest";

import type { AgentStatus } from "../guide";
import { agent, GUIDE_TEXT, guideStatus, herdState, openApp } from "./openApp";

const unasked = (id: "claude" | "codex" | "pi") => agent(id, { enabled: null, state: "absent" });

/** 記得每種 agent 狀態的假後端；`failing` 裡的 agent 寫不進去。 */
function backend(agents: AgentStatus[], failing: Record<string, string> = {}) {
  const change = (id: unknown, extra: Partial<AgentStatus>) => {
    agents = agents.map((item) => (item.id === id ? { ...item, ...extra } : item));
  };
  return {
    failing,
    change,
    commands: {
      guide_status: () => guideStatus(agents),
      guide_apply: ({ agents: ids }: Record<string, unknown>) => {
        const written = [];
        const failed = [];
        for (const id of ids as string[]) {
          const reason = failing[id];
          change(id, reason ? { enabled: true, reason } : { enabled: true, state: "current", reason: null, kept: false });
          if (reason) failed.push({ id, reason });
          else written.push({ id, path: agents.find((item) => item.id === id)!.path, canRestore: false });
        }
        return { written, failed };
      },
      guide_disable: ({ agent: id }: Record<string, unknown>) => change(id, { enabled: false, state: "absent" }),
      guide_keep_mine: ({ agent: id }: Record<string, unknown>) => change(id, { kept: true }),
      guide_restore: ({ agent: id }: Record<string, unknown>) =>
        change(id, { state: "outdated", kept: true, canRestore: false }),
      guide_diff: () => [
        { kind: "same", text: "- 沒有變的一行" },
        { kind: "old", text: "- 舊的一行" },
        { kind: "new", text: "- 新的一行" },
      ],
    },
  };
}

/** 還沒有結果的動作：測試決定它什麼時候完成。 */
function pending<T>() {
  let done!: (value: T) => void;
  const promise = new Promise<T>((resolve) => (done = resolve));
  return { promise, done };
}

const disabled = (element: HTMLElement) => (element as HTMLButtonElement).disabled;
/** 問要不要寫入的對話框，不論是不是第一次開啟。 */
const askDialog = () => screen.findByRole("alertdialog", { name: /^(第一次開啟 Speclink Herd|把 Herdr 的用法教給 agent？)$/ });
/** 確認的按鈕：第一次開啟時是「加入並開始」。 */
const confirm = (dialog: HTMLElement) => within(dialog).getByRole("button", { name: /^(加入並開始|寫入)$/ });
/** 第一次開啟時找到的，每一行的文字。 */
const foundLines = (dialog: HTMLElement) => {
  const list = within(dialog).queryByRole("list", { name: "找到了什麼" });
  return list && within(list).getAllByRole("listitem").map((one) => [...one.children].map((part) => part.textContent).filter(Boolean));
};
const noDialog = () => waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
const button = (name: string, within_: HTMLElement) => within(within_).getByRole("button", { name });

async function openGuidePage() {
  await userEvent.click(await screen.findByRole("button", { name: "設定" }));
  await userEvent.click(screen.getByRole("button", { name: "Herdr 用法" }));
}

const agentRow = (name: string) => screen.findByRole("group", { name });

describe("第一次寫入前先取得同意", () => {
  it("同意寫入：先看到完整內容與檔案位置，寫好後列出寫了哪些檔案", async () => {
    const app = openApp(herdState(), backend([unasked("claude"), unasked("codex")]).commands);
    const dialog = await askDialog();
    expect(within(dialog).getByRole("region", { name: "會寫入的內容" }).textContent).toBe(GUIDE_TEXT);
    expect(within(dialog).getByText("/home/me/.claude/CLAUDE.md")).toBeTruthy();
    expect(within(dialog).getByText("/home/me/.codex/AGENTS.md")).toBeTruthy();
    await app.expectAccessible();
    expect(app.calls("guide_apply")).toEqual([]);

    await userEvent.click(confirm(dialog));
    await noDialog();
    expect(app.calls("guide_apply")).toEqual([{ agents: ["claude", "codex"], replaceEdited: false }]);
    expect(await screen.findByText("已寫入 Herdr 用法")).toBeTruthy();
    expect(screen.getByText("/home/me/.claude/CLAUDE.md")).toBeTruthy();
    expect(screen.getByText("/home/me/.codex/AGENTS.md")).toBeTruthy();
  });

  it("第一次開啟：先列出找到了什麼，再問要不要加入", async () => {
    const connection = { state: "connected", version: "0.1.23" } as const;
    const app = openApp(herdState({ connection }), backend([unasked("claude"), unasked("codex")]).commands);
    const dialog = await screen.findByRole("alertdialog", { name: "第一次開啟 Speclink Herd" });
    expect(foundLines(dialog)).toEqual([
      ["Herdr 核心 hc", "0.1.23"],
      ["speclink", "內建"],
      ["Claude Code、Codex", "找到 2 個"],
    ]);
    expect(within(dialog).getAllByRole("button").map((one) => one.textContent)).toEqual(["先不要", "加入並開始"]);
    await app.expectAccessible();
    await userEvent.click(button("加入並開始", dialog));
    await noDialog();
    expect(app.calls("guide_apply")).toEqual([{ agents: ["claude", "codex"], replaceEdited: false }]);
  });

  it("第一次開啟時有一個寫不進去：找到的仍是全部，標題與按鈕也不變", async () => {
    openApp(herdState(), backend([unasked("claude"), unasked("codex")], { codex: "guide.notText" }).commands);
    const dialog = await askDialog();
    await userEvent.click(button("加入並開始", dialog));
    await within(dialog).findByRole("alert");
    expect(within(dialog).getAllByRole("checkbox")).toHaveLength(1);
    expect(foundLines(dialog)![2]).toEqual(["Claude Code、Codex", "找到 2 個"]);
    expect(within(dialog).getByRole("heading", { name: "第一次開啟 Speclink Herd" })).toBeTruthy();
    expect(button("加入並開始", dialog)).toBeTruthy();
  });

  it("還沒選過、但規則檔讀不懂的也算第一次開啟：列在找到的裡面，不問要不要寫", async () => {
    openApp(herdState(), backend([agent("claude", { enabled: null, state: "broken" }), unasked("pi")]).commands);
    const dialog = await askDialog();
    expect(foundLines(dialog)![2]).toEqual(["Claude Code、Pi", "找到 2 個"]);
    expect(within(dialog).getAllByRole("checkbox").map((box) => box.getAttribute("aria-label"))).toEqual(["Pi"]);
  });

  it.each([
    ["規則檔裡已經有這一段的", agent("claude")],
    ["以前選了不要的", agent("claude", { enabled: false, state: "absent" })],
  ])("還有%s agent：不是第一次開啟，標題與按鈕和以前相同", async (_, other) => {
    openApp(herdState(), backend([other, unasked("pi")]).commands);
    const dialog = await screen.findByRole("alertdialog", { name: "把 Herdr 的用法教給 agent？" });
    expect(foundLines(dialog)).toBeNull();
    expect(within(dialog).getAllByRole("button").map((one) => one.textContent)).toEqual(["先不要", "寫入"]);
  });

  it("取消其中一個：只寫勾選的，另一個記下不要寫", async () => {
    const app = openApp(herdState(), backend([unasked("claude"), unasked("codex")]).commands);
    const dialog = await askDialog();
    await userEvent.click(within(dialog).getByRole("checkbox", { name: "Codex" }));
    await userEvent.click(confirm(dialog));
    await noDialog();
    expect(app.calls("guide_apply")).toEqual([{ agents: ["claude"], replaceEdited: false }]);
    expect(app.calls("guide_disable")).toEqual([{ agent: "codex" }]);
  });

  it("全部取消：不能按寫入", async () => {
    openApp(herdState(), backend([unasked("claude")]).commands);
    const dialog = await askDialog();
    await userEvent.click(within(dialog).getByRole("checkbox", { name: "Claude Code" }));
    expect(disabled(confirm(dialog))).toBe(true);
  });

  it("先不要：什麼都不寫，記下來，設定頁仍可以打開", async () => {
    const app = openApp(herdState(), backend([unasked("claude"), unasked("codex")]).commands);
    await userEvent.click(button("先不要", await askDialog()));
    await noDialog();
    await waitFor(() => expect(app.calls("guide_disable")).toEqual([{ agent: "claude" }, { agent: "codex" }]));
    expect(app.calls("guide_apply")).toEqual([]);
    await openGuidePage();
    const toggle = within(await agentRow("Codex")).getByRole("switch") as HTMLButtonElement;
    expect([toggle.getAttribute("aria-checked"), toggle.disabled]).toEqual(["false", false]);
  });

  it("之後才裝了另一種 agent：只詢問還沒選過的", async () => {
    openApp(herdState(), backend([agent("claude"), unasked("pi")]).commands);
    const dialog = await askDialog();
    expect(within(dialog).getAllByRole("checkbox").map((box) => box.getAttribute("aria-label"))).toEqual(["Pi"]);
    expect(foundLines(dialog)).toBeNull();
  });

  it("不確定規則檔在哪裡：不詢問，設定頁仍可以打開", async () => {
    const app = openApp(herdState(), { guide_status: () => guideStatus([unasked("claude")], { certain: false }) });
    await waitFor(() => expect(app.calls("guide_status")).toHaveLength(1));
    await openGuidePage();
    expect(disabled(within(await agentRow("Claude Code")).getByRole("switch"))).toBe(false);
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("正在寫入時不能取消，也不能再按一次", async () => {
    const writing = pending<unknown>();
    const app = openApp(herdState(), { ...backend([unasked("claude")]).commands, guide_apply: () => writing.promise });
    const dialog = await askDialog();
    await userEvent.click(confirm(dialog));
    expect([disabled(confirm(dialog)), disabled(button("先不要", dialog))]).toEqual([true, true]);
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("alertdialog")).toBe(dialog);
    writing.done({ written: [{ id: "claude", path: "/home/me/.claude/CLAUDE.md", canRestore: false }], failed: [] });
    await noDialog();
    await screen.findByText("已寫入 Herdr 用法");
    expect(app.calls("guide_disable")).toEqual([]);
  });

  it("選了先不要，還沒記好之前不能寫入", async () => {
    const saving = pending<void>();
    const fake = backend([unasked("claude")]);
    openApp(herdState(), { ...fake.commands, guide_disable: () => saving.promise });
    const dialog = await askDialog();
    await userEvent.click(button("先不要", dialog));
    expect(disabled(confirm(dialog))).toBe(true);
    saving.done();
    await noDialog();
  });

  it("寫入的動作本身失敗：說明原因，可以再按一次", async () => {
    openApp(herdState(), { ...backend([unasked("claude")]).commands, guide_apply: () => Promise.reject("後端停了") });
    const dialog = await askDialog();
    await userEvent.click(confirm(dialog));
    await screen.findByText("後端停了");
    expect(disabled(confirm(dialog))).toBe(false);
  });

  it("關掉對話框後重讀狀態，設定頁看得到剛才的選擇", async () => {
    const { commands } = backend([unasked("claude"), unasked("codex")]);
    // 打開設定頁時的重新尋找一直沒有結果，看到的就是關掉對話框之後的那一份。
    const never = new Promise(() => {});
    openApp(herdState(), { ...commands, guide_status: ({ recheck }) => (recheck ? never : commands.guide_status()) });
    const dialog = await askDialog();
    await userEvent.click(within(dialog).getByRole("checkbox", { name: "Codex" }));
    await userEvent.click(confirm(dialog));
    await noDialog();
    await openGuidePage();
    expect(within(await agentRow("Claude Code")).getByRole("switch").getAttribute("aria-checked")).toBe("true");
  });

  it("還沒連上 herdr-core：不檢查也不詢問，連上之後才問", async () => {
    const app = openApp(
      herdState({ connection: { state: "notRunning", version: null } }),
      backend([unasked("claude")]).commands,
    );
    await screen.findByText("hc 沒在執行");
    expect(app.calls("guide_status")).toEqual([]);
    await app.send(herdState());
    await askDialog();
  });

  it("都選過了：不詢問", async () => {
    const app = openApp(herdState(), backend([agent("claude"), agent("codex", { enabled: false, state: "absent" })]).commands);
    await waitFor(() => expect(app.calls("guide_status")).toHaveLength(1));
    await openGuidePage();
    await agentRow("Codex");
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("有一個寫不進去：其他的照寫，留在對話框說明原因並可以再試", async () => {
    const fake = backend([unasked("claude"), unasked("codex")], { codex: "guide.notText" });
    const app = openApp(herdState(), fake.commands);
    const dialog = await askDialog();
    await userEvent.click(confirm(dialog));
    expect((await within(dialog).findByRole("alert")).textContent).toContain("另存成 UTF-8");
    expect(within(dialog).getAllByRole("checkbox")).toHaveLength(1);
    // 通知會蓋住對話框的按鈕，關掉對話框之後才出現。
    expect(screen.queryByText("已寫入 Herdr 用法")).toBeNull();
    await app.expectAccessible();
    delete fake.failing.codex;
    await userEvent.click(confirm(dialog));
    await noDialog();
    await screen.findByText("已寫入 Herdr 用法");
    expect(screen.getByText("/home/me/.claude/CLAUDE.md")).toBeTruthy();
    expect(screen.getByText("/home/me/.codex/AGENTS.md")).toBeTruthy();
    expect(app.calls("guide_apply").slice(-1)).toEqual([{ agents: ["codex"], replaceEdited: false }]);
  });
});

describe("自動更新的通知", () => {
  const updated = [{ id: "claude" as const, path: "/home/me/.claude/CLAUDE.md", canRestore: true }];
  const outdated = () => backend([agent("claude", { canRestore: true })]);

  it("列出更新了哪些檔案，可以看差異", async () => {
    const app = openApp(herdState(), outdated().commands);
    await waitFor(() => expect(app.calls("guide_status")).toHaveLength(1));
    await app.sendUpdated(updated);
    expect(await screen.findByText("已更新 Herdr 用法")).toBeTruthy();
    expect(screen.getByText("/home/me/.claude/CLAUDE.md")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "看差異" }));
    const dialog = await screen.findByRole("alertdialog", { name: "Claude Code 的差異" });
    expect(document.activeElement).toBe(button("關閉", dialog));
    expect((await within(dialog).findByText("- 舊的一行")).closest("li")?.textContent).toBe("移除：- 舊的一行");
    expect(within(dialog).getByText("- 新的一行").closest("li")?.textContent).toBe("新增：- 新的一行");
    expect(app.calls("guide_diff")).toEqual([{ agent: "claude" }]);
    await app.expectAccessible();
    await userEvent.click(button("關閉", dialog));
    await noDialog();
  });

  it("還原：回到更新前的內容，按鈕換成已還原", async () => {
    const app = openApp(herdState(), outdated().commands);
    await waitFor(() => expect(app.calls("guide_status")).toHaveLength(1));
    await app.sendUpdated(updated);
    await userEvent.click(await screen.findByRole("button", { name: "還原" }));
    expect(await screen.findByText("已還原")).toBeTruthy();
    expect(app.calls("guide_restore")).toEqual([{ agent: "claude" }]);
    expect(screen.queryByRole("button", { name: "還原" })).toBeNull();
  });

  it("還原的時候不能再按一次；完成後開著的設定頁跟著變", async () => {
    const restoring = pending<void>();
    const fake = outdated();
    const app = openApp(herdState(), { ...fake.commands, guide_restore: () => restoring.promise });
    await openGuidePage();
    const row = await agentRow("Claude Code");
    await app.sendUpdated(updated);
    const file = (await screen.findByText("已更新 Herdr 用法")).closest("li")!;
    await userEvent.click(button("還原", file));
    expect(disabled(button("還原", file))).toBe(true);
    fake.change("claude", { state: "outdated", kept: true, canRestore: false });
    restoring.done();
    await screen.findByText("已還原");
    expect(await within(row).findByText(/你選了不換成新的/)).toBeTruthy();
  });

  it("第一次讀取狀態時就送出的通知也看得到", async () => {
    const { commands } = outdated();
    let checked = false;
    openApp(herdState(), {
      ...commands,
      guide_status: () => {
        // 後端的檢查只做一次，漏掉就沒有了。
        if (!checked) void emit("guide-updated", updated);
        checked = true;
        return commands.guide_status();
      },
    });
    expect(await screen.findByText("已更新 Herdr 用法")).toBeTruthy();
  });

  it("檢查到一半斷線：通知仍看得到", async () => {
    const checking = pending<unknown>();
    const app = openApp(herdState(), { guide_status: () => checking.promise });
    await waitFor(() => expect(app.calls("guide_status")).toHaveLength(1));
    await app.send(herdState({ connection: { state: "notRunning", version: null } }));
    await app.sendUpdated(updated);
    expect(await screen.findByText("已更新 Herdr 用法")).toBeTruthy();
    await act(async () => checking.done(guideStatus()));
  });

  it("畫面關掉後不再聽通知", async () => {
    const app = openApp(herdState());
    await waitFor(() => expect(app.calls("guide_status")).toHaveLength(1));
    const { __TAURI_EVENT_PLUGIN_INTERNALS__: events } = window as unknown as {
      __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: (event: string, id: number) => void };
    };
    const stopped = vi.spyOn(events, "unregisterListener");
    cleanup();
    await waitFor(() => expect(stopped).toHaveBeenCalledWith("guide-updated", expect.anything()));
  });
});

describe("Herdr 用法頁", () => {
  it("列出已安裝的 agent、檔案位置、開關、完整內容與版本，打開時重新找一次", async () => {
    const app = openApp(herdState(), backend([agent("claude"), agent("codex", { enabled: false, state: "absent" })]).commands);
    await openGuidePage();
    const claude = await agentRow("Claude Code");
    expect(within(claude).getByText("/home/me/.claude/CLAUDE.md")).toBeTruthy();
    expect(within(claude).getByRole("switch").getAttribute("aria-checked")).toBe("true");
    expect(within(await agentRow("Codex")).getByRole("switch").getAttribute("aria-checked")).toBe("false");
    const content = screen.getByRole("region", { name: "寫入的內容" });
    expect(content.textContent).toContain("用 hc label 標記變更");
    expect(content.textContent).toContain("第 2 版");
    await waitFor(() => expect(app.calls("guide_status")).toContainEqual({ recheck: true }));
    await app.expectAccessible();
  });

  it("打開與關掉其中一個，不影響另一個", async () => {
    const app = openApp(herdState(), backend([agent("claude"), agent("codex", { enabled: false, state: "absent" })]).commands);
    await openGuidePage();
    await userEvent.click(within(await agentRow("Codex")).getByRole("switch"));
    expect(app.calls("guide_apply")).toEqual([{ agents: ["codex"], replaceEdited: false }]);
    await waitFor(async () =>
      expect(within(await agentRow("Codex")).getByRole("switch").getAttribute("aria-checked")).toBe("true"),
    );
    await userEvent.click(within(await agentRow("Claude Code")).getByRole("switch"));
    await waitFor(() => expect(app.calls("guide_disable")).toEqual([{ agent: "claude" }]));
    expect(within(await agentRow("Codex")).getByRole("switch").getAttribute("aria-checked")).toBe("true");
  });

  it("使用者改過：可以保留我的，同一版不再詢問", async () => {
    const app = openApp(herdState(), backend([agent("claude", { state: "edited", edited: true })]).commands);
    await openGuidePage();
    const row = await agentRow("Claude Code");
    expect(within(row).getByText(/你改過這一段/)).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(button("保留我的", row));
    expect(app.calls("guide_keep_mine")).toEqual([{ agent: "claude" }]);
    await waitFor(() => expect(within(row).queryByRole("button", { name: "保留我的" })).toBeNull());
    expect(button("換成新的", row)).toBeTruthy();
  });

  it("使用者改過：可以換成新的，也可以先看差異", async () => {
    const app = openApp(herdState(), backend([agent("claude", { state: "edited", edited: true })]).commands);
    await openGuidePage();
    const row = await agentRow("Claude Code");
    await userEvent.click(button("看差異", row));
    await userEvent.click(button("關閉", await screen.findByRole("alertdialog", { name: "Claude Code 的差異" })));
    await noDialog();
    await userEvent.click(button("換成新的", row));
    expect(app.calls("guide_apply")).toEqual([{ agents: ["claude"], replaceEdited: true }]);
    await waitFor(() => expect(within(row).queryByText(/你改過這一段/)).toBeNull());
  });

  it("關掉改過的段落：先說明改過的內容也會移除，確認後才移除", async () => {
    const fake = backend([agent("claude")]);
    const app = openApp(herdState(), fake.commands);
    await openGuidePage();
    const row = await agentRow("Claude Code");
    // 打開這一頁之後才改的，也要問。
    fake.change("claude", { state: "edited", edited: true });
    await userEvent.click(within(row).getByRole("switch"));
    let dialog = await screen.findByRole("alertdialog", { name: "要移除你改過的內容嗎？" });
    await userEvent.click(button("取消", dialog));
    await noDialog();
    expect(app.calls("guide_disable")).toEqual([]);
    await userEvent.click(within(row).getByRole("switch"));
    dialog = await screen.findByRole("alertdialog", { name: "要移除你改過的內容嗎？" });
    await app.expectAccessible();
    await userEvent.click(button("移除", dialog));
    await waitFor(() => expect(app.calls("guide_disable")).toEqual([{ agent: "claude" }]));
  });

  it("關掉比 app 新、又改過的段落：一樣先說明", async () => {
    const app = openApp(herdState(), backend([agent("claude", { state: "newer", edited: true })]).commands);
    await openGuidePage();
    await userEvent.click(within(await agentRow("Claude Code")).getByRole("switch"));
    await screen.findByRole("alertdialog", { name: "要移除你改過的內容嗎？" });
    expect(app.calls("guide_disable")).toEqual([]);
  });

  it("重讀狀態失敗：說明原因，按鈕仍可以按", async () => {
    const fake = backend([agent("claude")]);
    let broken = false;
    const app = openApp(herdState(), {
      ...fake.commands,
      guide_status: () => (broken ? Promise.reject("後端停了") : fake.commands.guide_status()),
    });
    await openGuidePage();
    const toggle = within(await agentRow("Claude Code")).getByRole("switch");
    // 連上時與打開這一頁各讀一次。
    await waitFor(() => expect(app.calls("guide_status")).toHaveLength(2));
    broken = true;
    await userEvent.click(toggle);
    await screen.findByText("後端停了");
    expect(app.calls("guide_disable")).toEqual([]);
    expect(disabled(toggle)).toBe(false);
  });

  it("更新之後可以還原", async () => {
    const app = openApp(herdState(), backend([agent("claude", { canRestore: true })]).commands);
    await openGuidePage();
    const row = await agentRow("Claude Code");
    await userEvent.click(button("還原", row));
    expect(app.calls("guide_restore")).toEqual([{ agent: "claude" }]);
    expect(await within(row).findByText(/你選了不換成新的/)).toBeTruthy();
  });

  it.each([
    ["已寫入最新的內容", {}, "已寫入第 2 版"],
    ["關著、檔案裡沒有", { enabled: false, state: "absent" }, "沒有寫入"],
    ["關著、檔案裡卻有", { enabled: false }, "檔案裡還有這一段"],
    ["打開了卻沒有寫入", { state: "absent" }, "還沒有寫入"],
    ["檔案裡的比 app 新", { state: "newer" }, "請更新 Speclink Herd"],
    ["少了結尾的標記", { state: "broken", reason: "guide.noEnd" }, "少了結尾的標記"],
    ["少了開頭的標記", { state: "broken", reason: "guide.noStart" }, "少了開頭的標記"],
    ["標記重複", { state: "broken", reason: "guide.repeated" }, "標記重複了"],
    ["讀不出版本", { state: "broken", reason: "guide.noVersion" }, "讀不出版本"],
    ["不是 UTF-8", { state: "broken", reason: "guide.notText" }, "另存成 UTF-8 後再試"],
    ["系統回報的原因", { state: "absent", reason: "Permission denied (os error 13)" }, "Permission denied (os error 13)"],
    ["系統回報的原因可以怎麼做", { state: "absent", reason: "Permission denied (os error 13)" }, "權限"],
    ["Codex 另有優先的規則檔", { shadowedBy: "/home/me/.codex/AGENTS.override.md" }, "/home/me/.codex/AGENTS.override.md"],
  ] as [string, Partial<AgentStatus>, string][])("說明狀態：%s", async (_, extra, text) => {
    openApp(herdState(), backend([agent("codex", extra)]).commands);
    await openGuidePage();
    expect((await agentRow("Codex")).textContent).toContain(text);
  });

  it("寫入失敗：開關是開的，說明原因，可以再試", async () => {
    const fake = backend([agent("codex", { state: "absent", reason: "guide.busy" })], { codex: "guide.busy" });
    const app = openApp(herdState(), fake.commands);
    await openGuidePage();
    const row = await agentRow("Codex");
    expect(row.textContent).toContain("檔案正在被別的程式修改");
    delete fake.failing.codex;
    await userEvent.click(button("再試一次", row));
    expect(app.calls("guide_apply")).toEqual([{ agents: ["codex"], replaceEdited: false }]);
    await waitFor(() => expect(row.textContent).not.toContain("檔案正在被別的程式修改"));
  });

  it("標記壞掉：修好檔案之後可以在這一頁再試", async () => {
    const fake = backend([agent("codex", { state: "broken", reason: "guide.noEnd" })]);
    const app = openApp(herdState(), fake.commands);
    await openGuidePage();
    const row = await agentRow("Codex");
    await userEvent.click(button("再試一次", row));
    expect(app.calls("guide_apply")).toEqual([{ agents: ["codex"], replaceEdited: false }]);
    await waitFor(() => expect(row.textContent).toContain("已寫入第 2 版"));
  });

  it("沒有安裝任何 agent", async () => {
    openApp(herdState());
    await openGuidePage();
    expect(await screen.findByText("沒有找到已安裝的 agent")).toBeTruthy();
  });
});
