// Herdr 面板的規則接到看板的資料之後，算出來的開工、下一步與對象。規則本身的測試在 scripts/herdr/panel-model.test.mjs；
// 這裡釘住資料怎麼轉，以及 Speclink Herd 和面板不同的地方。
import type { ChangeItem } from "@speclink/ui";
import { describe, expect, it } from "vitest";

import type { AgentList } from "../agents";
import type { Board } from "../board";
import type { Row } from "../herdState";
import { workRules, type Action, type StepWork } from "../panelRules";
import { agentList, board, project, row, work } from "./openApp";
import { change, coded, COPY, ready, ROOT, stamped, started, talk } from "./openBoard";

interface Given {
  rows?: Row[];
  list?: AgentList | null;
  coming?: StepWork[];
  worktree?: boolean;
  extra?: Partial<Board>;
}

/** acme-web 這時的規則；沒有指定時專案開著 worktree 流程。 */
const rules = (changes: ChangeItem[], { rows = [], list = agentList(), coming = [], worktree = true, extra }: Given = {}) =>
  workRules(board(changes, { worktree, ...extra }), project("acme-web", rows), list, coming);

const applying = (name: string) => work({ change: name, skill: "speclink-apply" });
const idle = (extra: Partial<Row> = {}) => row({ state: "idle", ...extra });

/** 卡片上建議的那一顆：技能與怎麼送。 */
const next = (item: ChangeItem, given?: Given) => rules([item], given).steps(item).next;
const others = (item: ChangeItem, given?: Given) => rules([item], given).steps(item).others.map(({ skill }) => skill);

describe("能不能開工", () => {
  const choices = (item: ChangeItem, given?: Given) => rules([item], given).start(item);

  it("還沒開始、專案開著 worktree 流程：可以選 worktree 或主資料夾，都開新的 agent", () => {
    expect(choices(change("bulk-export"))).toEqual([
      {
        where: "worktree",
        plan: {
          kind: "new",
          agent: "claude",
          text: "/speclink-apply-with-worktree bulk-export",
          folder: ROOT,
          work: { change: "bulk-export", skill: "apply-with-worktree" },
        },
      },
      {
        where: "main",
        plan: {
          kind: "new",
          agent: "claude",
          text: "/speclink-apply bulk-export",
          folder: ROOT,
          work: { change: "bulk-export", skill: "apply" },
        },
      },
    ]);
  });

  it("沒有開 worktree 流程：只能在主資料夾", () => {
    const found = choices(change("bulk-export"), { worktree: false });
    expect(found?.map(({ where }) => where)).toEqual(["main"]);
  });

  it("已經有 worktree：從主資料夾接續它，不必選", () => {
    const found = choices(started("bulk-export", 5, { codeRemaining: 3, worktree: COPY }));
    expect(found).toEqual([
      { where: "worktree", plan: expect.objectContaining({ kind: "new", folder: ROOT, text: "/speclink-apply-with-worktree bulk-export" }) },
    ]);
  });

  it.each<[string, ChangeItem, Given]>([
    ["前面的變更還沒封存", change("bulk-export", { wave: 2, blockedBy: ["add-export-queue"] }), {}],
    ["程式任務都做完了", started("bulk-export", 7, coded), {}],
    ["討論重新定案，文件還沒更新", change("bulk-export", { restaleFrom: ["export-format"] }), {}],
    ["已經有 agent 在做", change("bulk-export"), { rows: [idle({ work: applying("bulk-export") })] }],
    ["正在開", change("bulk-export"), { coming: [{ change: "bulk-export", skill: "apply" }] }],
    ["排不出順序", change("bulk-export", { wave: undefined, blockedBy: undefined }), {}],
  ])("%s：不能開工", (_, item, given) => {
    expect(choices(item, given)).toBeNull();
  });

  it("已經有 worktree、後來關掉 worktree 流程：不能按，寫出原因", () => {
    const found = choices(started("bulk-export", 5, { codeRemaining: 3, worktree: COPY }), { worktree: false });
    expect(found).toEqual([{ where: "worktree", plan: { kind: "none", reason: { key: "這個專案沒開 worktree 流程" } } }]);
  });

  it("寫完提案停下來的 agent 不算在做", () => {
    const wrote = idle({ work: work({ change: "bulk-export", skill: "speclink-propose" }) });
    expect(choices(change("bulk-export"), { rows: [wrote] })).toHaveLength(2);
  });

  it("主資料夾有變更還沒做完：寫出是哪一個；做完之後就可以", () => {
    const mine = change("add-export-queue");
    const rows = [row({ work: applying("improve-search-ranking") })];
    const main = (other: ChangeItem) => rules([mine, other], { rows }).start(mine)?.find(({ where }) => where === "main")?.plan;
    expect(main(started("improve-search-ranking"))).toEqual({
      kind: "none",
      reason: { key: "work.occupied", name: "improve-search-ranking" },
    });
    expect(main(started("improve-search-ranking", 8, ready))?.kind).toBe("new");
  });

  it("在 worktree 裡實作的 agent 不擋主資料夾", () => {
    const mine = change("add-export-queue");
    const inside = started("bulk-export", 3, { codeRemaining: 5, worktree: COPY });
    const main = (folder: string) =>
      rules([mine, inside], { rows: [row({ folder, work: applying("bulk-export") })] }).start(mine)?.find(({ where }) => where === "main")?.plan;
    expect(main(COPY.path)?.kind).toBe("new");
    expect(main(ROOT)?.kind).toBe("none");
  });
});

