// 以假的 Tauri 後端打開整個 app：command 的回應由測試給，狀態用事件送進來。
import { act, cleanup, render } from "@testing-library/react";
import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { I18nProvider } from "@speclink/ui";
import { configureAxe, toHaveNoViolations } from "jest-axe";
import { afterEach, expect, vi } from "vitest";

import { App } from "../App";
import type { HerdState, Project, Row } from "../herdState";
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
  return { connection: { state: "connected", version: "0.1.23" }, projects: [], found: [], notice: null, ...extra };
}

export function openApp(initial: HerdState, commands: Record<string, (args: Args) => unknown> = {}) {
  const calls: { command: string; args: Args }[] = [];
  mockIPC(
    (command, args) => {
      calls.push({ command, args: args as Args });
      if (command === "herd_state") return initial;
      return commands[command]?.(args as Args) ?? null;
    },
    { shouldMockEvents: true },
  );
  const view = render(
    <I18nProvider locale="zh-TW" messages={APP_MESSAGES}>
      <App />
    </I18nProvider>,
  );
  return {
    /** 後端送出新的一整份狀態。 */
    send: (state: HerdState) => act(() => emit("herd-state", state)),
    /** 某個 command 每一次被呼叫的參數。 */
    calls: (command: string) => calls.filter((call) => call.command === command).map((call) => call.args),
    unmount: view.unmount,
    expectAccessible: async () => expect(await axe(document.body)).toHaveNoViolations(),
  };
}

/** 把執行環境換成 macOS；測試結束後還原。 */
export function onMac() {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
}

afterEach(async () => {
  // app 卸載後的下一拍才停止監聽事件，那時還會用到假的後端。
  cleanup();
  await new Promise((done) => setTimeout(done));
  clearMocks();
  vi.restoreAllMocks();
});
