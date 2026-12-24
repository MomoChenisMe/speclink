// 哪個 agent 在做哪張卡片、能不能開工、下一步是什麼與送給誰，都用 Herdr 面板的規則。前端只有這個檔案引用面板的程式。
import {
  changeStage,
  planBlockedBy,
  planWave,
  type ChangeItem,
  type DiscussionItem,
  type UnpromotedCutItem,
} from "@speclink/ui";

import * as model from "../../../integrations/herdr/mods/speclink/model.js";
import type { AgentList } from "./agents";
import type { Board } from "./board";
import type { AgentId, Project, Row } from "./herdState";

/** 面板算出來的一種做法，只列用得到的欄位。 */
type PanelPlan =
  | { kind: "send"; where: string; agent: { address: string }; skill: string; text: string }
  | { kind: "busy"; agent: { address: string; key: string }; skill: string }
  | PanelStart
  | { kind: "none"; reason: string };

/** 開新的 agent；`tab` 是面板開在新分頁裡的。 */
interface PanelStart {
  kind: "tab" | "new";
  key: AgentId;
  skill: string;
  text: string;
  folder: string;
}

interface PanelAction {
  skill: string;
  args: string;
  primary: boolean;
  /** 在等的變更；這時沒有 `delivery`。 */
  waitingFor?: string[];
  delivery: PanelPlan | null;
}

/** 面板的程式是 JavaScript，這裡寫出用到的函式。 */
const panel = model as unknown as {
  changeAgents: (change: unknown, agents: PanelAgent[]) => PanelAgent[];
  discussionAgents: (discussion: unknown, agents: PanelAgent[]) => PanelAgent[];
  changeActions: (change: unknown, context: unknown) => PanelAction[];
  discussionActions: (discussion: unknown, context: unknown) => PanelAction[];
  startChoices: (change: unknown, context: unknown) => { plan: PanelPlan }[] | null;
  waveToStart: (stages: unknown, context: unknown) => { plans: (PanelStart & { change: string })[] } | null;
  planDelivery: (context: unknown) => PanelPlan;
  commandText: (agent: string, skill: string, args: string) => string;
  inside: (path: string, folder: string | undefined) => boolean;
};

type PanelAgent = ReturnType<typeof asPanel>;

/** 面板的規則看的形狀。`tab` 是它自己的編號：這裡沒有「目前分頁」，見 `workRules` 的 `focus`。 */
const asPanel = ({ address, agent, state, waiting, folder, work }: Row) => ({
  address,
  key: agent,
  tab: address,
  status: state,
  waiting,
  cwd: folder,
  labels: {
    "speclink.change": work.change,
    "speclink.discussion": work.discussion,
    "speclink.skill": work.skill,
    "speclink.focus": work.focus,
  },
});

/** 規則挑出來的，依 `rows` 原本的順序；一般終端機不算 agent。 */
function pick(rows: Row[], rule: (agents: PanelAgent[]) => PanelAgent[]): Row[] {
  const agents = rows.filter(({ agent }) => agent !== "terminal");
  const picked = new Set(rule(agents.map(asPanel)).map(({ address }) => address));
  return agents.filter(({ address }) => picked.has(address));
}

/**
 * 在做這個變更的 agent：標籤寫著它，或沒有標籤而工作資料夾在它的 worktree 裡、最後碰過它；寫完提案停下來的不算。
 * 和面板只差一處：標記了別的變更的先排除，不看它的資料夾，換掉標記後才會移到新的卡片。
 */
export const changeAgents = (change: ChangeItem, rows: Row[]) =>
  pick(
    rows.filter(({ work }) => !work.change || work.change === change.name),
    (agents) => panel.changeAgents(change, agents),
  );

/** 在談這個討論的 agent。 */
export const discussionAgents = (discussion: Pick<DiscussionItem, "slug">, rows: Row[]) =>
  pick(rows, (agents) => panel.discussionAgents(discussion, agents));

/** 交給 agent 的工作，也是要貼在它身上的標籤。`skill` 是面板的名稱，例如 `apply`、`archive+commit`。 */
export interface StepWork {
  change?: string;
  discussion?: string;
  skill: string;
}

/** 哪個變更或討論。 */
export type About = Omit<StepWork, "skill">;

/** 不能做的原因：介面字典的鍵，裡面的 `{name}` 換成 `name`。 */
export interface Reason {
  key: string;
  name?: string;
}

/** 這一步會怎麼做。 */
export type Plan =
  | { kind: "send"; address: string; text: string; work: StepWork }
  /** 沒有 agent 在做，開新的。 */
  | { kind: "new"; agent: AgentId; text: string; folder: string; work: StepWork }
  /** 該收到的 agent 現在不能收。`text` 是它閒下來之後要送的；它沒有技能時是 null。 */
  | { kind: "busy"; address: string; text: string | null }
  | { kind: "none"; reason: Reason };

export interface Action {
  /** 實際送出的技能：有 worktree 時 `apply` 可能換成 `apply-with-worktree`。 */
  skill: string;
  plan: Plan;
}

