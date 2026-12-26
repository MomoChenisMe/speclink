// Herdr 面板的規則接到看板的資料之後，算出來的開工、下一步與對象。規則本身的測試在 scripts/herdr/panel-model.test.mjs；
// 這裡釘住資料怎麼轉，以及 Speclink Herd 和面板不同的地方。
import type { ChangeItem } from "@speclink/ui";
import { afterEach, describe, expect, it, vi } from "vitest";

import engineTools from "../../../../crates/engine/speclink-core/src/workspace/skills.rs?raw";
import skillFolders from "../../core/src/skills.rs?raw";
import { skillFolders as panelFolders } from "../../../../integrations/herdr/mods/speclink/model.js";
import type { AgentList } from "../agents";
import type { Board } from "../board";
import type { AgentId, Row } from "../herdState";
import { APP_MESSAGES } from "../i18n/messages";
import {
  cannotGive,
  changeAgents,
  discussionAgents,
  mySkillGroups,
  mySkills,
  mySkillText,
  offersStep,
  SKILL_GROUPS,
  waysOf,
  workRules,
  type Action,
  type FoundSkill,
  type Plan,
  type Recipient,
  type Steps,
  type StepWork,
} from "../panelRules";
import { agentList, board, project, row, work } from "./openApp";
import { change, coded, COPY, ready, ROOT, stamped, started, talk } from "./openBoard";

interface Given {
  rows?: Row[];
  list?: AgentList | null;
  coming?: StepWork[];
  worktree?: boolean;
  extra?: Partial<Board>;
  /** 右欄左邊的 agent。 */
  beside?: Row;
}

/** acme-web 這時的規則；沒有指定時專案開著 worktree 流程。 */
const rules = (changes: ChangeItem[], { rows = [], list = agentList(), coming = [], worktree = true, extra, beside }: Given = {}) =>
  workRules(board(changes, { worktree, ...extra }), project("acme-web", rows), list, coming, beside);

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

