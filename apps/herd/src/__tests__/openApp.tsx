// 以假的 Tauri 後端打開整個 app：command 的回應由測試給，狀態用事件送進來。
import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { invoke } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { emptyManualIndex, I18nProvider, type ChangeItem } from "@speclink/ui";
import { configureAxe, toHaveNoViolations } from "jest-axe";
import { toast } from "sonner";
import { afterEach, expect, vi } from "vitest";

import { App } from "../App";
import type { AgentList, Closed, KnownAgent } from "../agents";
import type { AppSettings } from "../appSettings";
import type { Board } from "../board";
import type { CoreUpdateState } from "../coreUpdate";
import type { AgentStatus, GuideStatus, Written } from "../guide";
import type { AgentId, HerdState, Project, Row } from "../herdState";
import type { LeadSkillStatus } from "../leadSkill";
import { APP_MESSAGES } from "../i18n/messages";
import type { FoundSkill } from "../panelRules";
import type { SkillScan } from "../skillPicker";
import type { SpeclinkStatus } from "../speclink";

expect.extend(toHaveNoViolations);

/** jsdom 算不出顏色，對比由 @speclink/ui 的主題測試負責。 */
const axe = configureAxe({ rules: { "color-contrast": { enabled: false } } });

type Args = Record<string, unknown>;

export function row(extra: Partial<Row> = {}): Row {
  return {
    address: "t17p",
    agent: "claude",
    program: "claude",
    state: "working",
    waiting: null,
    seen: false,
    name: { kind: "text", text: "修正登入頁的錯字" },
    step: { kind: "text", text: "測試都通過了" },
    folder: "/work/acme-web",
    created: 1,
    parent: null,
    children: 0,
    depth: 0,
    inWorktree: false,
    work: work(),
    ...extra,
  };
}

/** 標籤上寫的、正在做的東西。 */
export function work(extra: Partial<Row["work"]> = {}): Row["work"] {
  return { change: null, discussion: null, skill: null, focus: null, check: null, ...extra };
}

export function project(name: string, rows: Row[] = [], extra: Partial<Project> = {}): Project {
  return { path: `/work/${name}`, shortPath: `/work/${name}`, name, missing: false, branch: null, reopens: false, rows, ...extra };
}

export function herdState(extra: Partial<HerdState> = {}): HerdState {
  return { connection: { state: "connected", version: "0.1.23" }, projects: [], found: [], unlisted: [], notice: null, reading: false, ...extra };
}

const RULES = {
  claude: "/home/me/.claude/CLAUDE.md",
  codex: "/home/me/.codex/AGENTS.md",
  pi: "/home/me/.pi/agent/AGENTS.md",
  antigravity: "/home/me/.gemini/config/AGENTS.md",
};

/** 已經寫好最新一版的 agent。 */
export function agent(id: AgentId, extra: Partial<AgentStatus> = {}): AgentStatus {
  return {
    id,
    path: RULES[id],
    enabled: true,
    state: "current",
    edited: false,
    reason: null,
    shadowedBy: null,
    canRestore: false,
    kept: false,
    ...extra,
  };
}

export const GUIDE_TEXT = "## 在 Herdr 終端機裡工作\n\n- 用 hc label 標記變更";

export function guideStatus(agents: AgentStatus[] = [], extra: Partial<GuideStatus> = {}): GuideStatus {
  return { version: 2, content: GUIDE_TEXT, certain: true, agents, ...extra };
}

/** 由 app 加入、和它帶的相同的統籌用技能。 */
export function leadSkillStatus(extra: Partial<LeadSkillStatus> = {}): LeadSkillStatus {
  return {
    state: "current",
    isOurs: true,
    isUsable: true,
    path: "/home/me/.claude/skills/herdr-speclink-lead",
    version: 2,
    files: [
      { name: "SKILL.md", text: "# 統籌一批變更\n" },
      { name: "state.sh", text: "hc ls --json\n" },
      { name: "messages/merge.md", text: "合併回主資料夾\n" },
    ],
    reason: null,
    canRestore: false,
    ...extra,
  };
}

