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
import { pickAgent, type AgentList } from "./agents";
import type { Board } from "./board";
import { byCreated, type Agent, type AgentId, type Project, type Row } from "./herdState";
import { isLead } from "./lead";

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

/** 技能跳窗裡可以搭配的變更或討論。 */
interface PanelTarget {
  kind: "change" | "discussion";
  name: string;
  /** 接在技能名稱後面的。 */
  args: string;
  row?: ReturnType<typeof asRow>;
  topic?: string;
  /** 這個階段用不到這個技能；面板不列，由 `pairsOf` 補上。 */
  unfit?: true;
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
  PICKER_SKILLS: PickerSkill[];
  PICKER_VARIANTS: Record<string, { skill: string }[]>;
  pickerGroups: (countOf: (skill: string) => number) => { group: string; items: PickerSkill[] }[];
  skillTargets: (skill: string, board: unknown) => PanelTarget[];
  onlyClaude: (skill: string, agent: string) => boolean;
  usableAgents: (known: unknown[]) => unknown[];
  newTabPlan: (context: unknown) => PanelStart | Extract<PanelPlan, { kind: "none" }>;
  batchPlan: (context: unknown) => { kind: "tabs" } | { kind: "none"; reason: string };
  skillEntries: (found: unknown[]) => MySkill[];
  skillRows: (options: unknown) => ({ kind: "group"; group: { id: string; label: string } } | { kind: "family" } | { kind: "skill"; skill: MySkill })[];
  customTabPlan: (options: unknown) => { text: string };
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

/** 在代測手動任務。它的工作資料夾可能在變更的 worktree 裡，也可能自己標記了變更，但都不算在做那個變更。 */
export const isTest = ({ check }: { check?: string | null }) => check?.startsWith("test:") ?? false;

/**
 * 會做變更與討論的，依開啟的先後：好幾個都可以收時，面板的規則取第一個。一般終端機不算 agent；統籌者會讀每個變更、
 * 進它們的 worktree，但不是在做它們。
 */
const workers = (rows: Row[]) => byCreated(rows.filter((row) => row.agent !== "terminal" && !isTest(row.work) && !isLead(row)));

/** 規則挑出來的，依開啟的先後。 */
function pick(rows: Row[], rule: (agents: PanelAgent[]) => PanelAgent[]): Row[] {
  const agents = workers(rows);
  const picked = new Set(rule(agents.map(asPanel)).map(({ address }) => address));
  return agents.filter(({ address }) => picked.has(address));
}

/**
 * 在做這個變更的 agent：標籤寫著它，或沒有標籤而工作資料夾在它的 worktree 裡、最後碰過它；寫完提案停下來的不算。
 * 和面板只差一處：標記了別的變更的先排除，不看它的資料夾，換掉標記後才會移到新的卡片。
 */
export const changeAgents = (change: { name: string; worktree?: { path: string } | null }, rows: Row[]) =>
  pick(
    rows.filter(({ work }) => !work.change || work.change === change.name),
    (agents) => panel.changeAgents(change, agents),
  );

/** 在談這個討論的 agent。 */
export const discussionAgents = (discussion: Pick<DiscussionItem, "slug">, rows: Row[]) =>
  pick(rows, (agents) => panel.discussionAgents(discussion, agents));

/** 決定討論的下一步要知道的。 */
export type DiscussionBrief = Pick<DiscussionItem, "slug" | "topic" | "status">;

/** 交給 agent 的工作，也是要貼在它身上的標籤，見 apps/herd/core/src/work.rs。 */
export interface StepWork {
  change?: string;
  discussion?: string;
  /** 面板的名稱，例如 `apply`、`archive+commit`；處理手動任務時沒有。 */
  skill?: string;
  /** 處理哪一項手動任務：`fix:<任務>` 或 `test:<任務>`。 */
  check?: string;
  /** 統籌整個專案；別的欄位都沒有。 */
  lead?: true;
}

/** 哪個變更或討論。 */
export type About = Pick<StepWork, "change" | "discussion">;

/** 不能做的原因：介面字典的鍵，裡面的 `{name}` 或 `{address}` 換成 `name`，`{agent}` 與 `{picked}` 換成那兩種 agent 的名稱。 */
export interface Reason {
  key: string;
  name?: string;
  agent?: Agent;
  picked?: AgentId;
}

/** 這一步會怎麼做。 */
export type Plan =
  /** `isUnmarked` 是交給還沒標記的：送出之後到標籤出現之前，看不出是它在做。 */
  | { kind: "send"; address: string; text: string; work: StepWork; isUnmarked?: true }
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

/**
 * 要不要下一步那一列。沒有 agent 在做，或正在開工、排著等開工（`isPending`）時一律要。有 agent 時，沒有建議的下一步
 * 就不要；會收到它的還在忙時也不要，停下來之後才有。出錯或看不出在做什麼的要，那裡寫出原因。
 */
export function offersStep({ next }: Steps, agents: Row[], isPending: boolean): boolean {
  if (agents.length === 0 || isPending) return true;
  if (!next) return false;
  const { plan } = next;
  return plan.kind !== "busy" || !agents.some((row) => row.address === plan.address && isBusy(row));
}

export type NewPlan = Extract<Plan, { kind: "new" }>;
export type SendPlan = Extract<Plan, { kind: "send" }>;
/** 現在就能做，或寫出為什麼不能；不等 agent 閒下來。 */
export type ReadyPlan = Exclude<Plan, { kind: "busy" }>;

/** 技能跳窗的一項技能；`pair` 是要搭配什麼，null 是用在整個專案，見 `pairOf`。 */
export interface PickerSkill {
  skill: string;
  group: string;
  pair: "變更" | "討論" | null;
  about: string;
}

/** 技能依用途的分組；同一件事的不同做法只有一項，做法見 `waysOf`。 */
export const SKILL_GROUPS = panel.pickerGroups(() => 0).map(({ group, items }) => ({ group, skills: items }));

/** 同一件事的做法，第一個是預設；只有一種做法時是空的。 */
export const waysOf = (skill: string): string[] => (panel.PICKER_VARIANTS[skill] ?? []).map((way) => way.skill);

const PAIRS = { 變更: "change", 討論: "discussion" } as const;

/** 這個技能要搭配什麼；null 是用在整個專案。 */
export function pairOf(skill: string): Target["kind"] | null {
  const pair = panel.PICKER_SKILLS.find((one) => one.skill === skill)?.pair;
  return pair ? PAIRS[pair] : null;
}

/** 要給誰：開一個新的 `agent`，或放進現有的那一個的輸入區。 */
export interface Recipient {
  agent: AgentId;
  row: Row | null;
}

/** 可以搭配的變更或討論。`reason` 是現在不能選的原因。 */
export interface Target {
  kind: "change" | "discussion";
  name: string;
  /** 討論的題目。 */
  topic?: string;
  reason: Reason | null;
}

/** 按下送出會做的事。`target` 是不能做的那一個。 */
export type Order = { kind: "open"; plans: NewPlan[] } | SendPlan | { kind: "none"; reason: Reason; target?: string };

/** 掃到的一個技能，見 apps/herd/core/src/skills.rs。 */
export interface FoundSkill {
  name: string;
  source: "project" | "personal" | "plugin";
  path: string;
  description: string;
  invocable: boolean;
}

/** 使用者自己的一個技能；外掛的 `path` 是外掛的名稱。 */
export interface MySkill {
  name: string;
  source: FoundSkill["source"];
  path: string;
  about: string;
}

/** 面板的原因是一句中文，照原文顯示；提到技能代號的換掉，這裡的畫面上沒有那些字。 */
function reasonOf(text: string): Reason {
  const [, name] = text.match(/^(.+) 的 apply 還沒做完$/) ?? [];
  if (name) return { key: "work.occupied", name };
  if (text.startsWith("主資料夾一次只能跑一個 apply")) return { key: "picker.oneApply" };
  if (text.startsWith("一次只能跑一個 archive+commit")) return { key: "picker.oneInMain" };
  return { key: text };
}

/** 換行會被當成按 Enter，其他控制字元會被當成按鍵。 */
export const oneLine = (text: string) => text.replace(/[\p{Cc}\u2028\u2029]/gu, " ").trim();

/** 掃到的技能裡，使用者自己裝的。 */
export const mySkills = (found: FoundSkill[]): MySkill[] =>
  panel.skillEntries(found.map((skill) => ({ ...skill, invocable: String(skill.invocable) })));

/** 面板把長的一組與同系列的技能收起來；這裡的清單可以捲動，全部攤開。 */
const ALL_OPEN = new Proxy({}, { get: () => true });

/** 名稱或說明裡有 `query` 的技能，依用途分組。 */
export function mySkillGroups(skills: MySkill[], query: string) {
  const groups: { id: string; label: string; skills: MySkill[] }[] = [];
  for (const line of panel.skillRows({ skills, query, groupOpen: ALL_OPEN, familyOpen: ALL_OPEN })) {
    if (line.kind === "group") groups.push({ ...line.group, skills: [] });
    if (line.kind === "skill") groups[groups.length - 1].skills.push(line.skill);
  }
  return groups;
}

/** 裝了、沒有隱藏，而且能用 Speclink 技能的 agent；`shown` 這一種隱藏了也算。 */
export const withSkills = ({ agents }: AgentList, shown?: Agent) =>
  agents.filter(({ id, installed, hidden, skills }) => installed && (!hidden || id === shown) && skills);

/** 這種 agent 能不能用這個技能；只看技能本身，不看有沒有安裝。 */
export const fitsAgent = (skill: string, agent: AgentId) => !panel.onlyClaude(skill, agent);

/** 只有這一種 agent 可以選，讓面板用它的寫法。 */
const onlyThis = (agent: AgentId) => [{ key: agent, installed: true, run: [agent] }];

/** 執行自己的技能時，會送出的文字。 */
export const mySkillText = (name: string, note: string, agent: AgentId) =>
  oneLine(panel.customTabPlan({ name, note: oneLine(note), root: "/", known: onlyThis(agent), agentKey: agent }).text);

/** 這種 agent 能用技能。 */
export const usesSkills = (agent: Agent): agent is AgentId => panel.usableAgents([{ key: agent, installed: true }]).length > 0;

const BUSY: Partial<Record<string, string>> = { working: "work.busy", blocked: "work.asking", error: "work.stuck" };

/** 沒有停在可以收的地方的 agent，它在做什麼。 */
export const busyReason = ({ address, state }: Pick<Row, "address" | "state">): Reason => ({
  key: BUSY[state ?? ""] ?? "work.unclear",
  name: address,
});

/** 現在不能開這一種新的 agent 的原因；可以開時是 null。`shown` 這一種隱藏了也能開。不改開別種：每一種的寫法不同。 */
export function cannotOpen(list: AgentList | null, agent: AgentId, shown?: Agent): Reason | null {
  if (!list) return { key: "還在確認可用的 agent" };
  const kinds = withSkills(list, shown);
  if (kinds.length === 0) return { key: "projectSettings.noAgent" };
  return kinds.some(({ id }) => id === agent) ? null : { key: "picker.notFound", agent };
}

/** 指令現在不能放進這個 agent 輸入區的原因；可以放時是 null。`picked` 是要給的種類。 */
export function cannotGive({ address, agent, state, away }: Row, picked: AgentId): Reason | null {
  // 技能要在這個專案的資料夾裡做。它回答完使用者之後也還是不行，所以先說。
  if (away) return { key: "picker.away", name: address };
  // 放進去的字會被當成答案。
  if (state === "blocked") return { key: "side.send.blocked", name: address };
  return agent === picked ? null : { key: "picker.otherKind", name: address, agent, picked };
}

/** 在主資料夾做、會動到共用的檔案，不能兩個一起做的；實作由面板的規則擋。 */
const CHANGES_MAIN = ["archive", "worktree-merge", "commit"];

/** 變更在這個階段用不到這個技能的原因。面板只是不列出來。 */
function stageReason(skill: string, { stage, worktree, completed, total }: ReturnType<typeof asRow>): Reason {
  if (skill === "worktree-merge") return { key: "picker.noWorktree" };
  if (skill.startsWith("archive") && worktree) return { key: "picker.mergeFirst" };
  if (stage === "ready") return { key: "picker.allDone" };
  if (stage === "proposed" || completed === total) return { key: "picker.notStarted" };
  return { key: "picker.tasksLeft", name: String(total - completed) };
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
/** 正在實作一個變更。 */
export const isApplying = ({ state, work }: Pick<Row, "state" | "work">) =>
  state === "working" && APPLY.some((skill) => work.skill === `speclink-${skill}`);

type ChangeRow = ReturnType<typeof asRow>;
const allDone = ({ total }: ChangeRow): Partial<ChangeRow> => ({ stage: "ready", completed: total, codeRemaining: 0 });
/** 每個技能做完之後，變更會和現在差在哪裡；沒有列出來的沒有差別。 */
const WHEN_DONE: Partial<Record<string, (now: ChangeRow) => Partial<ChangeRow>>> = {
  "speclink-apply": allDone,
  "speclink-apply-with-worktree": allDone,
  "speclink-ingest": () => ({ restale: false }),
  "speclink-worktree-merge": () => ({ worktree: null }),
  "speclink-quality": () => ({ stations: { review: "stamped", verify: "stamped" } }),
  "speclink-review": ({ stations }) => ({ stations: { ...stations, review: "stamped" } }),
  "speclink-verify": ({ stations }) => ({ stations: { ...stations, verify: "stamped" } }),
};

export const isFree = ({ state }: Pick<Row, "state">) => state === "idle" || state === "done";
/** 正在做，或做到一半在等使用者。 */
export const isBusy = ({ state }: Row) => state === "working" || state === "blocked";

/** 剛開好的 agent 過這麼久還看不出狀態，就不再等它；和後端看新開的 agent 有沒有起來的時間相同。 */
const STARTUP_MS = 3000;

/** 剛開好、還看不出狀態的 agent 還要等多久，不必等時是 0。開好的時間在未來（時鐘不準）時不等。 */
export function startupLeft({ state, created }: Pick<Row, "state" | "created">): number {
  const age = Date.now() - created;
  return state === null && age >= 0 && age < STARTUP_MS ? STARTUP_MS - age : 0;
}

/** 斷線時送不出去，也不知道 agent 還在不在做。 */
export const asOffline = <One extends { plan: Plan }>(one: One): One => ({ ...one, plan: { kind: "none", reason: { key: "side.offline" } } });

/** 斷線時的「開工」：只留一種做法，按之前不必選。 */
export const startOffline = (start: StartChoice[] | null) => start && [asOffline(start[0])];

/** 刀的變更名稱是結論裡的自由文字：控制字元會被終端機當成按鍵，`-` 開頭會被技能當成參數。 */
const isTypable = (name: string) => /^[^-\p{Cc}]\P{Cc}*$/u.test(name);

/** 已經有人要做、左欄還看不到 agent 的，當成有一個在忙的：這個變更不能再開工，在主資料夾實作的也擋住別的變更。 */
const asComing = ({ change, discussion, skill }: StepWork) => ({
  status: "working" as const,
  labels: { "speclink.change": change, "speclink.discussion": discussion, "speclink.skill": skill && `speclink-${skill}` },
});

/**
 * 一個專案這時的開工與下一步。`coming` 是正在開、還看不到 agent 的，與整批裡排著的。
 * `beside` 是右欄左邊、還沒標記的 agent：沒有人在做、要開新的時，它能收就改交給它；沒有給時一律開新的。
 * 這裡只決定要做什麼；真正開與送之前，後端會再確認一次。
 */
export function workRules(
  board: Board,
  { path: root, rows }: Pick<Project, "path" | "rows">,
  list: AgentList | null,
  coming: StepWork[],
  beside?: Row,
) {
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
  const soon = coming.filter((work) => !isTest(work)).map(asComing);
  const context = {
    root,
    agents: [...workers(rows).map(asAgent), ...soon],
    // 和每個 agent 的 `tab` 都不相同，面板才不會退而求其次，送給「目前分頁」裡不相干的 agent。
    focus: { tab: null, terminal: null },
    known: list && withSkills(list).flatMap(({ id }) => onlyThis(id)),
    preferred: list?.default,
    worktreePolicy: board.worktree,
    board: { stages },
  };
  const asDiscussion = ({ slug, topic, status }: DiscussionBrief) => {
    const cuts = board.unpromotedCuts.filter((cut) => cut.discussion === slug).flatMap(({ unpromoted }) => unpromoted);
    return { slug, topic, status, cuts };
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

  const isInMain = ({ folder, inWorktree }: Row) => !inWorktree && panel.inside(folder, root);

  /** 面板列出的動作，分成建議的那一顆與其他的。 */
  const stepsOf = (all: PanelAction[], mine: Row[], about: About): Steps => {
    const asAction = ({ skill, args, waitingFor, delivery }: PanelAction): Action => {
      if (!delivery) return { skill, plan: { kind: "none", reason: { key: "work.waitsFor", name: waitingFor?.join("、") } } };
      return { skill: delivery.kind === "none" ? skill : delivery.skill, plan: deliver(delivery, mine, about, args) };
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
    const about = { change: change.name };
    const [first, ...rest] = choices.map(({ plan }) => deliver(plan, [], about, change.name));
    return [
      { where: item.worktree || rest.length > 0 ? "worktree" : "main", plan: first },
      ...rest.map((plan) => ({ where: "main" as const, plan })),
    ];
  };

  /** 技能跳窗用面板「開新分頁」的規則，只用選好的那一種 agent。 */
  const contextFor = ({ agent, row }: Recipient, target: PanelTarget | null) => {
    const chosen = { ...context, known: onlyThis(agent), preferred: agent };
    if (!row || !target) return chosen;
    // 它自己正在做這一個，不算「別的 agent 在做」。
    const isOwn = target.row ? changeAgents(target.row, [row]).length > 0 : target.name === row.work.discussion;
    return isOwn ? { ...chosen, agents: context.agents.filter((one) => !("address" in one && one.address === row.address)) } : chosen;
  };
  const orderOne = (skill: string, target: PanelTarget | null, to: Recipient, note: string): Plan => {
    const none = (reason: Reason): Plan => ({ kind: "none", reason });
    if (isApply({ skill }) && target?.row?.wave === null) return none({ key: "work.noOrder" });
    if (panel.onlyClaude(skill, to.agent)) return none({ key: "picker.onlyClaude" });
    const about: About = target ? { [target.kind]: target.name } : {};
    const given = contextFor(to, target);
    // 面板只對變更檢查有沒有 agent 在忙。兩個 agent 一起談同一場討論，會寫同一份記錄。
    const talking = target?.kind === "discussion" ? given.agents.filter(({ labels }) => labels["speclink.discussion"] === target.name) : [];
    if (talking.some(({ status }) => !isFree({ state: status }))) return none({ key: "已經有 agent 在做" });
    const plan = planOf(panel.newTabPlan({ ...given, skill, target, note }), [], about);
    if (plan.kind !== "new" || !to.row) return plan;
    const { folder, work, address } = to.row;
    const isMain = isInMain(to.row);
    // 它用 cd 進了 worktree 時，回報的仍是主資料夾；標籤寫著它在做這個變更。
    const isThere = plan.folder === root ? isMain : panel.inside(folder, plan.folder) || (work.change === target?.name && isMain);
    if (target?.kind === "change" && !isThere) return none({ key: "picker.elsewhere" });
    return { kind: "send", address, text: plan.text, work: plan.work };
  };
  /** 面板說可以搭配的，後面接著不能用的變更。 */
  const pairsOf = (skill: string): PanelTarget[] => {
    const fits = panel.skillTargets(skill, { stages, discussions: board.discussions.active.map(asDiscussion) });
    if (pairOf(skill) !== "change") return fits;
    const rest = [...items.values()].filter(({ name }) => !fits.some((fit) => fit.name === name));
    return [...fits, ...rest.map((row): PanelTarget => ({ kind: "change", name: row.name, args: row.name, row, unfit: true }))];
  };
  const targets = (skill: string, to: Recipient): Target[] => {
    const all = pairsOf(skill).map((pair) => {
      const { kind, name, topic } = pair;
      const plan = orderOne(skill, pair, to, "");
      const unfit = pair.unfit ? stageReason(skill, pair.row!) : null;
      return { kind, name, topic, reason: plan.kind === "none" ? plan.reason : unfit };
    });
    return [...all.filter(({ reason }) => !reason), ...all.filter(({ reason }) => reason)];
  };
  /** 能不能開選好的那一種（`cannotOpen`），與現有的 agent 能不能收（`cannotGive`），由呼叫端先檢查。 */
  function order(skill: string, chosen: Target[], to: Recipient & { row: null }, note: string): Exclude<Order, SendPlan>;
  function order(skill: string, chosen: Target[], to: Recipient & { row: Row }, note: string): Exclude<Order, { kind: "open" }>;
  function order(skill: string, chosen: Target[], to: Recipient, note: string): Order;
  function order(skill: string, chosen: Target[], to: Recipient, note: string): Order {
    const none = (reason: Reason, target?: string): Order => ({ kind: "none", reason, ...(target && { target }) });
    if (chosen.length === 0 && pairOf(skill) === "change") {
      const isAny = targets(skill, to).some(({ reason }) => !reason);
      return none({ key: isAny ? "picker.chooseChange" : "picker.noneAvailable" });
    }
    if (to.row && chosen.length > 1) return none({ key: "picker.oneForAgent" });
    const refused = chosen.find(({ reason }) => reason);
    if (refused) return none(refused.reason!, refused.name);
    const pairs = pairsOf(skill).filter(({ kind, name }) => chosen.some((one) => one.kind === kind && one.name === name));
    const plans: Plan[] = [];
    for (const pair of pairs.length > 0 ? pairs : [null]) {
      const plan = orderOne(skill, pair, to, oneLine(note));
      if (plan.kind === "send") return plan;
      if (plan.kind === "none") return none(plan.reason);
      plans.push(plan);
    }
    const opened = plans.filter((plan): plan is NewPlan => plan.kind === "new");
    if (opened.length > 1) {
      const batch = panel.batchPlan({ ...contextFor(to, null), skill, targets: pairs });
      if (batch.kind === "none") return none(reasonOf(batch.reason));
      const inMain = opened.filter(({ folder, work }) => folder === root && CHANGES_MAIN.includes(work.skill!));
      if (inMain.length > 1) return none({ key: "picker.oneInMain" });
    }
    return { kind: "open", plans: opened };
  }
  /** 這個 agent 在做的變更或討論；標籤沒有寫時，和看板一樣看它的資料夾與最後碰過的變更。 */
  const aboutOf = ({ address, work: { change, discussion } }: Row): About | null => {
    if (change) return { change };
    if (discussion) return { discussion };
    const found = board.changes.find((one) => changeAgents(one, rows).some((row) => row.address === address));
    return found ? { change: found.name } : null;
  };
  /** 這張卡片現在建議的技能；不在看板上時是 null。 */
  const suggested = ({ change, discussion }: About): string | null => {
    const item = items.get(change ?? "");
    const talk = board.discussions.active.find(({ slug }) => slug === discussion);
    const all = item ? panel.changeActions(item, context) : talk ? panel.discussionActions(asDiscussion(talk), context) : [];
    return (all.find(({ primary }) => primary) ?? all.find(({ delivery }) => delivery))?.skill ?? null;
  };

  /** 旁邊的 agent，能用技能而且沒有算在別的事上時才有。以現在的清單為準：給的那一列可能已經結束，或不是這個專案的。 */
  const besideNow = beside && rows.find(({ address }) => address === beside.address);
  // 交給統籌者的話，它會丟下整批去做這一件。
  const helper =
    besideNow && usesSkills(besideNow.agent) && !isLead(besideNow) && !isTest(besideNow.work) && isInMain(besideNow) && !aboutOf(besideNow)
      ? { ...besideNow, agent: besideNow.agent }
      : null;
  /** 沒有人在做、也沒有正在開的，改交給旁邊的 agent；有一項不符合就照舊開新的。它在主資料夾，只收得到要在那裡做的。 */
  const toBeside = (plan: Plan, mine: Row[], { change, discussion }: About, args: string): Plan => {
    if (plan.kind !== "new" || plan.folder !== root || !helper || mine.length > 0) return plan;
    if (coming.some((work) => !isTest(work) && (change ? work.change === change : work.discussion === discussion))) return plan;
    const { address, agent } = helper;
    const { skill } = plan.work;
    if (!skill || !fitsAgent(skill, agent)) return plan;
    if (startupLeft(helper) > 0) return { kind: "none", reason: { key: "work.startingUp", name: address } };
    if (!isFree(helper)) return plan;
    return { kind: "send", address, text: panel.commandText(agent, skill, args), work: plan.work, isUnmarked: true };
  };
  /** 卡片上的一步會怎麼做：看板的規則，再看能不能交給旁邊的 agent。 */
  const deliver = (plan: PanelPlan, mine: Row[], about: About, args: string) => toBeside(planOf(plan, mine, about, args), mine, about, args);

  return {
    /** 技能跳窗：這個技能可以搭配的，不能選的排在後面。 */
    targets,
    order,
    aboutOf,
    suggested,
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
    /** 手上的 `skill` 做完之後，會建議的技能；封存之後沒有下一步，是 null。 */
    after: (change: ChangeItem, skill: string | null): string | null => {
      if (skill?.startsWith("speclink-archive")) return null;
      const row = asRow(change);
      const done = { ...row, ...WHEN_DONE[skill ?? ""]?.(row) };
      return panel.changeActions(done, context).find(({ primary }) => primary)?.skill ?? null;
    },
    discussion: (discussion: DiscussionBrief): Steps =>
      stepsOf(panel.discussionActions(asDiscussion(discussion), context), discussionAgents(discussion, rows), { discussion: discussion.slug }),
    /** 只寫這一刀的提案；和討論卡上的「寫提案」送給同一個。 */
    cut: ({ discussion: slug, unpromoted }: UnpromotedCutItem): Plan => {
      if (!unpromoted.every(isTypable)) return { kind: "none", reason: { key: "work.badCutName" } };
      const args = ["--from-discussion", slug, ...unpromoted].join(" ");
      const plan = panel.planDelivery({ ...context, skill: "propose", discussion: { slug }, args });
      const [mine, about] = [discussionAgents({ slug }, rows), { discussion: slug }];
      return deliver(plan, mine, about, args);
    },
    /** 正在寫這場討論的提案的 agent。 */
    writer: (slug: string): Row | null =>
      discussionAgents({ slug }, rows).find((row) => row.work.skill === "speclink-propose" && isBusy(row)) ?? null,
    /** 手動驗收發現的問題交給誰，和下一步相同；`text` 由畫面填。`check` 是標籤的值。 */
    fix: (change: ChangeItem, check: string): ReadyPlan => {
      const isComing = coming.some((work) => work.change === change.name && !isTest(work));
      if (isComing) return { kind: "none", reason: { key: "work.opening" } };
      // 借用一個在變更的資料夾裡做的技能，問出對象與資料夾；送出的不是技能。
      const delivery = panel.planDelivery({ ...context, skill: "quality", change: items.get(change.name), args: "" });
      const plan = planOf(delivery, changeAgents(change, rows), {});
      if (plan.kind === "none") return plan;
      if (plan.kind !== "busy") return { ...plan, text: "", work: { change: change.name, check } };
      return { kind: "none", reason: busyReason(rows.find(({ address }) => address === plan.address)!) };
    },
    /** 請誰代測一項手動任務：開一個新的，不必有 Speclink 的技能。還不知道有哪些 agent 時是 null。`text` 與 `check` 同 `fix`。 */
    test: ({ name, worktree }: ChangeItem, check: string): NewPlan | null => {
      const agent = list && pickAgent(list.agents, list.default);
      return agent ? { kind: "new", agent: agent.id, text: "", folder: worktree?.path ?? root, work: { change: name, check } } : null;
    },
    /** 開始一場新的討論。 */
    discuss: (): Plan => planOf(panel.planDelivery({ ...context, skill: "discuss", args: "" }), [], {}),
  };
}

export type WorkRules = ReturnType<typeof workRules>;