describe("正在開、左欄還看不到 agent 的", () => {
  const items = [change("bulk-export"), change("add-sso-login")];
  const main = (coming: StepWork[]) => rules(items, { coming }).start(items[1])?.find(({ where }) => where === "main")?.plan;

  it("要在主資料夾實作：別的變更不能再用主資料夾", () => {
    expect(main([{ change: "bulk-export", skill: "apply" }])).toEqual({
      kind: "none",
      reason: { key: "work.occupied", name: "bulk-export" },
    });
  });

  it("用 worktree 的，或不是要實作的：不擋", () => {
    expect(main([{ change: "bulk-export", skill: "apply-with-worktree" }])?.kind).toBe("new");
    expect(main([{ change: "bulk-export", skill: "quality" }])?.kind).toBe("new");
    expect(main([{ discussion: "bulk-export", skill: "propose" }])?.kind).toBe("new");
  });
});

describe("會開哪一種 agent", () => {
  const opens = (list: AgentList | null) => {
    const [first] = rules([change("bulk-export")], { list }).start(change("bulk-export"))!;
    return first.plan.kind === "new" ? first.plan.agent : first.plan;
  };

  it.each<[string, AgentList, string]>([
    ["預設的", agentList({}, { default: "codex" }), "codex"],
    ["預設的沒有 Speclink 技能：第一個有的", agentList({}, { default: "antigravity" }), "claude"],
    ["預設的是自己加的：第一個有的", agentList({}, { default: "custom-1" }), "claude"],
    ["隱藏與沒有安裝的不選", agentList({ claude: { hidden: true }, codex: { installed: false } }, { default: "antigravity" }), "pi"],
  ])("%s", (_, list, expected) => {
    expect(opens(list)).toBe(expected);
  });

  it("各種 agent 的指令寫法不同", () => {
    const text = (id: "codex" | "pi") => {
      const plan = rules([change("a")], { list: agentList({}, { default: id }) }).start(change("a"))![0].plan;
      return plan.kind === "new" && plan.text;
    };
    expect([text("codex"), text("pi")]).toEqual(["$speclink-apply-with-worktree a", "/skill:speclink-apply-with-worktree a"]);
  });

  it("一個都沒有，或還不知道裝了哪些：說明原因", () => {
    const none = agentList({ claude: { installed: false }, codex: { hidden: true }, pi: { installed: false } });
    expect(opens(none)).toEqual({ kind: "none", reason: { key: "找不到有 speclink 技能的 agent" } });
    expect(opens(null)).toEqual({ kind: "none", reason: { key: "還在確認可用的 agent" } });
  });
});