describe("要不要下一步那一列", () => {
  const item = started("bulk-export", 7, coded);
  const doing = (state: Row["state"]) => idle({ state, work: applying("bulk-export") });
  const offers = (rows: Row[], isPending = false) => offersStep(rules([item], { rows }).steps(item), rows, isPending);

  it("沒有 agent、有下一步可按，或出錯與看不出在做什麼時要；在忙或在等使用者時不要", () => {
    expect(offers([])).toBe(true);
    for (const state of ["idle", "done", "error", null] as const) expect(offers([doing(state)]), `${state}`).toBe(true);
    for (const state of ["working", "blocked"] as const) expect(offers([doing(state)]), state).toBe(false);
  });

  it("正在開工或排著等開工：agent 在忙也要", () => {
    expect(offers([doing("working")], true)).toBe(true);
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

  it("好幾個都可以收時，送給最早開的，不是左欄最上面的", () => {
    // t5 是 t1 開的，左欄上排在 t3 前面，但比 t3 晚開。
    const listed = (state: Row["state"], extra: Row["work"]) => [
      row({ address: "t1", created: 1, state }),
      row({ address: "t5", created: 5, depth: 1, state, work: extra }),
      row({ address: "t3", created: 3, state, work: extra }),
    ];
    const doing = applying("bulk-export");
    expect(next(item, { rows: listed("idle", doing) })?.plan).toMatchObject({ kind: "send", address: "t3" });
    expect(next(item, { rows: listed("working", doing) })?.plan).toMatchObject({ kind: "busy", address: "t3" });
    expect(rules([item], { rows: listed("idle", doing) }).fix(item, "fix:tsk_1")).toMatchObject({ kind: "send", address: "t3" });
    const talking = listed("idle", work({ discussion: "export-format" }));
    expect(rules([item], { rows: talking }).discussion(talk("export-format")).next?.plan).toMatchObject({ kind: "send", address: "t3" });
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

it("好幾個在做同一件事時依開啟的先後，不是左欄由上到下", () => {
  // t3 是 t1 開的，左欄上排在 t2 前面，但比 t2 晚開。
  const listed = (extra: Row["work"]) => [
    row({ address: "t1", created: 1, work: extra }),
    row({ address: "t3", created: 3, depth: 1, work: extra }),
    row({ address: "t2", created: 2, work: extra }),
  ];
  const order = (rows: Row[]) => rows.map(({ address }) => address);
  expect(order(changeAgents(change("bulk-export"), listed(applying("bulk-export"))))).toEqual(["t1", "t2", "t3"]);
  expect(order(discussionAgents({ slug: "export-plan" }, listed(work({ discussion: "export-plan" }))))).toEqual(["t1", "t2", "t3"]);
});

describe("代測手動任務的 agent", () => {
  /** 在 worktree 裡代測的。它可能照使用者的規則，自己標記了變更。 */
  const testing = (extra: Partial<Row["work"]> = {}) =>
    idle({ address: "t22d", folder: COPY.path, work: work({ check: "test:tsk_1", ...extra }) });
  const copied = started("bulk-export", 7, { ...coded, worktree: COPY });

  it.each([
    ["沒有標記變更", testing()],
    ["自己標記了變更", testing({ change: "bulk-export", skill: "speclink-apply" })],
    ["那一項已經有結果", testing({ check: "test:" })],
  ])("不算在做這個變更，下一步不送給它：%s", (_, one) => {
    expect(changeAgents(copied, [one])).toEqual([]);
    expect(next(copied, { rows: [one] })!.plan).toMatchObject({ kind: "new" });
    expect(next(copied, { rows: [one, idle({ work: applying("bulk-export") })] })!.plan).toMatchObject({ kind: "send", address: "t17p" });
  });

  it("在處理問題的仍然算", () => {
    const fixing = idle({ work: work({ change: "bulk-export", check: "fix:tsk_1" }) });
    expect(changeAgents(copied, [fixing])).toEqual([fixing]);
  });

  it("不占用主資料夾，正在開的也一樣", () => {
    const given = { worktree: false, rows: [testing({ change: "add-sso-login", skill: "speclink-apply" })] };
    const coming: StepWork[] = [{ change: "bulk-export", check: "test:tsk_1" }];
    expect(rules([change("bulk-export")], { ...given, coming }).start(change("bulk-export"))).toMatchObject([{ plan: { kind: "new" } }]);
  });
});

describe("請誰代測", () => {
  const test = (item: ChangeItem, given?: Given) => rules([item], given).test(item, "test:tsk_1");
  const tested = started("bulk-export", 7, coded);

  it("一律開新的，用預設的 agent；有 worktree 時在 worktree 裡", () => {
    const work = { change: "bulk-export", check: "test:tsk_1" };
    const rows = [idle({ work: applying("bulk-export") })];
    expect(test(tested, { rows })).toEqual({ kind: "new", agent: "claude", text: "", folder: ROOT, work });
    expect(test({ ...tested, worktree: COPY })).toMatchObject({ kind: "new", folder: COPY.path, work });
  });

  it("還不知道有哪些 agent 時是 null", () => {
    expect(test(tested, { list: null })).toBeNull();
  });
});

describe("手動驗收的問題交給誰", () => {
  const fix = (item: ChangeItem, given?: Given) => rules([item], given).fix(item, "fix:tsk_1");
  const tested = started("bulk-export", 7, coded);
  const given = { change: "bulk-export", check: "fix:tsk_1" };

  it("送給在做這個變更的，不改它的技能", () => {
    expect(fix(tested, { rows: [idle({ work: applying("bulk-export") }), idle({ address: "t21c" })] })).toMatchObject({
      kind: "send",
      address: "t17p",
      work: given,
    });
  });

  it("沒有在做的：開新的；有 worktree 時在 worktree 裡", () => {
    expect(fix(tested, { rows: [idle()] })).toMatchObject({ kind: "new", agent: "claude", folder: ROOT, work: given });
    expect(fix({ ...tested, worktree: COPY })).toMatchObject({ kind: "new", folder: COPY.path, work: given });
  });

  it.each([
    ["working", "work.busy"],
    ["blocked", "work.asking"],
    ["error", "work.stuck"],
    [null, "work.unclear"],
  ] as const)("在做的那一個現在不能收：寫出原因（%s）", (state, key) => {
    const rows = [row({ state, work: applying("bulk-export") })];
    expect(fix(tested, { rows })).toEqual({ kind: "none", reason: { key, name: "t17p" } });
  });

  it("正在開一個來做它：等它開好", () => {
    expect(fix(tested, { coming: [{ change: "bulk-export", check: "fix:tsk_2" }] })).toEqual({ kind: "none", reason: { key: "work.opening" } });
  });

  it("沒有可以開的 agent：寫出原因", () => {
    expect(fix(tested, { list: null })).toEqual({ kind: "none", reason: { key: "還在確認可用的 agent" } });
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

describe("技能跳窗的技能", () => {
  it("分成五組，順序和面板相同", () => {
    expect(SKILL_GROUPS.map(({ group }) => group)).toEqual(["規劃", "實作", "品質", "收尾", "專案"]);
    const quality = SKILL_GROUPS.find(({ group }) => group === "品質")!;
    expect(quality.skills.map(({ skill }) => skill)).toEqual(["quality"]);
  });

  it("每個技能都有中文名稱與一行說明，每個做法都有名稱", () => {
    const chinese = expect.stringMatching(/[\u4e00-\u9fff]/);
    const messages = APP_MESSAGES["zh-TW"];
    const all = SKILL_GROUPS.flatMap(({ skills }) => skills);
    expect(all.length).toBeGreaterThan(15);
    for (const { skill, about } of all) {
      expect(messages[`skill.speclink-${skill}`], skill).toEqual(chinese);
      expect(about, skill).toEqual(chinese);
      for (const way of waysOf(skill)) expect(messages[`picker.way.${way}`], way).toBeTruthy();
    }
  });

  it("同一件事的做法合成一項", () => {
    expect(waysOf("quality")).toEqual(["quality", "review", "verify"]);
    expect(waysOf("apply")).toEqual(["apply", "apply-with-worktree"]);
    expect(waysOf("archive")).toEqual(["archive", "archive+commit"]);
    expect(waysOf("lookup")).toEqual([]);
  });
});

const fresh = (agent: AgentId = "claude"): Recipient => ({ agent, row: null });
const existing = (extra: Partial<Row> = {}): Recipient => {
  const one = idle({ address: "t21c", ...extra });
  return { agent: one.agent as AgentId, row: one };
};

describe("技能跳窗搭配的對象", () => {
  const targets = (skill: string, changes: ChangeItem[], given: Given = {}, to = fresh()) =>
    rules(changes, given).targets(skill, to).map(({ name, reason }) => [name, reason]);

  it("能用的在前面，不能用的在後面並寫出原因", () => {
    const left = started("improve-search-ranking", 5, { codeRemaining: 3 });
    expect(targets("quality", [change("add-invites"), left, started("bulk-export", 8, ready)])).toEqual([
      ["bulk-export", null],
      ["improve-search-ranking", { key: "還有 3 個程式任務沒做完" }],
      ["add-invites", { key: "picker.notStarted" }],
    ]);
  });

  it.each<[string, string, ChangeItem, Given, unknown]>([
    ["還沒開始就要封存", "archive", change("a"), {}, { key: "picker.notStarted" }],
    ["還有任務就要封存", "archive", started("a", 5), {}, { key: "picker.tasksLeft", name: "3" }],
    ["有 worktree 就要封存", "archive", started("a", 8, { ...ready, worktree: COPY }), {}, { key: "picker.mergeFirst" }],
    ["沒有 worktree 就要合併", "worktree-merge", started("a", 8, ready), {}, { key: "picker.noWorktree" }],
    ["做完了還要實作", "apply", started("a", 8, ready), {}, { key: "picker.allDone" }],
    ["前面的還沒封存", "apply", change("a", { wave: 2, blockedBy: ["b"] }), {}, { key: "要等 b 落地" }],
    ["排不出順序", "apply", change("a", { wave: undefined, blockedBy: undefined }), {}, { key: "work.noOrder" }],
    ["沒有開 worktree 流程", "apply-with-worktree", change("a"), { worktree: false }, { key: "這個專案沒開 worktree 流程" }],
    ["有 agent 正在做", "analyze", change("a"), { rows: [row({ work: applying("a") })] }, { key: "已經有 agent 在做" }],
    ["正在開 agent 來做", "analyze", change("a"), { coming: [{ change: "a", skill: "apply" }] }, { key: "已經有 agent 在做" }],
  ])("%s：不能選，寫出原因", (_, skill, item, given, reason) => {
    expect(targets(skill, [item], given)).toEqual([["a", reason]]);
  });

  it("主資料夾有別的變更還沒做完：寫出是哪一個", () => {
    const rows = [idle({ work: applying("b") })];
    expect(targets("apply", [change("a"), started("b")], { rows })).toContainEqual(["a", { key: "work.occupied", name: "b" }]);
  });

  it("檢查文件交給 Codex：不能選", () => {
    expect(targets("analyze", [change("a")], {}, fresh("codex"))).toEqual([["a", { key: "picker.onlyClaude" }]]);
  });

  it("討論：還在談的可以繼續，定案的可以寫提案；沒有的不列", () => {
    const extra = { discussions: { active: [talk("open"), talk("done", { status: "concluded" })], archived: [] } };
    expect(targets("discuss", [change("a")], { extra })).toEqual([["open", null], ["done", null]]);
    expect(targets("propose", [change("a")], { extra })).toEqual([["done", null]]);
  });

  it.each<[string, Given, unknown]>([
    ["有 agent 正在談", { rows: [row({ work: work({ discussion: "open", skill: "speclink-discuss" }) })] }, { key: "已經有 agent 在做" }],
    ["正在開 agent 來談", { coming: [{ discussion: "open", skill: "discuss" }] }, { key: "已經有 agent 在做" }],
    ["談完停著", { rows: [idle({ work: work({ discussion: "open", skill: "speclink-discuss" }) })] }, null],
  ])("討論%s：和變更一樣，正在談的不能再開一個", (_, given, reason) => {
    const extra = { discussions: { active: [talk("open")], archived: [] } };
    expect(targets("discuss", [], { ...given, extra })).toEqual([["open", reason]]);
  });

  it("用在整個專案的技能沒有對象", () => {
    expect(targets("lookup", [change("a")])).toEqual([]);
  });

  describe("給目前的 agent", () => {
    it("它正在做的變更可以給它自己，但不能再開一個新的來做", () => {
      const rows = [row({ address: "t21c", work: applying("a") })];
      const own = existing({ state: "working", work: applying("a") });
      expect(targets("ingest", [started("a")], { rows }, own)).toEqual([["a", null]]);
      expect(targets("ingest", [started("a")], { rows })).toEqual([["a", { key: "已經有 agent 在做" }]]);
    });

    it.each<[string, Partial<Row>, Partial<ChangeItem>]>([
      ["在變更的 worktree 裡", { folder: COPY.path, inWorktree: true }, { worktree: COPY }],
      ["最後碰過那個變更", { work: work({ focus: "a" }) }, {}],
    ])("它正在工作、%s：也是它自己在做，不會被自己擋住", (_, extra, item) => {
      const own = { address: "t21c", state: "working", ...extra } as const;
      const changes = [started("a", 3, item)];
      expect(targets("ingest", changes, { rows: [row(own)] }, existing(own))).toEqual([["a", null]]);
      expect(targets("ingest", changes, { rows: [row(own)] })).toEqual([["a", { key: "已經有 agent 在做" }]]);
      // 別人也在做時，還是不行。
      const other = row({ address: "t22d", work: applying("a") });
      expect(targets("ingest", changes, { rows: [row(own), other] }, existing(own))).toEqual([["a", { key: "已經有 agent 在做" }]]);
    });

    it("它自己在主資料夾做到一半的，可以接著做；別人的不行", () => {
      const rows = [idle({ address: "t21c", work: applying("a") })];
      expect(targets("apply", [started("a"), change("b")], { rows }, existing({ work: applying("a") }))).toEqual([
        ["a", null],
        ["b", { key: "work.occupied", name: "a" }],
      ]);
    });

    it("變更在 worktree 裡，它在主資料夾：不能做要在 worktree 裡做的", () => {
      const inside = started("a", 8, { ...ready, worktree: COPY });
      expect(targets("review", [inside], {}, existing())).toEqual([["a", { key: "picker.elsewhere" }]]);
      expect(targets("review", [inside], {}, existing({ folder: COPY.path }))).toEqual([["a", null]]);
      // 它用 cd 進了 worktree，回報的仍是主資料夾。
      expect(targets("review", [inside], {}, existing({ work: applying("a") }))).toEqual([["a", null]]);
    });

    it("它在專案裡面的另一個 worktree：不能做要在主資料夾做的", () => {
      const elsewhere = { folder: `${ROOT}/.claude/worktrees/fix`, inWorktree: true };
      const own = { ...elsewhere, work: applying("a") };
      for (const extra of [elsewhere, own]) {
        expect(targets("archive", [started("a", 8, ready)], {}, existing(extra))).toEqual([["a", { key: "picker.elsewhere" }]]);
      }
      expect(targets("archive", [started("a", 8, ready)], {}, existing({ folder: `${ROOT}/src` }))).toEqual([["a", null]]);
    });

    it("它在 worktree 裡：不能做要在主資料夾做的合併", () => {
      const inside = started("a", 8, { ...ready, worktree: COPY });
      expect(targets("worktree-merge", [inside], {}, existing({ folder: COPY.path }))).toEqual([["a", { key: "picker.elsewhere" }]]);
      expect(targets("worktree-merge", [inside], {}, existing())).toEqual([["a", null]]);
    });
  });
});

it.each<[string, Partial<Row>, AgentId, unknown]>([
  ["閒著", {}, "claude", null],
  ["做完了", { state: "done" }, "claude", null],
  ["在做事", { state: "working" }, "claude", null],
  ["在等使用者", { state: "blocked" }, "claude", { key: "side.send.blocked", name: "t21c" }],
  ["種類和上面選的不同", {}, "codex", { key: "picker.otherKind", name: "t21c", agent: "claude", picked: "codex" }],
  ["在等使用者，種類也不同", { state: "blocked" }, "codex", { key: "side.send.blocked", name: "t21c" }],
  ["離開了專案的資料夾", { away: true }, "claude", { key: "picker.away", name: "t21c" }],
  ["離開了專案的資料夾，也在等使用者", { away: true, state: "blocked" }, "codex", { key: "picker.away", name: "t21c" }],
  ["不能用技能", { agent: "antigravity" }, "claude", { key: "picker.otherKind", name: "t21c", agent: "antigravity", picked: "claude" }],
])("目前的 agent %s：能不能放進它的輸入區", (_, extra, agent, reason) => {
  expect(cannotGive(idle({ address: "t21c", ...extra }), agent)).toEqual(reason);
});

describe("技能跳窗會送出的", () => {
  /** 勾了這些名稱之後，按下送出會做的事。 */
  const order = (skill: string, names: string[], changes: ChangeItem[], given: Given = {}, to = fresh(), note = "") => {
    const rule = rules(changes, given);
    return rule.order(skill, rule.targets(skill, to).filter(({ name }) => names.includes(name)), to, note);
  };
  const plan = (name: string, skill: string, extra: object = {}) => ({
    kind: "new",
    agent: "claude",
    text: `/speclink-${skill} ${name}`,
    folder: ROOT,
    work: { change: name, skill },
    ...extra,
  });
  const done = ["a", "b"].map((name) => started(name, 8, ready));

  it("一個變更：開一個新的", () => {
    expect(order("quality", ["a"], done)).toEqual({ kind: "open", plans: [plan("a", "quality")] });
  });

  it("兩個變更：各開一個，補的話每個都有", () => {
    expect(order("quality", ["a", "b"], done, {}, fresh(), "先看測試")).toEqual({
      kind: "open",
      plans: [
        plan("a", "quality", { text: "/speclink-quality a 先看測試" }),
        plan("b", "quality", { text: "/speclink-quality b 先看測試" }),
      ],
    });
  });

  it("放給目前的：用它的寫法", () => {
    expect(order("quality", ["a"], done, {}, existing({ agent: "codex" }))).toEqual({
      kind: "send",
      address: "t21c",
      text: "$speclink-quality a",
      work: { change: "a", skill: "quality" },
    });
  });

  it("不必搭配變更的：只有技能與補的話", () => {
    expect(order("lookup", [], [], {}, fresh(), "頻率限制怎麼算")).toEqual({
      kind: "open",
      plans: [{ kind: "new", agent: "claude", text: "/speclink-lookup 頻率限制怎麼算", folder: ROOT, work: { skill: "lookup" } }],
    });
  });

  it("討論：可以接續一場，也可以開新的", () => {
    const extra = { discussions: { active: [talk("export-format", { status: "concluded" })], archived: [] } };
    expect(order("propose", ["export-format"], [], { extra })).toMatchObject({
      plans: [{ text: "/speclink-propose --from-discussion export-format", work: { discussion: "export-format", skill: "propose" } }],
    });
    expect(order("discuss", [], [], { extra }, fresh(), "匯出要不要排隊")).toMatchObject({
      plans: [{ text: "/speclink-discuss 匯出要不要排隊", work: { skill: "discuss" } }],
    });
  });

  it("補的話裡的換行與控制字元換成空白", () => {
    const text = "一\n二\r\u001b[31m三\u0085四\u2028五";
    expect(order("lookup", [], [], {}, fresh(), text)).toMatchObject({ plans: [{ text: "/speclink-lookup 一 二  [31m三 四 五" }] });
  });

  it.each<[string, string, string[], ChangeItem[], Given, Recipient, object]>([
    ["還沒選變更", "quality", [], done, {}, fresh(), { reason: { key: "picker.chooseChange" } }],
    ["沒有能搭配的", "archive", [], [change("a")], {}, fresh(), { reason: { key: "picker.noneAvailable" } }],
    ["選的那一個不能做", "archive", ["a"], [started("a", 5)], {}, fresh(), { target: "a", reason: { key: "picker.tasksLeft", name: "3" } }],
    ["在主資料夾實作兩個", "apply", ["a", "b"], ["a", "b"].map((name) => change(name)), {}, fresh(), { reason: { key: "picker.oneApply" } }],
    ["兩個封存並提交", "archive+commit", ["a", "b"], done, {}, fresh(), { reason: { key: "picker.oneInMain" } }],
    ["兩個封存", "archive", ["a", "b"], done, {}, fresh(), { reason: { key: "picker.oneInMain" } }],
    ["兩個提交", "commit", ["a", "b"], done, {}, fresh(), { reason: { key: "picker.oneInMain" } }],
    ["兩個合併", "worktree-merge", ["a", "b"], done.map((one) => ({ ...one, worktree: COPY })), {}, fresh(), { reason: { key: "picker.oneInMain" } }],
    ["兩個放給同一個", "quality", ["a", "b"], done, {}, existing(), { reason: { key: "picker.oneForAgent" } }],
    ["兩個放給同一個，其中一個也不能做", "archive", ["a", "c"], [...done, started("c", 5)], {}, existing(), { reason: { key: "picker.oneForAgent" } }],
    [
      "它的資料夾不是變更所在的地方",
      "review",
      ["a"],
      [{ ...done[0], worktree: COPY }],
      {},
      existing(),
      { target: "a", reason: { key: "picker.elsewhere" } },
    ],
  ])("%s：不能送出，說明原因", (_, skill, names, changes, given, to, expected) => {
    expect(order(skill, names, changes, given, to)).toEqual({ kind: "none", ...expected });
  });

  it("兩個在各自的 worktree 裡提交：可以", () => {
    const copies = ["a", "b"].map((name) => started(name, 3, { worktree: { branch: name, path: `/work/copies/${name}` } }));
    expect(order("commit", ["a", "b"], copies)).toMatchObject({ kind: "open", plans: [{ folder: "/work/copies/a" }, { folder: "/work/copies/b" }] });
  });
});

describe("技能跳窗一開始選的技能", () => {
  const first = (item: ChangeItem) => rules([item]).suggested({ change: item.name });

  it("是建議的下一步；被擋住時是現在能做的第一個", () => {
    expect(first(change("a"))).toBe("apply");
    expect(first(started("a", 8, ready))).toBe("quality");
    expect(first(change("a", { wave: 2, blockedBy: ["b"] }))).toBe("analyze");
  });

  it("討論也一樣；已經不在的沒有", () => {
    const extra = { discussions: { active: [talk("x", { status: "concluded" })], archived: [] } };
    expect(rules([], { extra }).suggested({ discussion: "x" })).toBe("propose");
    expect(rules([]).suggested({ change: "gone" })).toBeNull();
    expect(rules([]).suggested({ discussion: "gone" })).toBeNull();
  });
});

describe("旁邊有一個還沒標記的 agent", () => {
  const LEAD = "herdr-speclink-lead";
  const leading = (extra: Parameters<typeof work>[0] = {}) => work({ skill: LEAD, ...extra });
  afterEach(() => void vi.useRealTimers());

  const t21c = (extra: Partial<Row> = {}) => idle({ address: "t21c", created: 5, ...extra });
  const t18k = (extra: Partial<Row> = {}) => idle({ address: "t18k", work: applying("add-export-queue"), ...extra });
  /** `one` 開在右欄的左邊，`others` 是同專案的其他 agent。 */
  const beside = (one: Row, others: Row[] = [], given: Given = {}): Given => ({ ...given, rows: [one, ...others], beside: one });
  /** 交給誰：編號、`new`，或不能做的原因。 */
  const goesTo = (plan: Plan) => {
    if (plan.kind === "send") return plan.address;
    return plan.kind === "none" ? plan.reason : plan.kind;
  };
  const starts = (item: ChangeItem, given: Given, more: ChangeItem[] = []) =>
    rules([item, ...more], given).start(item)?.map(({ where, plan }) => [where, goesTo(plan)]) ?? null;
  const step = ({ next, others: rest }: Steps, skill: string) => goesTo([next, ...rest].find((one) => one?.skill === skill)!.plan);

  const queue = change("add-export-queue");
  const bulk = started("bulk-export", 3, { worktree: COPY });
  const both = (to: string) => [["worktree", to], ["main", to]];

  // 規格 herd-start-work「把工作交給旁邊閒著的 agent」的對照表。
  it.each<[string, Row, string]>([
    ["閒置", t21c(), "t21c"],
    ["剛完成別的事，沒有標記", t21c({ state: "done" }), "t21c"],
    ["工作中", t21c({ state: "working" }), "new"],
    ["在等使用者", t21c({ state: "blocked", waiting: "question" }), "new"],
    ["出錯", t21c({ state: "error" }), "new"],
    ["自己加的 agent，沒有 Speclink 技能", t21c({ agent: "antigravity" }), "new"],
    ["一般終端機", t21c({ agent: "terminal" }), "new"],
    ["工作資料夾在 bulk-export 的 worktree 裡", t21c({ folder: COPY.path, inWorktree: true }), "new"],
    ["在專案裡面的另一個 worktree", t21c({ folder: `${ROOT}/.claude/worktrees/fix`, inWorktree: true }), "new"],
    ["最後碰過的是 bulk-export", t21c({ work: work({ focus: "bulk-export" }) }), "new"],
    ["正在代測一項手動任務", t21c({ work: work({ check: "test:tsk_1" }) }), "new"],
  ])("沒有人在做，它%s：交給 %s", (_, one, to) => {
    expect(starts(queue, beside(one), [bulk])).toEqual(both(to));
  });

  // 規格 herd-lead-agent「看板清單不把工作交給統籌者」。
  it.each<[string, Partial<Row>]>([
    ["閒置", {}],
    ["剛做完一輪", { state: "done" }],
    ["正在啟動", { state: null, created: Date.now() }],
    // 它統籌時會讀每個變更的檔案，也會進它們的 worktree。
    ["最後碰過的是 bulk-export", { work: leading({ focus: "bulk-export" }) }],
    ["在 bulk-export 的 worktree 裡", { folder: COPY.path, inWorktree: true }],
    ["標籤還留著 bulk-export", { work: leading({ change: "bulk-export" }) }],
  ])("它是統籌者，%s：不算在做任何變更；開工、「⋯」裡的技能與討論都開新的", (_, extra) => {
    const lead = t21c({ work: leading(), step: { kind: "skill", skill: LEAD }, ...extra });
    const given = beside(lead);
    expect(changeAgents(bulk, [lead])).toEqual([]);
    expect(starts(queue, given)).toEqual(both("new"));
    const { next, others: rest } = rules([bulk], given).steps(bulk);
    for (const action of [next, ...rest]) expect(action?.plan.kind).not.toBe("send");
    expect(step(rules([], given).discussion(talk("export-format")), "discuss")).toBe("new");
  });

  it("交給它的是它那一種寫法，並記下是哪個變更", () => {
    const [first] = rules([queue], beside(t21c({ agent: "codex" }))).start(queue)!;
    expect(first.plan).toEqual({
      kind: "send",
      address: "t21c",
      text: "$speclink-apply-with-worktree add-export-queue",
      work: { change: "add-export-queue", skill: "apply-with-worktree" },
      isUnmarked: true,
    });
  });

  it("t18k 在做：閒著時送給它，工作中時等它停下來，都不交給旁邊的", () => {
    const one = started("add-export-queue", 7, coded);
    expect(rules([one], beside(t21c(), [t18k()])).steps(one).next).toEqual({
      skill: "quality",
      plan: expect.objectContaining({ kind: "send", address: "t18k" }),
    });
    expect(rules([one], beside(t21c(), [t18k({ state: "working" })])).steps(one).next?.plan.kind).toBe("busy");
  });

  it("t18k 在那個變更的 worktree 裡，要合併：照舊開新的", () => {
    const one = started("bulk-export", 7, { ...coded, worktree: COPY });
    const inside = t18k({ folder: COPY.path, inWorktree: true, work: applying("bulk-export") });
    expect(step(rules([one], beside(t21c(), [inside])).steps(one), "worktree-merge")).toBe("new");
  });

  it("正在開別的 agent 來做它：不交給旁邊的", () => {
    const coming = [{ change: "add-export-queue", skill: "quality" }];
    const one = started("add-export-queue", 7, coded);
    expect(step(rules([one], beside(t21c(), [], { coming })).steps(one), "quality")).toBe("new");
    const talking = [{ discussion: "export-format", skill: "discuss" }];
    expect(step(rules([], beside(t21c(), [], { coming: talking })).discussion(talk("export-format")), "discuss")).toBe("new");
  });

  it("worktree 還沒合併、沒有人在做：合併交給它，要在 worktree 裡做的開新的", () => {
    const one = started("cleanup-api-errors", 7, { ...coded, worktree: COPY });
    const { steps } = rules([one], beside(t21c()));
    expect(step(steps(one), "worktree-merge")).toBe("t21c");
    expect(step(steps(one), "quality")).toBe("new");
  });

  it("已經有 worktree：不必選，由它從主資料夾接續", () => {
    const one = started("improve-search-ranking", 3, { worktree: COPY });
    const [only, ...rest] = rules([one], beside(t21c())).start(one)!;
    expect(rest).toEqual([]);
    expect(only).toEqual({
      where: "worktree",
      plan: expect.objectContaining({ kind: "send", address: "t21c", text: "/speclink-apply-with-worktree improve-search-ranking" }),
    });
  });

  it("主資料夾有變更還沒做完：仍然不能在主資料夾做，worktree 可以交給它", () => {
    const busy = row({ address: "t17p", work: applying("improve-search-ranking") });
    const others = started("improve-search-ranking");
    expect(starts(queue, beside(t21c(), [busy]), [others])).toEqual([
      ["worktree", "t21c"],
      ["main", { key: "work.occupied", name: "improve-search-ranking" }],
    ]);
  });

  it("「⋯」裡的技能也交給它；只有 Claude Code 能用的，不交給 Codex", () => {
    const all = (one: Row) => rules([queue], beside(one)).steps(queue).others.map(({ skill, plan }) => [skill, goesTo(plan)]);
    expect(all(t21c())).toEqual(expect.arrayContaining([["analyze", "t21c"], ["ingest", "t21c"]]));
    expect(all(t21c({ agent: "codex" }))).toEqual(expect.arrayContaining([["analyze", "new"], ["ingest", "t21c"]]));
  });

  it("討論：繼續討論與寫提案交給它，只寫一刀的也是；它不在主資料夾時開新的", () => {
    const done = talk("bulk-export-plan", { status: "concluded" });
    const cut = { discussion: "bulk-export-plan", cut: "cut 1", title: "", changes: [], unpromoted: ["add-export-queue"] };
    const mine = rules([], beside(t21c()));
    expect(mine.discussion(done).next?.plan).toEqual({
      kind: "send",
      address: "t21c",
      text: "/speclink-propose --from-discussion bulk-export-plan",
      work: { discussion: "bulk-export-plan", skill: "propose" },
      isUnmarked: true,
    });
    expect(step(mine.discussion(done), "discuss")).toBe("t21c");
    expect(mine.cut(cut)).toEqual(expect.objectContaining({ kind: "send", address: "t21c", text: "/speclink-propose --from-discussion bulk-export-plan add-export-queue" }));
    const away = rules([], beside(t21c({ folder: `${ROOT}/.claude/worktrees/fix`, inWorktree: true })));
    expect(step(away.discussion(done), "propose")).toBe("new");
  });

  it("沒有給、給了已經結束的或別的專案的：和看板相同，開新的", () => {
    expect(starts(queue, { rows: [t21c()] })).toEqual(both("new"));
    expect(starts(queue, { rows: [], beside: t21c() })).toEqual(both("new"));
    expect(starts(queue, { rows: [t21c()], beside: t21c({ address: "t99z", folder: "/work/acme-api" }) })).toEqual(both("new"));
  });

  // 規格 herd-start-work「旁邊的 agent 還在啟動時先等一下」。
  it.each<[string, number, unknown]>([
    ["開好 1 秒", 1000, { key: "work.startingUp", name: "t21c" }],
    ["開好滿 3 秒", 3000, "new"],
    ["開好的時間在未來", -5000, "new"],
  ])("還看不出狀態，%s", (_, age, to) => {
    vi.useFakeTimers({ now: 1_766_700_000_000 });
    const one = t21c({ state: null, created: Date.now() - age });
    expect(starts(queue, beside(one))).toEqual(both(to as string));
  });

  it("還看不出狀態，但本來就不會交給它的：不必等", () => {
    vi.useFakeTimers({ now: 1_766_700_000_000 });
    const starting = (extra: Partial<Row>) => t21c({ state: null, created: Date.now() - 1000, ...extra });
    expect(starts(queue, beside(starting({ agent: "antigravity" })))).toEqual(both("new"));
    const one = started("cleanup-api-errors", 7, { ...coded, worktree: COPY });
    expect(step(rules([one], beside(starting({}))).steps(one), "quality")).toBe("new");
  });
});

describe("我的技能", () => {
  const found = (name: string, extra: Partial<FoundSkill> = {}): FoundSkill => ({
    name,
    source: "personal",
    path: `~/.claude/skills/${name}`,
    description: `說明 ${name}`,
    invocable: true,
    ...extra,
  });
  const names = (skills: FoundSkill[], query = "") =>
    mySkillGroups(mySkills(skills), query).map(({ label, skills }) => [label, skills.map(({ name }) => name)]);

  it("不列 Speclink 的與不能手動執行的，同名的只留第一個", () => {
    const skills = [
      found("speclink-apply"),
      found("internal", { invocable: false }),
      found("notes", { source: "project" }),
      found("notes"),
    ];
    expect(mySkills(skills)).toEqual([expect.objectContaining({ name: "notes", source: "project" })]);
  });

  it("依用途分組，同系列的也全部攤開；可以找名稱與說明", () => {
    const three = ["animation", "geometry", "shaders", "textures"].map((name) => found(`threejs-${name}`));
    const skills = [...three, found("webgl-tips"), found("release-notes", { description: "寫每週的更新" })];
    expect(names(skills)).toEqual([
      ["提交與發版", ["release-notes"]],
      ["3D", ["threejs-animation", "threejs-geometry", "threejs-shaders", "threejs-textures", "webgl-tips"]],
    ]);
    expect(names(skills, "每週")).toEqual([["提交與發版", ["release-notes"]]]);
    expect(names(skills, "THREEJS-S")).toEqual([["3D", ["threejs-shaders"]]]);
    expect(names(skills, "沒有這個")).toEqual([]);
  });

  it("各種 agent 的寫法不同；名稱與補的話裡的控制字元換成空白", () => {
    const text = (agent: AgentId) => mySkillText("release-notes", "只寫這週的", agent);
    expect([text("claude"), text("codex"), text("pi")]).toEqual([
      "/release-notes 只寫這週的",
      "$release-notes 只寫這週的",
      "/skill:release-notes 只寫這週的",
    ]);
    expect(mySkillText("a\u001bb", "一\n二", "claude")).toBe("/a b 一 二");
    expect(mySkillText("a", "  ", "claude")).toBe("/a");
  });

  it("掃的資料夾和面板那一份相同", () => {
    const own = Object.fromEntries([...engineTools.matchAll(/Tool::(\w+) => "(\.[^"]+\/skills)"/g)].map(([, tool, folder]) => [tool, folder]));
    const others = [...skillFolders.matchAll(/\(AgentKind::(\w+), Source::(\w+), "([^"]+)"\)/g)];
    expect(others.length).toBeGreaterThan(5);
    for (const [kind, id] of [["Claude", "claude"], ["Codex", "codex"], ["Pi", "pi"], ["Antigravity", "antigravity"]]) {
      const its = others.filter(([, agent]) => agent === kind).map(([, , source, dir]) => ({ source: source.toLowerCase(), dir }));
      const mine = own[kind] ? [{ source: "project", dir: own[kind] }, ...its] : its;
      expect(mine, id).toEqual(panelFolders(id).map(({ source, dir }: { source: string; dir: string }) => ({ source, dir })));
    }
  });
});