/** 開工的一種做法。 */
export interface StartChoice {
  where: "worktree" | "main";
  plan: Plan;
}

/** 建議的那一顆，與選單裡的其他技能。 */
export interface Steps {
  next: Action | null;
  others: Action[];
}

export type NewPlan = Extract<Plan, { kind: "new" }>;

/** 面板的原因是一句中文，照原文顯示；只有這一句換掉，這裡的按鈕上沒有 apply 這個字。 */
function reasonOf(text: string): Reason {
  const [, name] = text.match(/^(.+) 的 apply 還沒做完$/) ?? [];
  return name ? { key: "work.occupied", name } : { key: text };
}

/** 清單上的章，換成面板的說法。 */
const STATIONS: Record<string, string> = {
  inReview: "open",
  inVerify: "open",
  reviewedStale: "stale",
  verifiedStale: "stale",
  reviewed: "stamped",
  verified: "stamped",
};

/** 面板的一列變更。 */
function asRow(change: ChangeItem) {
  const stage = changeStage(change);
  return {
    name: change.name,
    stage,
    wave: planWave(change),
    blockedBy: planBlockedBy(change),
    completed: change.completedTasks,
    total: change.totalTasks,
    // 面板只問進行中的還剩幾個程式任務；還沒有任務的不算做完了。
    codeRemaining: stage === "ready" ? 0 : stage === "in-progress" && change.totalTasks > 0 ? (change.codeRemaining ?? null) : null,
    worktree: change.worktree ?? null,
    restale: (change.restaleFrom ?? []).length > 0,
    stations: {
      review: STATIONS[change.reviewStatus ?? ""] ?? "none",
      verify: STATIONS[change.verifyStatus ?? ""] ?? "none",
    },
  };
}

const APPLY = ["apply", "apply-with-worktree"];
const isApply = ({ skill }: { skill: string }) => APPLY.includes(skill);
const isFree = ({ state }: Row) => state === "idle" || state === "done";
/** 正在做，或做到一半在等使用者。 */
export const isBusy = ({ state }: Row) => state === "working" || state === "blocked";

/** 刀的變更名稱是結論裡的自由文字：控制字元會被終端機當成按鍵，`-` 開頭會被技能當成參數。 */
const isTypable = (name: string) => /^[^-\p{Cc}]\P{Cc}*$/u.test(name);

/** 已經有人要做、左欄還看不到 agent 的，當成有一個在忙的：這個變更不能再開工，在主資料夾實作的也擋住別的變更。 */
const asComing = ({ change, discussion, skill }: StepWork) => ({
  status: "working",
  labels: { "speclink.change": change, "speclink.discussion": discussion, "speclink.skill": `speclink-${skill}` },
});

/**
 * 一個專案這時的開工與下一步。`coming` 是正在開、還看不到 agent 的，與整批裡排著的。
 * 這裡只決定要做什麼；真正開與送之前，後端會再確認一次。
 */
