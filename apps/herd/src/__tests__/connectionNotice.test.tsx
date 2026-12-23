import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

import type { Connection } from "../herdState";
import { herdState, openApp, project } from "./openApp";

const INSTALL = "curl -fsSL https://releases.herdr.dev/core/install.sh | sh";

const openWith = (connection: Connection, commands = {}) =>
  openApp(herdState({ connection, projects: [project("acme-web")] }), commands);

const heading = (name: string) => screen.findByRole("heading", { name });
const buttons = () => within(screen.getByRole("main")).queryAllByRole("button");

describe("連不上時說明原因與下一步", () => {
  it("沒有安裝 hc：顯示官方的安裝指令，複製後剪貼簿裡是那一行", async () => {
    const user = userEvent.setup();
    const app = openWith({ state: "notInstalled", version: null });
    await heading("這台電腦還沒安裝 hc");
    expect(screen.getByText(INSTALL)).toBeTruthy();
    await app.expectAccessible();
    await user.click(screen.getByRole("button", { name: "複製安裝指令" }));
    expect(await navigator.clipboard.readText()).toBe(INSTALL);
  });

  it("沒在執行：有啟動按鈕，不會自己啟動", async () => {
    const app = openWith({ state: "notRunning", version: null });
    await heading("hc 沒在執行");
    expect(app.calls("start_core")).toEqual([]);
    await app.expectAccessible();
    await userEvent.click(screen.getByRole("button", { name: "啟動 hc" }));
    expect(app.calls("start_core")).toHaveLength(1);
  });

  it("啟動失敗：顯示 hc 回報的錯誤，按鈕恢復可以按", async () => {
    let fail = (_: string) => {};
    openWith(
      { state: "notRunning", version: null },
      { start_core: () => new Promise((_, reject) => (fail = reject)) },
    );
    const start = (await screen.findByRole("button", { name: "啟動 hc" })) as HTMLButtonElement;
    await userEvent.click(start);
    expect(start.disabled).toBe(true);
    fail("socket already in use");
    expect((await screen.findByRole("alert")).textContent).toContain("socket already in use");
    expect(start.disabled).toBe(false);
  });

  it("版本不合：寫出 hc 的版本與更新指令", async () => {
    const app = openWith({ state: "incompatible", version: "0.9.0" });
    await heading("hc 和 Speclink Herd 的版本不合");
    expect(screen.getByText(/0\.9\.0/)).toBeTruthy();
    expect(screen.getByText("hc update")).toBeTruthy();
    expect(screen.getByRole("button", { name: "複製更新指令" })).toBeTruthy();
    await app.expectAccessible();
  });

  it("版本不合但不知道是哪一版：不寫版本", async () => {
    openWith({ state: "incompatible", version: null });
    await heading("hc 和 Speclink Herd 的版本不合");
    expect(screen.queryByText(/這台電腦上的 hc 是/)).toBeNull();
    expect(screen.getByText("hc update")).toBeTruthy();
  });

  it("不支援的平台：沒有按鈕", async () => {
    const app = openWith({ state: "unsupportedPlatform", version: null });
    await heading("這個平台還不支援");
    expect(buttons()).toEqual([]);
    await app.expectAccessible();
  });

  it("連上之後說明消失，不需要重開 app", async () => {
    const app = openWith({ state: "notInstalled", version: null });
    await heading("這台電腦還沒安裝 hc");
    await app.send(herdState({ projects: [project("acme-web")] }));
    await waitFor(() => expect(screen.queryByText(INSTALL)).toBeNull());
  });
});