const KNOWN: KnownAgent[] = [
  { id: "claude", install: "https://code.claude.com/docs/en/setup", skills: "/speclink-", efforts: ["low", "medium", "high", "xhigh", "max"] },
  { id: "codex", install: "https://developers.openai.com/codex/cli", skills: "$speclink-", efforts: ["low", "high", "max", "ultra"] },
  { id: "antigravity", install: "https://antigravity.google/docs/cli", skills: null, efforts: ["none", "high"] },
  { id: "pi", install: "https://pi.dev/docs/latest/quickstart", skills: "/skill:speclink-", efforts: ["off", "minimal", "high"] },
].map((agent) => ({ ...agent, installed: true, hidden: false, model: null, effort: null }) as KnownAgent);

/** 四種 agent 都裝了，預設是 Claude Code；`changes` 改其中幾種。 */
export function agentList(changes: Partial<Record<AgentId, Partial<KnownAgent>>> = {}, extra: Partial<AgentList> = {}): AgentList {
  return { agents: KNOWN.map((agent) => ({ ...agent, ...changes[agent.id] })), custom: [], default: "claude", ...extra };
}

/** 每種 agent 的 Speclink 技能放在哪裡。 */
const SKILLS_IN: Partial<Record<AgentId, string>> = { claude: ".claude/skills", codex: ".agents/skills", pi: ".pi/skills" };

/** 專案有沒有 Speclink；沒有指定時是已經有了。 */
export function speclinkStatus(extra: Partial<SpeclinkStatus> = {}): SpeclinkStatus {
  const tools = Object.entries(SKILLS_IN).map(([id, folder]) => ({ id, folder }));
  return { state: "ready", later: false, tools, ...extra } as SpeclinkStatus;
}

const SKILLS = ["discuss", "propose", "ingest", "apply", "apply-with-worktree", "analyze", "drift", "quality", "review", "verify"]
  .concat(["archive", "worktree-merge", "commit", "improve", "audit", "trace", "lookup", "manual", "baseline", "config"]);

/** 一種 agent 掃到的技能：Speclink 的全部，加上 `mine`。 */
export function scan(agent: AgentId, mine: (Partial<FoundSkill> & { name: string })[] = [], extra: Partial<SkillScan> = {}): SkillScan {
  const folder = SKILLS_IN[agent]!;
  const skill = (name: string): FoundSkill => ({ name, source: "project", path: `${folder}/${name}`, description: "", invocable: true });
  const skills = [...SKILLS.map((name) => skill(`speclink-${name}`)), ...mine.map((one) => ({ ...skill(one.name), ...one }))];
  return { skills, folders: [folder, `~/${folder}`], failed: 0, ...extra };
}

/** 看板的資料；沒有指定時是空的。 */
export function board(changes: ChangeItem[] = [], extra: Partial<Board> = {}): Board {
  return {
    changes,
    planError: null,
    next: null,
    unpromotedCuts: [],
    discussions: { active: [], archived: [] },
    archivedChanges: [],
    specDir: "speclink",
    worktree: false,
    ...extra,
  };
}

type WithoutAddress<One> = One extends Closed ? Omit<One, "address"> : never;

/** 它在忙，要再按一次才關閉。 */
export const NEEDS_CONFIRM = { outcome: "needsConfirm", children: 0 } as const;

/** 每次關閉依序的回應；用完之後都是關掉了。 */
export const answering = (...outcomes: WithoutAddress<Closed>[]) => ({
  close_agents: ({ terminals }: Args) => {
    const outcome = outcomes.shift() ?? { outcome: "closed", reopens: true };
    return (terminals as { address: string }[]).map(({ address }) => ({ address, ...outcome }));
  },
});