describe("整批開工", () => {
  const batch = (changes: ChangeItem[], given?: Given) => rules(changes, given).batch().map((plan) => plan.work.change);
  const [queue, storage] = [change("add-export-queue"), change("add-export-storage")];
  const page = change("add-export-page", { wave: 2, blockedBy: ["add-export-queue", "add-export-storage"] });

  it("只有最前面那一波能開工的，一律用 worktree", () => {
    expect(batch([page, queue, storage])).toEqual(["add-export-queue", "add-export-storage"]);
    expect(rules([queue, storage]).batch().map(({ work: { skill } }) => skill)).toEqual(Array(2).fill("apply-with-worktree"));
    expect(batch([queue, storage, change("later", { wave: 2 })])).toHaveLength(2);
  });

  it("資料讀不出來、沒有順序的變更不影響其他的", () => {
    const broken = change("add-team-invites", { wave: undefined, blockedBy: undefined, stage: undefined });
    expect(batch([change("add-export-queue"), broken, change("add-export-storage")])).toEqual(["add-export-queue", "add-export-storage"]);
  });

  it("只有一個能開，或沒有開 worktree 流程：沒有", () => {
    expect(batch([queue, page])).toEqual([]);
    expect(batch([queue, storage], { rows: [row({ work: applying("add-export-queue") })] })).toEqual([]);
    expect(batch([queue, storage], { worktree: false })).toEqual([]);
  });
});

describe("建議的下一步", () => {
  const mine = (extra: Partial<Row> = {}) => idle({ work: applying("bulk-export"), ...extra });

  it.each<[string, ChangeItem, string]>([
    ["討論重新定案", started("bulk-export", 7, { ...coded, restaleFrom: ["export-format"] }), "ingest"],
    ["還有程式任務", started("bulk-export", 3, { codeRemaining: 5 }), "apply"],
    ["有 worktree，程式任務都做完", started("bulk-export", 7, { ...coded, worktree: COPY }), "worktree-merge"],
    ["有 worktree，任務都做完", started("bulk-export", 8, { ...ready, worktree: COPY }), "worktree-merge"],
    ["沒有 worktree，只剩手動任務", started("bulk-export", 7, coded), "quality"],
    ["沒有 worktree，任務都做完，沒有章", started("bulk-export", 8, ready), "quality"],
    ["兩個章都有效，只剩手動任務", started("bulk-export", 7, { ...coded, ...stamped }), "apply"],
    ["兩個章都有效，任務都做完", started("bulk-export", 8, { ...ready, ...stamped }), "archive+commit"],
  ])("%s", (_, item, skill) => {
    expect(next(item, { rows: [mine()] })).toMatchObject({ skill, plan: { kind: "send", address: "t17p" } });
  });

  it.each<[string, Partial<ChangeItem>]>([
    ["沒有審查", { reviewStatus: "none", verifyStatus: "verified" }],
    ["審查還開著", { reviewStatus: "inReview", verifyStatus: "verified" }],
    ["審查過期", { reviewStatus: "reviewedStale", verifyStatus: "verified" }],
    ["沒有驗證", { reviewStatus: "reviewed", verifyStatus: "none" }],
    ["驗證還開著", { reviewStatus: "reviewed", verifyStatus: "inVerify" }],
    ["驗證過期", { reviewStatus: "reviewed", verifyStatus: "verifiedStale" }],
  ])("%s：還不能封存", (_, stations) => {
    expect(next(started("bulk-export", 8, { ...ready, ...stations }))?.skill).toBe("quality");
  });

  it("封存並提交是一行指令，標籤記下變更", () => {
    expect(next(started("bulk-export", 8, { ...ready, ...stamped }), { rows: [mine()] })?.plan).toEqual({
      kind: "send",
      address: "t17p",
      text: "/speclink-archive + /speclink-commit bulk-export",
      work: { change: "bulk-export", skill: "archive+commit" },
    });
  });

  it("agent 不在 worktree 裡時，接著做改成接續 worktree 的那一種", () => {
    const item = started("bulk-export", 3, { codeRemaining: 5, worktree: COPY });
    expect(next(item, { rows: [mine()] })).toMatchObject({ skill: "apply-with-worktree" });
    expect(next(item, { rows: [mine({ folder: COPY.path })] })).toMatchObject({ skill: "apply" });
  });

  it("排不出順序：不建議接著做，選單裡的實作停用並寫出原因", () => {
    const item = started("bulk-export", 3, { wave: undefined, blockedBy: undefined });
    const steps = rules([item], { rows: [idle({ work: applying("bulk-export") })] }).steps(item);
    expect(steps.next).toBeNull();
    const implement = steps.others.filter(({ skill }) => skill.startsWith("apply"));
    expect(implement.length).toBeGreaterThan(0);
    for (const { plan } of implement) expect(plan).toEqual({ kind: "none", reason: { key: "work.noOrder" } });
    expect(steps.others.find(({ skill }) => skill === "analyze")?.plan.kind).toBe("send");
  });

  it("被前面的變更擋住時沒有建議", () => {
    expect(next(change("bulk-export", { wave: 2, blockedBy: ["add-export-queue"] }))).toBeNull();
  });
});

