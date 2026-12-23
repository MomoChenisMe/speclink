// 以假的 Tauri 後端打開整個 app：command 的回應由測試給，狀態用事件送進來。
import { act, cleanup, render, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { invoke } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { I18nProvider } from "@speclink/ui";
import { configureAxe, toHaveNoViolations } from "jest-axe";
import { afterEach, expect, vi } from "vitest";

import { App } from "../App";
import type { AppSettings } from "../appSettings";
import type { AgentStatus, GuideStatus, Written } from "../guide";
import type { AgentId, HerdState, Project, Row } from "../herdState";
import { APP_MESSAGES } from "../i18n/messages";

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
    doing: { kind: "text", text: "修正登入頁的錯字" },
    folder: "/work/acme-web",
    created: 1,
    ...extra,
  };
}

export function project(name: string, rows: Row[] = [], extra: Partial<Project> = {}): Project {
  return { path: `/work/${name}`, name, missing: false, rows, ...extra };
}

export function herdState(extra: Partial<HerdState> = {}): HerdState {
  return { connection: { state: "connected", version: "0.1.23" }, projects: [], found: [], notice: null, reading: false, ...extra };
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

/** 測試沒有指定時，後端的回應。 */
const DEFAULTS: Record<string, (args: Args) => unknown> = {
  guide_status: () => guideStatus(),
  "plugin:app|version": () => "0.24.0",
};

/** 登記監聽還要多久。 */
let registering = Promise.resolve();

export function openApp(
  initial: HerdState,
  commands: Record<string, (args: Args) => unknown> = {},
  settings: AppSettings = { backup: null },
) {
  const calls: { command: string; args: Args }[] = [];
  mockIPC(
    (command, args) => {
      calls.push({ command, args: args as Args });
      if (command === "herd_state") return initial;
      return (commands[command] ?? DEFAULTS[command])?.(args as Args) ?? null;
    },
    { shouldMockEvents: true },
  );
  // 真正的後端登記監聽要一點時間。假的立刻完成，會看不出「還沒開始聽就去讀」的錯。
  const internals = (window as unknown as { __TAURI_INTERNALS__: { invoke: typeof invoke } }).__TAURI_INTERNALS__;
  const answer = internals.invoke;
  internals.invoke = async (command, args, ...rest) => {
    const slow = command === "plugin:event|listen" && (args as Args).event === "guide-updated";
    if (slow) await (registering = new Promise((done) => setTimeout(done, 20)));
    return answer(command, args, ...rest);
  };
  render(
    <I18nProvider locale="zh-TW" messages={APP_MESSAGES}>
      <App settings={settings} />
    </I18nProvider>,
  );
  return {
    /** 後端送出新的一整份狀態。 */
    send: (state: HerdState) => act(() => emit("herd-state", state)),
    /** 後端啟動時自動更新了這些規則檔。 */
    sendUpdated: (files: Written[]) => act(() => emit("guide-updated", files)),
    /** 某個 command 每一次被呼叫的參數。 */
    calls: (command: string) => calls.filter((call) => call.command === command).map((call) => call.args),
    expectAccessible: async () => expect(await axe(document.body)).toHaveNoViolations(),
  };
}

/** 點左欄的一列。只在左欄裡找文字，畫面上有好幾個終端機時才不會慢。 */
export const select = async (address: string) =>
  userEvent.click(await waitFor(() => within(document.querySelector("aside")!).getByText(address)));

/** 把執行環境換成 macOS；測試結束後還原。 */
export function onMac() {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
}

afterEach(async () => {
  // app 卸載後，要等監聽登記好的下一拍才停止監聽，那時還會用到假的後端。
  cleanup();
  await registering;
  await new Promise((done) => setTimeout(done));
  clearMocks();
  vi.restoreAllMocks();
});
