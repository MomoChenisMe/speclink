// 統籌用的技能：第一次按「全部做到封存」時先問，之後在設定管理，更新時通知。寫檔的規則見 apps/herd/core/src/lead_skill。
import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { emit } from "@tauri-apps/api/event";
import { describe, expect, it } from "vitest";

import type { LeadSkillStatus } from "../leadSkill";
import { main } from "./fakeTerminals";
import { agentList, board, guideStatus, agent, herdState, leadSkillStatus, openApp } from "./openApp";
import { change, openBoard } from "./openBoard";

const PATH = "/home/me/.claude/skills/herdr-speclink-lead";
const absent = leadSkillStatus({ state: "absent", isOurs: false, isUsable: false });

/** 記得技能狀態的假後端；`failure` 不是 null 時寫不進去。 */
function backend(status: LeadSkillStatus | null) {
  const state = { status, failure: null as string | null };
  const write = (next: LeadSkillStatus) => () => {
    if (state.failure) return Promise.reject(state.failure);
    state.status = next;
    return null;
  };
  return {
    state,
    commands: {
      lead_skill_status: () => state.status,
      lead_skill_put: write(leadSkillStatus()),
      lead_skill_remove: write(absent),
      lead_skill_restore: write(leadSkillStatus({ state: "outdated" })),
      lead_skill_diff: () => [
        { name: "SKILL.md", lines: [{ kind: "same", text: "沒有變的一行" }, { kind: "old", text: "舊的一行" }, { kind: "new", text: "新的一行" }] },
        { name: "messages/merge.md", lines: [{ kind: "new", text: "多出來的一行" }] },
      ],
    },
  };
}

const press = async (name: string) => userEvent.click(await screen.findByRole("button", { name }));
const dialog = (name: string | RegExp) => screen.findByRole("alertdialog", { name });
const noDialog = () => waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
const inside = (one: HTMLElement, name: string) => within(one).getByRole<HTMLButtonElement>("button", { name });