describe("送給誰", () => {
  const item = started("bulk-export", 8, ready);
  const fresh = {
    kind: "new",
    agent: "claude",
    folder: ROOT,
    text: "/speclink-quality bulk-export",
    work: { change: "bulk-export", skill: "quality" },
  };

  it.each<[string, Partial<Row>]>([
    ["閒置、沒有標籤", {}],
    ["做完了、沒有標籤", { state: "done" }],
    ["標記了別的變更", { work: applying("cleanup-api-errors") }],
    ["標記了討論", { work: work({ discussion: "export-format", skill: "speclink-discuss" }) }],
  ])("%s的 agent 不會收到：開新的", (_, extra) => {
    expect(next(item, { rows: [idle(extra)] })?.plan).toEqual(fresh);
  });

  it("沒有「目前分頁」：一整排閒置的 agent，每一種動作都不會送給它們", () => {
    const rows = ["t1", "t2", "t3"].map((address) => idle({ address }));
    const rule = rules([item, change("add-invites")], {
      rows,
      extra: { discussions: { active: [talk("export-format")], archived: [] } },
    });
    const cards = [item, change("add-invites")];
    const steps = [...cards.map(rule.steps), rule.discussion(talk("export-format"))];
    const plans = [
      ...steps.flatMap(({ next, others }) => (next ? [next, ...others] : others)),
      ...cards.flatMap((one) => rule.start(one) ?? []),
      { plan: rule.discuss() },
    ];
    expect(plans.length).toBeGreaterThan(10);
    for (const { plan } of plans) expect(plan.kind).toBe("new");
  });

  it("好幾個在做：送給閒著的", () => {
    const rows = [row({ work: applying("bulk-export") }), idle({ address: "t19a", work: applying("bulk-export") })];
    expect(next(item, { rows })?.plan).toMatchObject({ kind: "send", address: "t19a" });
  });

  it("在工作或在等使用者：不能送，也不開新的", () => {
    for (const state of ["working", "blocked", "error", null] as const) {
      const plan = next(item, { rows: [row({ state, work: applying("bulk-export") })] })?.plan;
      expect(plan, String(state)).toMatchObject({ kind: "busy", address: "t17p" });
    }
  });

  it("在做的是沒有技能的 agent，正在忙：也不開新的", () => {
    const other = (state: Row["state"]) => ({ rows: [row({ agent: "antigravity", state, work: applying("bulk-export") })] });
    expect(next(item, other("working"))?.plan).toMatchObject({ kind: "busy", address: "t17p" });
    expect(next(item, other("idle"))?.plan).toEqual(fresh);
  });

  it("在 worktree 裡工作時標記了別的變更：不再算原本的", () => {
    const inside = started("bulk-export", 3, { codeRemaining: 5, worktree: COPY });
    const moved = idle({ folder: COPY.path, work: applying("add-invites") });
    const rule = rules([inside, change("add-invites")], { rows: [moved] });
    expect(rule.start(inside)).toHaveLength(1);
    expect(rule.start(change("add-invites"))).toBeNull();
  });
});

describe("其他技能", () => {
  it("只列這個階段能用的，不重複建議的那一顆", () => {
    expect(others(started("bulk-export", 8, ready))).toEqual(["review", "verify", "archive", "archive+commit", "ingest", "drift", "commit"]);
    expect(others(started("bulk-export", 8, { ...ready, worktree: COPY }))).not.toContain("archive");
  });

  it("可以開工時不再列實作", () => {
    expect(others(change("bulk-export"))).toEqual(["analyze", "ingest", "drift", "commit"]);
  });

  it("被擋住：實作不能按，寫出在等哪些；檢查文件可以", () => {
    const item = change("add-export-page", { wave: 2, blockedBy: ["add-export-queue", "add-export-storage"] });
    const found = Object.fromEntries(rules([item]).steps(item).others.map(({ skill, plan }) => [skill, plan]));
    expect(found.apply).toEqual({
      kind: "none",
      reason: { key: "work.waitsFor", name: "add-export-queue、add-export-storage" },
    });
    expect(found.analyze.kind).toBe("new");
  });

  it("檢查文件只有 Claude Code 能用", () => {
    expect(others(change("bulk-export"), { list: agentList({}, { default: "codex" }) })).not.toContain("analyze");
  });
});