/** 執行中的是 0.1.23，官方最新是 0.1.24，可以直接更新。 */
export function coreUpdate(extra: Partial<CoreUpdateState> = {}): CoreUpdateState {
  return {
    kind: "available",
    current: "0.1.23",
    latest: "0.1.24",
    notes: "**更快了。** (#429)",
    installedBy: null,
    command: null,
    checkedAt: Date.parse("2026-12-24T09:30:00"),
    lastError: null,
    skipped: false,
    ...extra,
  };
}

/** 測試沒有指定時，後端的回應。 */
const DEFAULTS: Record<string, (args: Args) => unknown> = {
  core_update_state: () => coreUpdate({ kind: "upToDate", current: "0.1.24" }),
  guide_status: () => guideStatus(),
  lead_skill_status: () => leadSkillStatus(),
  list_agents: () => agentList(),
  list_models: () => ({ models: [{ id: "opus", name: "opus" }] }),
  // 開好之後的 3 秒還沒過去。
  failed_to_start: () => new Promise(() => {}),
  get_settings: () => ({ backup: null, notify: { waiting: true, done: true } }),
  flockbell_running: () => false,
  project_speclink: () => speclinkStatus(),
  speclink_command: () => true,
  remove_project: () => ({ index: 0 }),
  read_board: () => board(),
  read_project_settings: () => Promise.reject("error.noSpecs"),
  watch_board: () => null,
  search_board: () => [],
  change_capabilities: () => [],
  read_manual_checks: () => ({ changes: [], failed: [], passed: [] }),
  depends_candidates: () => [],
  list_specs: () => ({ specs: [] }),
  list_manual_pages: () => emptyManualIndex(null),
  archived_capabilities: () => [],
  read_skills: ({ agent }) => scan(agent as AgentId),
  read_cards: ({ addresses }) => (addresses as string[]).map((address) => ({ address, lines: [] })),
  search_entries: () => null,
  "plugin:app|version": () => "0.24.0",
};

/** 改 agent 的設定，回傳改好的整份清單。 */
const CHANGES = ["set_default_agent", "set_agent_hidden", "set_agent_model", "add_custom_agent", "remove_custom_agent"];

/** 登記監聽還要多久。 */
let registering = Promise.resolve();

