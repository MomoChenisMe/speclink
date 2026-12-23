import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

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

const askDialog = () => screen.findByRole("alertdialog", { name: "把 Herdr 的用法教給 agent？" });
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

    await userEvent.click(button("寫入", dialog));
    await noDialog();
    expect(app.calls("guide_apply")).toEqual([{ agents: ["claude", "codex"], replaceEdited: false }]);
    expect(await screen.findByText("已寫入 Herdr 用法")).toBeTruthy();
    expect(screen.getByText("/home/me/.claude/CLAUDE.md")).toBeTruthy();
    expect(screen.getByText("/home/me/.codex/AGENTS.md")).toBeTruthy();
  });

  it("取消其中一個：只寫勾選的，另一個記下不要寫", async () => {
    const app = openApp(herdState(), backend([unasked("claude"), unasked("codex")]).commands);
    const dialog = await askDialog();
    await userEvent.click(within(dialog).getByRole("checkbox", { name: "Codex" }));
    await userEvent.click(button("寫入", dialog));
    await noDialog();
    expect(app.calls("guide_apply")).toEqual([{ agents: ["claude"], replaceEdited: false }]);
    expect(app.calls("guide_disable")).toEqual([{ agent: "codex" }]);
  });

  it("全部取消：不能按寫入", async () => {
    openApp(herdState(), backend([unasked("claude")]).commands);
    const dialog = await askDialog();
    await userEvent.click(within(dialog).getByRole("checkbox", { name: "Claude Code" }));
    expect((button("寫入", dialog) as HTMLButtonElement).disabled).toBe(true);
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
    const names = within(await askDialog()).getAllByRole("checkbox").map((box) => box.getAttribute("aria-label"));
    expect(names).toEqual(["Pi"]);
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
    await userEvent.click(button("寫入", dialog));
    expect((await within(dialog).findByRole("alert")).textContent).toContain("檔案不是 UTF-8 文字");
    expect(within(dialog).getAllByRole("checkbox")).toHaveLength(1);
    // 通知會蓋住對話框的按鈕，關掉對話框之後才出現。
    expect(screen.queryByText("已寫入 Herdr 用法")).toBeNull();
    await app.expectAccessible();
    delete fake.failing.codex;
    await userEvent.click(button("寫入", dialog));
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
    await waitFor(() => expect(app.calls("guide_status").slice(-1)).toEqual([{ recheck: true }]));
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
    const app = openApp(herdState(), backend([agent("claude", { state: "edited" })]).commands);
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
    const app = openApp(herdState(), backend([agent("claude", { state: "edited" })]).commands);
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
    fake.change("claude", { state: "edited" });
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
    ["系統回報的原因", { state: "absent", reason: "Permission denied (os error 13)" }, "Permission denied (os error 13)"],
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

  it("沒有安裝任何 agent", async () => {
    openApp(herdState());
    await openGuidePage();
    expect(await screen.findByText("沒有找到已安裝的 agent")).toBeTruthy();
  });
});