export function workRules(board: Board, { path: root, rows }: Pick<Project, "path" | "rows">, list: AgentList | null, coming: StepWork[]) {
  const items = new Map(board.changes.map((change) => [change.name, asRow(change)]));
  const stages: Record<string, ReturnType<typeof asRow>[]> = { proposed: [], "in-progress": [], ready: [] };
  for (const item of items.values()) stages[item.stage].push(item);

  const elsewhere = ({ folder, work }: Row) =>
    [...items.values()].some(({ name, worktree }) => work.change && work.change !== name && panel.inside(folder, worktree?.path));
  const inWorktree = ({ folder, work }: Row) => panel.inside(folder, items.get(work.change ?? "")?.worktree?.path);
  const asAgent = (row: Row) => {
    const agent = asPanel(row);
    // 和 `changeAgents` 相同：標記了別的變更的 agent，不因為資料夾在這個 worktree 裡就算在做它。
    if (elsewhere(row)) return { ...agent, cwd: "" };
    // 面板只看標籤判斷主資料夾有沒有人在實作，在 worktree 裡的不算。
    if (row.work.skill === "speclink-apply" && inWorktree(row)) {
      return { ...agent, labels: { ...agent.labels, "speclink.skill": "speclink-apply-with-worktree" } };
    }
    return agent;
  };
  const context = {
    root,
    agents: [...rows.filter(({ agent }) => agent !== "terminal").map(asAgent), ...coming.map(asComing)],
    // 和每個 agent 的 `tab` 都不相同，面板才不會退而求其次，送給「目前分頁」裡不相干的 agent。
    focus: { tab: null, terminal: null },
    known: list?.agents
      .filter(({ installed, hidden, skills }) => installed && !hidden && skills)
      .map(({ id }) => ({ key: id, installed: true, run: [id] })),
    preferred: list?.default,
    worktreePolicy: board.worktree,
    board: { stages },
  };

  /** `mine` 是在做這件事的 agent；`about` 是哪個變更或討論。 */
  const planOf = (plan: PanelPlan, mine: Row[], about: About, args = ""): Plan => {
    switch (plan.kind) {
      case "send":
        // 只送給在做這件事的。面板多了別種對象時，寧可不送。
        if (!["change", "discussion"].includes(plan.where)) return { kind: "none", reason: { key: "work.unknown" } };
        return { kind: "send", address: plan.agent.address, text: plan.text, work: { ...about, skill: plan.skill } };
      case "busy":
        return { kind: "busy", address: plan.agent.address, text: panel.commandText(plan.agent.key, plan.skill, args) };
      case "tab":
      case "new": {
        // 沒有技能的 agent 收不到這一步，但它在忙時也不能再開一個來做同一件事。
        const occupied = mine.find((row) => !isFree(row));
        if (occupied) return { kind: "busy", address: occupied.address, text: null };
        return { kind: "new", agent: plan.key, text: plan.text, folder: plan.folder, work: { ...about, skill: plan.skill } };
      }
      case "none":
        return { kind: "none", reason: reasonOf(plan.reason) };
    }
  };

  /** 面板列出的動作，分成建議的那一顆與其他的。 */
  const stepsOf = (all: PanelAction[], mine: Row[], about: About): Steps => {
    const asAction = ({ skill, args, waitingFor, delivery }: PanelAction): Action => {
      if (!delivery) return { skill, plan: { kind: "none", reason: { key: "work.waitsFor", name: waitingFor?.join("、") } } };
      return { skill: delivery.kind === "none" ? skill : delivery.skill, plan: planOf(delivery, mine, about, args) };
    };
    const primary = all.find((action) => action.primary);
    return { next: primary ? asAction(primary) : null, others: all.filter((action) => action !== primary).map(asAction) };
  };

  const start = (change: ChangeItem): StartChoice[] | null => {
    const item = items.get(change.name);
    if (!item || item.wave === null) return null;
    const choices = panel.startChoices(item, context);
    if (!choices) return null;
    // 可以選時，面板先列 worktree。
    const [first, ...rest] = choices.map(({ plan }) => planOf(plan, [], { change: change.name }));
    return [
      { where: item.worktree || rest.length > 0 ? "worktree" : "main", plan: first },
      ...rest.map((plan) => ({ where: "main" as const, plan })),
    ];
  };

  return {
    /** 開工的做法；不能開工時是 null。 */
    start,
    /** 現在能一起開工的，依看板的順序；不到兩個時是空的。 */
    batch: (): NewPlan[] => {
      // 資料讀不出來的變更沒有順序，留著的話面板會找不到最前面的那一波。
      const ordered = Object.values(stages).map((some) => some.filter(({ wave }) => wave !== null));
      const plans = panel.waveToStart(ordered, context)?.plans ?? [];
      return plans
        .map((plan) => planOf(plan, [], { change: plan.change }))
        .filter((plan): plan is NewPlan => plan.kind === "new");
    },
    steps: (change: ChangeItem): Steps => {
      const item = items.get(change.name);
      if (!item) return { next: null, others: [] };
      let all = panel.changeActions(item, context);
      // 可以開工時，實作由「開工」負責。
      if (start(change)) all = all.filter((action) => !isApply(action));
      // 排不出順序時，不知道前面有沒有變更要等；實作的技能自己也會停下來。
      const unordered = { primary: false, delivery: { kind: "none", reason: "work.noOrder" } } as const;
      if (item.wave === null) all = all.map((action) => (isApply(action) ? { ...action, ...unordered } : action));
      return stepsOf(all, changeAgents(change, rows), { change: change.name });
    },
    discussion: (discussion: DiscussionItem): Steps => {
      const { slug, status } = discussion;
      const cuts = board.unpromotedCuts.filter((cut) => cut.discussion === slug).flatMap(({ unpromoted }) => unpromoted);
      return stepsOf(panel.discussionActions({ slug, status, cuts }, context), discussionAgents(discussion, rows), { discussion: slug });
    },
    /** 只寫這一刀的提案；和討論卡上的「寫提案」送給同一個。 */
    cut: ({ discussion: slug, unpromoted }: UnpromotedCutItem): Plan => {
      if (!unpromoted.every(isTypable)) return { kind: "none", reason: { key: "work.badCutName" } };
      const args = ["--from-discussion", slug, ...unpromoted].join(" ");
      const plan = panel.planDelivery({ ...context, skill: "propose", discussion: { slug }, args });
      return planOf(plan, discussionAgents({ slug }, rows), { discussion: slug }, args);
    },
    /** 正在寫這場討論的提案的 agent。 */
    writer: (slug: string): Row | null =>
      discussionAgents({ slug }, rows).find((row) => row.work.skill === "speclink-propose" && isBusy(row)) ?? null,
    /** 開始一場新的討論。 */
    discuss: (): Plan => planOf(panel.planDelivery({ ...context, skill: "discuss", args: "" }), [], {}),
  };
}

export type WorkRules = ReturnType<typeof workRules>;