describe("加入技能前先取得同意", () => {
  const ASK = "加入統籌用的技能？";
  const begin = async (status: LeadSkillStatus) => {
    const skill = backend(status);
    const { app } = await openBoard(board([change("bulk-export")]), [], { ...skill.commands, start_agent: () => "t18k" });
    const start = main().getByRole("button", { name: /全部做到封存$/ });
    await userEvent.click(start);
    return { app, skill: skill.state, start };
  };

  it("第一次按：看過完整內容與位置，按「加入並開始」才寫入，接著開 Claude Code", async () => {
    const { app } = await begin(absent);
    const ask = await dialog(ASK);
    expect(within(ask).getByText(PATH)).toBeTruthy();
    const content = within(ask).getByRole("region", { name: "技能的內容" });
    expect(within(content).getAllByRole("heading").map((one) => one.textContent)).toEqual(["SKILL.md", "state.sh", "messages/merge.md"]);
    expect(content.textContent).toContain("統籌一批變更");
    expect(content.textContent).toContain("hc ls --json");
    expect(app.calls("lead_skill_put")).toEqual([]);
    expect(app.calls("start_agent")).toEqual([]);
    await app.expectAccessible();

    await userEvent.click(inside(ask, "加入並開始"));
    await noDialog();
    expect(app.calls("lead_skill_put")).toEqual([{ replaceChanged: false }]);
    expect(app.calls("start_agent")).toMatchObject([{ start: { agent: "claude", work: { lead: true } } }]);
  });

  it("先不要：沒有寫入，也沒有開 agent，焦點回到按鈕；再按一次會再問", async () => {
    const { app, start } = await begin(absent);
    await userEvent.click(inside(await dialog(ASK), "先不要"));
    await noDialog();
    expect(app.calls("lead_skill_put")).toEqual([]);
    expect(app.calls("start_agent")).toEqual([]);
    await waitFor(() => expect(document.activeElement).toBe(start));
    await userEvent.click(start);
    await dialog(ASK);
  });

  it("寫不進去：留在同一個對話框說明原因，沒有開 agent；兩個按鈕都還能按", async () => {
    const { app, skill } = await begin(absent);
    skill.failure = "Permission denied (os error 13)";
    const ask = await dialog(ASK);
    await userEvent.click(inside(ask, "加入並開始"));
    expect((await within(ask).findByRole("alert")).textContent).toContain("Permission denied (os error 13)。檢查檔案的權限與磁碟空間後再試。");
    expect(app.calls("start_agent")).toEqual([]);
    expect([inside(ask, "先不要").disabled, inside(ask, "加入並開始").disabled]).toEqual([false, false]);
    // 按鈕停用過，焦點仍在對話框裡，按 Tab 才不會跑到後面。
    expect(ask.contains(document.activeElement)).toBe(true);
    await app.expectAccessible();
    skill.failure = null;
    await userEvent.click(inside(ask, "加入並開始"));
    await noDialog();
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("加入的時候已經在開別的 agent：技能加好了，說明為什麼沒有開", async () => {
    const skill = backend(absent);
    const start_agent = () => new Promise(() => {});
    const { app } = await openBoard(board([change("bulk-export")]), [], { ...skill.commands, start_agent });
    await userEvent.click(main().getByRole("button", { name: /全部做到封存$/ }));
    const ask = await dialog(ASK);
    // 對話框開著時點不到「＋」，但它可能在打開之前就按下了。
    fireEvent.click(screen.getByRole("button", { name: "在 acme-web 開新的 agent", hidden: true }));
    await waitFor(() => expect(app.calls("start_agent")).toHaveLength(1));
    await userEvent.click(inside(ask, "加入並開始"));
    await noDialog();
    expect(app.calls("lead_skill_put")).toHaveLength(1);
    expect(await screen.findByText("正在開 agent")).toBeTruthy();
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it.each<[string, Partial<LeadSkillStatus>]>([
    ["使用者改過", { state: "changed" }],
    ["用腳本安裝的舊版", { state: "changed", isOurs: false }],
    ["還沒換新的", { state: "outdated" }],
    ["比 app 帶的新", { state: "newer" }],
    ["資料夾是連結，但用得了", { state: "unmanaged", isOurs: false, reason: "leadSkill.linked" }],
  ])("%s：不問，直接開", async (_, status) => {
    const { app } = await begin(leadSkillStatus(status));
    await waitFor(() => expect(app.calls("start_agent")).toHaveLength(1));
    expect(app.calls("lead_skill_put")).toEqual([]);
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it.each<[string, Partial<LeadSkillStatus>, string]>([
    ["讀不到", { state: "unmanaged", reason: "Permission denied (os error 13)" }, "讀不到技能的 SKILL.md。Permission denied (os error 13)。檢查檔案的權限與磁碟空間後再試。"],
    ["資料夾裡沒有 SKILL.md", { state: "changed" }, "讀不到技能的 SKILL.md。"],
  ])("%s：說明原因，不開 agent", async (_, status, reason) => {
    const { app } = await begin(leadSkillStatus({ ...status, isOurs: false, isUsable: false }));
    expect(await screen.findByText("統籌用的技能不能用")).toBeTruthy();
    const said = screen.getByText((_, one) => one?.tagName === "SPAN" && one.textContent === reason);
    expect(said).toBeTruthy();
    expect(screen.getByText(PATH)).toBeTruthy();
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("連按兩下：只開一個", async () => {
    const skill = backend(leadSkillStatus());
    const { app } = await openBoard(board([change("bulk-export")]), [], { ...skill.commands, start_agent: () => "t18k" });
    await userEvent.dblClick(main().getByRole("button", { name: /全部做到封存$/ }));
    await waitFor(() => expect(app.calls("start_agent")).toHaveLength(1));
    await act(() => new Promise((done) => setTimeout(done, 50)));
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("畫面還沒更新成「正在開」就再按一次：也只開一個", async () => {
    const skill = backend(leadSkillStatus());
    const { app } = await openBoard(board([change("bulk-export")]), [], { ...skill.commands, start_agent: () => "t18k" });
    const start = main().getByRole("button", { name: /全部做到封存$/ });
    await act(async () => {
      // `act` 結束才更新畫面；兩下之間讓讀技能狀態的那一步做完，第二下才會走到開 agent。
      start.click();
      await new Promise((done) => setTimeout(done, 5));
      start.click();
      await new Promise((done) => setTimeout(done, 5));
    });
    expect(app.calls("lead_skill_status")).toHaveLength(3);
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("沒有按就不問：打開 app 時只讀狀態", async () => {
    const app = openApp(herdState(), backend(absent).commands);
    await waitFor(() => expect(app.calls("lead_skill_status")).toHaveLength(1));
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });
});

describe("在設定管理統籌用的技能", () => {
  const ROW = "herdr-speclink-lead";
  const item = () => screen.findByRole("group", { name: ROW });
  const actions = async () => within(await item()).queryAllByRole("button").map((one) => one.textContent);
  const openPage = async (status: LeadSkillStatus | null) => {
    const skill = backend(status);
    const app = openApp(herdState(), { guide_status: () => guideStatus([agent("claude")]), ...skill.commands });
    await press("設定");
    await press("Herdr 用法");
    return { app, skill: skill.state };
  };

  it.each<[string, Partial<LeadSkillStatus>, string, string[]]>([
    ["還沒有", { state: "absent", isOurs: false, isUsable: false }, "還沒有加入。第一次按「全部做到封存」時也會問你。", ["加入"]],
    ["和 app 帶的相同", {}, "已加入第 2 版。Speclink Herd 有新版時會自動更新。", ["移除"]],
    ["相同，而且有換新前的內容", { canRestore: true }, "已加入第 2 版。Speclink Herd 有新版時會自動更新。", ["看差異", "還原", "移除"]],
    ["相同，但不是 app 加入的", { isOurs: false }, "和 Speclink Herd 帶的第 2 版相同，但不是它加入的，不會自動更新。", ["移除"]],
    ["比 app 帶的舊", { state: "outdated" }, "還不是最新的內容。", ["看差異", "換成新的", "移除"]],
    ["改過", { state: "changed" }, "你改過它，所以沒有換成新的。", ["看差異", "換成新的", "移除"]],
    ["不是 app 加入的", { state: "changed", isOurs: false }, "不是 Speclink Herd 加入的，內容也和它帶的不同，不會自動更新。", ["看差異", "換成新的", "移除"]],
    ["比 app 帶的新", { state: "newer" }, "比這個 app 帶的新，沒有更動它。請更新 Speclink Herd。", ["移除"]],
    ["資料夾是連結", { state: "unmanaged", isOurs: false, reason: "leadSkill.linked" }, "技能的資料夾是一個連結，由你自己管理，Speclink Herd 不會更動它。", []],
    ["讀不到", { state: "unmanaged", isOurs: false, isUsable: false, reason: "Permission denied (os error 13)" }, "Permission denied (os error 13)。檢查檔案的權限與磁碟空間後再試。", []],
  ])("%s：寫出位置、狀態與可以做的", async (_, status, text, buttons) => {
    const { app } = await openPage(leadSkillStatus(status));
    expect(within(await item()).getByText(PATH)).toBeTruthy();
    expect(within(await item()).getByText(text)).toBeTruthy();
    expect(await actions()).toEqual(buttons);
    await app.expectAccessible();
  });

  it("沒有安裝 Claude Code：寫出來，沒有「加入」", async () => {
    await openPage(null);
    const card = await screen.findByRole("region", { name: "統籌用的技能" });
    expect(within(card).getByText("沒有安裝 Claude Code，用不到這個技能。")).toBeTruthy();
    expect(within(card).queryByRole("button")).toBeNull();
  });

  it("加入：一樣先看過內容；加入之後不開 agent", async () => {
    const { app } = await openPage(absent);
    await userEvent.click(inside(await item(), "加入"));
    const ask = await dialog("加入統籌用的技能？");
    expect(app.calls("lead_skill_put")).toEqual([]);
    await userEvent.click(inside(ask, "加入"));
    await noDialog();
    expect(app.calls("lead_skill_put")).toEqual([{ replaceChanged: false }]);
    expect(app.calls("start_agent")).toEqual([]);
    expect(await actions()).toEqual(["移除"]);
  });

  it("移除 app 加入、沒有改過的：直接移除，狀態變成還沒有", async () => {
    const { app } = await openPage(leadSkillStatus());
    await userEvent.click(inside(await item(), "移除"));
    await waitFor(async () => expect(await actions()).toEqual(["加入"]));
    expect(app.calls("lead_skill_remove")).toEqual([{ removeChanged: false }]);
  });

  it("移除和 app 帶的相同、但不是 app 加入的：也先問", async () => {
    const { app } = await openPage(leadSkillStatus({ isOurs: false }));
    await userEvent.click(inside(await item(), "移除"));
    const ask = await dialog("要移除這個技能嗎？");
    expect(app.calls("lead_skill_remove")).toEqual([]);
    await userEvent.click(inside(ask, "移除"));
    await waitFor(() => expect(app.calls("lead_skill_remove")).toEqual([{ removeChanged: true }]));
  });

  it.each<[string, boolean, string, string, string]>([
    ["移除", true, "要移除你改過的技能嗎？", "整個資料夾會移除，包含你自己改的部分，不能復原。", "lead_skill_remove"],
    ["移除", false, "要移除這個技能嗎？", "它不是 Speclink Herd 加入的。整個資料夾會移除，不能復原。", "lead_skill_remove"],
    ["換成新的", true, "要換掉你改過的技能嗎？", "你改的部分會換成 Speclink Herd 帶的內容。換過之後可以還原一次。", "lead_skill_put"],
    ["換成新的", false, "要換掉這個技能嗎？", "它不是 Speclink Herd 加入的，整個會換成 Speclink Herd 帶的，之後也會自動更新。換過之後可以還原一次。", "lead_skill_put"],
  ])("%s內容改過的（app 加入的：%s）：先說明會失去什麼，確認後才做", async (action, isOurs, title, text, command) => {
    const { app } = await openPage(leadSkillStatus({ state: "changed", isOurs }));
    await userEvent.click(inside(await item(), action));
    const ask = await dialog(title);
    expect(within(ask).getByText(text)).toBeTruthy();
    expect(app.calls(command)).toEqual([]);
    await userEvent.click(inside(ask, "取消"));
    await noDialog();
    expect(app.calls(command)).toEqual([]);
    await userEvent.click(inside(await item(), action));
    await userEvent.click(inside(await dialog(title), action));
    await waitFor(() => expect(app.calls(command)).toEqual([action === "移除" ? { removeChanged: true } : { replaceChanged: true }]));
  });

  it("打開這一頁之後才改了技能：按「移除」時以現在的內容決定，先問", async () => {
    const { app, skill } = await openPage(leadSkillStatus());
    await item();
    skill.status = leadSkillStatus({ state: "changed" });
    await userEvent.click(inside(await item(), "移除"));
    await dialog("要移除你改過的技能嗎？");
    expect(app.calls("lead_skill_remove")).toEqual([]);
  });

  it("換成新的：app 加入、沒有改過的舊版直接換", async () => {
    const { app } = await openPage(leadSkillStatus({ state: "outdated" }));
    await userEvent.click(inside(await item(), "換成新的"));
    await waitFor(async () => expect(await actions()).toEqual(["移除"]));
    expect(app.calls("lead_skill_put")).toEqual([{ replaceChanged: false }]);
  });

  it("看差異：每個有改變的檔案一段", async () => {
    const { app } = await openPage(leadSkillStatus({ state: "changed" }));
    await userEvent.click(inside(await item(), "看差異"));
    const shown = await dialog("統籌用的技能的差異");
    expect(await within(shown).findByRole("heading", { name: "messages/merge.md" })).toBeTruthy();
    expect(within(shown).getAllByRole("listitem").map((one) => one.textContent)).toEqual([
      "沒有變的一行",
      "移除：舊的一行",
      "新增：新的一行",
      "新增：多出來的一行",
    ]);
    await app.expectAccessible();
  });

  it("還原失敗：說明原因，狀態不變", async () => {
    const { app, skill } = await openPage(leadSkillStatus({ canRestore: true }));
    skill.failure = "leadSkill.changedNow";
    await userEvent.click(inside(await item(), "還原"));
    expect(await screen.findByText("技能的內容剛剛被改過，沒有更動它。請再看一次。")).toBeTruthy();
    expect(app.calls("lead_skill_restore")).toHaveLength(1);
    expect(await actions()).toContain("還原");
  });

  it("搜尋設定找得到它，不論有沒有裝 Claude Code", async () => {
    const app = openApp(herdState(), { list_agents: () => agentList({ claude: { installed: false } }), lead_skill_status: () => null });
    await press("設定");
    await waitFor(() => expect(app.calls("lead_skill_status")).toHaveLength(1));
    await userEvent.type(screen.getByRole("textbox", { name: "搜尋設定" }), "統籌");
    expect(screen.getByRole("button", { name: "Herdr 用法" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "一般" })).toBeNull();
  });
});

describe("自動更新的通知", () => {
  it("寫出更新了哪裡，可以看差異與還原；還原之後狀態跟著變", async () => {
    const skill = backend(leadSkillStatus({ canRestore: true }));
    const app = openApp(herdState(), skill.commands);
    await waitFor(() => expect(app.calls("lead_skill_status")).toHaveLength(1));
    await act(() => emit("lead-skill-updated", PATH));
    expect(await screen.findByText("已更新統籌用的技能")).toBeTruthy();
    expect(screen.getByText(PATH)).toBeTruthy();
    await press("看差異");
    await userEvent.click(inside(await dialog("統籌用的技能的差異"), "關閉"));
    await noDialog();
    await press("還原");
    expect(await screen.findByText("已還原")).toBeTruthy();
    expect(app.calls("lead_skill_restore")).toHaveLength(1);
    await waitFor(() => expect(app.calls("lead_skill_status")).toHaveLength(2));
  });

  it("還原失敗：說明原因與怎麼做，還可以再按", async () => {
    const skill = backend(leadSkillStatus({ canRestore: true }));
    const app = openApp(herdState(), skill.commands);
    await waitFor(() => expect(app.calls("lead_skill_status")).toHaveLength(1));
    skill.state.failure = "Permission denied (os error 13)";
    await act(() => emit("lead-skill-updated", PATH));
    await press("還原");
    expect(await screen.findByText("Permission denied (os error 13)。檢查檔案的權限與磁碟空間後再試。")).toBeTruthy();
    expect(screen.queryByText("已還原")).toBeNull();
    expect(screen.getByRole<HTMLButtonElement>("button", { name: "還原" }).disabled).toBe(false);
  });

  it("先聽事件再讀狀態：讀的時候才送出的也收得到", async () => {
    const skill = backend(leadSkillStatus({ canRestore: true }));
    const status = () => {
      void emit("lead-skill-updated", PATH);
      return skill.state.status;
    };
    openApp(herdState(), { ...skill.commands, lead_skill_status: status });
    expect(await screen.findByText("已更新統籌用的技能")).toBeTruthy();
    cleanup();
  });
});