export function openApp(
  initial: HerdState,
  commands: Record<string, (args: Args) => unknown> = {},
  settings: Partial<AppSettings> = {},
) {
  const calls: { command: string; args: Args }[] = [];
  /** 改過之後的清單；和真正的後端一樣，之後再讀就是這一份。 */
  let changed: unknown = null;
  mockIPC(
    (command, args) => {
      calls.push({ command, args: args as Args });
      if (command === "herd_state") return initial;
      if (command === "list_agents" && !commands[command] && changed) return changed;
      const answer = (commands[command] ?? DEFAULTS[command])?.(args as Args) ?? null;
      if (CHANGES.includes(command) && !(answer instanceof Promise)) changed = answer;
      return answer;
    },
    { shouldMockEvents: true },
  );
  mockWindows("main");
  // 真正的後端登記監聽要一點時間。假的立刻完成，會看不出「還沒開始聽就去讀」的錯。
  const internals = (window as unknown as { __TAURI_INTERNALS__: { invoke: typeof invoke } }).__TAURI_INTERNALS__;
  const answer = internals.invoke;
  internals.invoke = async (command, args, ...rest) => {
    const slow = command === "plugin:event|listen" && ["guide-updated", "lead-skill-updated"].includes(String((args as Args).event));
    if (slow) await (registering = new Promise((done) => setTimeout(done, 20)));
    return answer(command, args, ...rest);
  };
  render(
    <I18nProvider locale="zh-TW" messages={APP_MESSAGES}>
      <App settings={{ backup: null, startIn: "ask", ...settings }} />
    </I18nProvider>,
  );
  return {
    /** 後端送出新的一整份狀態。 */
    send: (state: HerdState) => act(() => emit("herd-state", state)),
    /** 之後這個 command 改成這樣回應。 */
    answer: (command: string, respond: (args: Args) => unknown) => void (commands = { ...commands, [command]: respond }),
    /** 有人打開了指到這個 agent 的網址。 */
    openAgent: (address: string) => act(() => emit("open-agent", address)),
    /** 後端啟動時自動更新了這些規則檔。 */
    sendUpdated: (files: Written[]) => act(() => emit("guide-updated", files)),
    /** 這個專案的檔案改變了。 */
    sendChanged: (name: string) => act(() => emit("project-changed", `/work/${name}`)),
    /** 有 agent 標記了變更的專案，檔案改變了；它不一定在主區。 */
    sendWorkChanged: (name: string) => act(() => emit("work-changed", `/work/${name}`)),
    /** 新版的狀態變了。 */
    sendUpdate: (state: CoreUpdateState) => act(() => emit("core-update-state", state)),
    /** flockbell 開了或結束了。 */
    sendFlockbell: (running: boolean) => act(() => emit("flockbell-running", running)),
    /** 某個 command 每一次被呼叫的參數。 */
    calls: (command: string) => calls.filter((call) => call.command === command).map((call) => call.args),
    /**
     * `menuOpen`：打開的選單不在任何一個頁面區塊裡，不檢查「內容都要在區塊裡」。
     * `rows`：這一頁有共用的清單，整列可以點，裡面還有複製鈕。
     * `labelled`：這一頁有用 `<label>` 標名稱的下拉選單或開關，這個版本的 axe 認不得，由測試自己確認名稱。
     */
    expectAccessible: async ({ menuOpen = false, rows = false, labelled = false } = {}) => {
      // 檢查要一點時間，後端的回應可能這時才到。
      const rules = { region: { enabled: !menuOpen }, "nested-interactive": { enabled: !rows }, "button-name": { enabled: !labelled } };
      const found = await act(() => axe(document.body, { rules }));
      expect(found).toHaveNoViolations();
    },
  };
}

/** 左欄的一個專案。 */
export const group = (name: string) => screen.findByRole("region", { name });
/** 專案底下的列，不含標題列與關閉按鈕。 */
export const rowsIn = (section: HTMLElement) =>
  within(section)
    .queryAllByRole("button")
    .filter((button) => button.querySelector("img, svg[role=img]"));

/** 打開專案的選單。 */
export const openMenu = async (name: string) => {
  await userEvent.click(within(await group(name)).getByRole("button", { name: `${name} 的選單` }));
  return within(await screen.findByRole("menu"));
};

/** 打開中的選單是由哪個按鈕打開的。選單開著時它對螢幕閱讀器是隱藏的，不能用名稱找。 */
export const menuButton = () => document.querySelector("button[aria-haspopup=menu][data-state=open]")!;

/** 專案選單最下面的三列。選單開著時，後面的內容對螢幕閱讀器是隱藏的。 */
type MenuLine = "＋ 預設開" | "模型" | "思考程度";
export const menuLine = (name: MenuLine) => screen.queryByRole("menuitem", { name: new RegExp(`^${name}`), hidden: true });
/** 打開其中一列的子選單。 */
export const openLine = async (name: MenuLine) => {
  await userEvent.click(await waitFor(() => menuLine(name)!));
  return within(await screen.findByRole("menu", { name: new RegExp(`^${name}`) }));
};

/** 點左欄的一列。只在左欄裡找文字，畫面上有好幾個終端機時才不會慢。 */
export const select = async (address: string) =>
  userEvent.click(await waitFor(() => within(document.querySelector("aside")!).getByText(address)));

afterEach(async () => {
  // app 卸載後，要等監聽登記好的下一拍才停止監聽，那時還會用到假的後端。
  cleanup();
  await registering;
  await new Promise((done) => setTimeout(done));
  clearMocks();
  // 提示存在套件自己的全域狀態裡，不清掉會帶到下一條測試。
  toast.dismiss();
  vi.restoreAllMocks();
});