describe("討論", () => {
  const cut = { discussion: "export-format", cut: "2", title: "", changes: [], unpromoted: ["add-export-page"] };
  const of = (extra: Parameters<typeof talk>[1], given: Given = {}): Action | null => {
    const item = talk("export-format", extra);
    return rules([], given).discussion(item).next;
  };

  it("還在談的繼續討論；定案的寫提案", () => {
    expect(of({})).toMatchObject({ skill: "discuss", plan: { kind: "new", text: "/speclink-discuss export-format" } });
    expect(of({ status: "concluded" })).toEqual({
      skill: "propose",
      plan: {
        kind: "new",
        agent: "claude",
        folder: ROOT,
        text: "/speclink-propose --from-discussion export-format",
        work: { discussion: "export-format", skill: "propose" },
      },
    });
  });

  it("已經轉出、還有刀沒轉出：寫提案；都轉出了就沒有", () => {
    expect(of({ status: "promoted" }, { extra: { unpromotedCuts: [cut] } })?.skill).toBe("propose");
    expect(of({ status: "promoted" })).toBeNull();
  });

  it("送給標記了這場討論的 agent；它在忙時不能送", () => {
    const talking = work({ discussion: "export-format", skill: "speclink-discuss" });
    expect(of({ status: "concluded" }, { rows: [idle({ address: "t20b", work: talking })] })?.plan).toMatchObject({
      kind: "send",
      address: "t20b",
    });
    expect(of({ status: "concluded" }, { rows: [row({ work: talking })] })?.plan.kind).toBe("busy");
  });

  it("只寫一刀：指令帶上那一刀還沒轉出的變更名稱，有好幾個時全部列上", () => {
    const two = { ...cut, unpromoted: ["add-export-page", "add-export-history"] };
    const command = "/speclink-propose --from-discussion export-format add-export-page";
    const wrote = { discussion: "export-format", skill: "propose" };
    expect(rules([]).cut(cut)).toEqual({ kind: "new", agent: "claude", folder: ROOT, text: command, work: wrote });
    expect(rules([]).cut(two)).toMatchObject({ text: `${command} add-export-history` });
    const talked = idle({ address: "t20b", work: work({ discussion: "export-format", skill: "speclink-discuss" }) });
    expect(rules([], { rows: [talked] }).cut(cut)).toEqual({ kind: "send", address: "t20b", text: command, work: wrote });
    expect(rules([], { rows: [{ ...talked, state: "working" }] }).cut(cut)).toEqual({ kind: "busy", address: "t20b", text: command });
  });

  it.each(["add-\u001b[201~x", "add\u009bx", "--last"])("名稱是結論裡的自由文字；不能打進終端機的不送：%j", (name) => {
    const plan = rules([]).cut({ ...cut, unpromoted: ["add-export-page", name] });
    expect(plan).toEqual({ kind: "none", reason: { key: "work.badCutName" } });
  });

  it("正在寫這場討論的提案的：工作中或在等使用者，停下來的、在討論的與別場的不算", () => {
    const writing = (extra: Partial<Row> = {}) =>
      row({ address: "t20b", work: work({ discussion: "export-format", skill: "speclink-propose" }), ...extra });
    const writer = (...rows: Row[]) => rules([], { rows }).writer("export-format")?.address ?? null;
    expect(writer(writing())).toBe("t20b");
    expect(writer(writing({ state: "blocked" }))).toBe("t20b");
    expect(writer(row({ work: work({ discussion: "export-format", skill: "speclink-discuss" }) }), writing())).toBe("t20b");
    for (const state of ["idle", "done", "error", null] as const) expect(writer(writing({ state })), String(state)).toBeNull();
    expect(writer(writing({ work: work({ discussion: "export-format", skill: "speclink-discuss" }) }))).toBeNull();
    expect(writer(writing({ work: work({ discussion: "other", skill: "speclink-propose" }) }))).toBeNull();
  });

  it("開始新的討論：開新的 agent，只帶技能的標籤", () => {
    expect(rules([]).discuss()).toEqual({
      kind: "new",
      agent: "claude",
      folder: ROOT,
      text: "/speclink-discuss",
      work: { skill: "discuss" },
    });
  });
});
