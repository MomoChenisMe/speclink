import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { herdState, openApp, project, row } from "./openApp";

const listed = (rows = [row()]) => herdState({ projects: [project("acme-web", rows)] });
const main = () => within(screen.getByRole("main"));
const select = async (address: string) =>
  userEvent.click(await screen.findByRole("button", { name: new RegExp(` ${address} `) }));

afterEach(() => vi.useRealTimers());

describe("主區顯示選到的 agent 畫面", () => {
  it("還沒選任何一列：說明從左欄選一個", async () => {
    openApp(listed());
    expect(await screen.findByRole("heading", { name: "從左欄選一個 agent" })).toBeTruthy();
  });

  it("點左欄的一列：寫出編號、正在做的事與工作資料夾，下方是它的畫面", async () => {
    const app = openApp(listed(), { read_last_lines: () => "$ npm test\n<b>3 passed</b>" });
    await select("t17p");
    const screenText = await main().findByRole("region", { name: "t17p 的畫面" });
    // 終端機的文字只當純文字顯示。
    await waitFor(() => expect(screenText.textContent).toBe("$ npm test\n<b>3 passed</b>"));
    expect(main().getByRole("img", { name: "Claude Code" })).toBeTruthy();
    expect(main().getByText("t17p")).toBeTruthy();
    expect(main().getByText("修正登入頁的錯字")).toBeTruthy();
    expect(main().getByText("/work/acme-web")).toBeTruthy();
    expect(screen.getByRole("button", { name: / t17p / }).getAttribute("aria-current")).toBe("page");
    expect(app.calls("read_last_lines")[0]).toEqual({ address: "t17p" });
    await app.expectAccessible();
  });

  it("每 2 秒更新一次；視窗隱藏時停止，回到前景立刻更新", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    let reads = 0;
    const app = openApp(listed(), { read_last_lines: () => `第 ${(reads += 1)} 次` });
    const item = await screen.findByRole("button", { name: / t17p / });
    fireEvent.click(item);
    await screen.findByText("第 1 次");
    await act(() => vi.advanceTimersByTimeAsync(2000));
    expect(screen.getByText("第 2 次")).toBeTruthy();

    const hidden = vi.spyOn(document, "hidden", "get").mockReturnValue(true);
    await act(() => vi.advanceTimersByTimeAsync(10_000));
    expect(app.calls("read_last_lines")).toHaveLength(2);

    hidden.mockReturnValue(false);
    fireEvent(document, new Event("visibilitychange"));
    expect(await screen.findByText("第 3 次")).toBeTruthy();
  });

  it("上一次還沒讀完時不再送出", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const app = openApp(listed(), { read_last_lines: () => new Promise(() => {}) });
    fireEvent.click(await screen.findByRole("button", { name: / t17p / }));
    await act(() => vi.advanceTimersByTimeAsync(10_000));
    expect(app.calls("read_last_lines")).toHaveLength(1);
  });

  it("換一列之後不顯示上一列的畫面", async () => {
    let slow = (_: string) => {};
    const app = openApp(listed([row(), row({ address: "t18k" })]), {
      read_last_lines: ({ address }) =>
        address === "t17p" ? new Promise<string>((resolve) => (slow = resolve)) : "t18k 的輸出",
    });
    await select("t17p");
    await waitFor(() => expect(app.calls("read_last_lines")).toHaveLength(1));
    await select("t18k");
    await screen.findByText("t18k 的輸出");
    await act(async () => slow("t17p 的輸出"));
    expect(screen.queryByText("t17p 的輸出")).toBeNull();
  });

  it("看的時候終端機結束：說明已經結束，左欄沒有選取", async () => {
    const app = openApp(listed([row(), row({ address: "t18k" })]), { read_last_lines: () => "hi" });
    await select("t17p");
    await app.send(listed([row({ address: "t18k" })]));
    expect(await screen.findByRole("heading", { name: "t17p 已經結束" })).toBeTruthy();
    expect(document.querySelector("[aria-current]")).toBeNull();
    await app.expectAccessible();
    // 編號之後又出現時也不自己選回去。
    await app.send(listed());
    expect(document.querySelector("[aria-current]")).toBeNull();
  });

  it("斷線時顯示連線說明，不說終端機結束；接回後仍選著同一列", async () => {
    const app = openApp(listed(), { read_last_lines: () => "hi" });
    await select("t17p");
    await app.send(herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] }));
    expect(screen.getByRole("heading", { name: "hc 沒在執行" })).toBeTruthy();
    await app.send(listed());
    expect(screen.getByRole("button", { name: / t17p / }).getAttribute("aria-current")).toBe("page");
    expect(await main().findByText("hi")).toBeTruthy();
  });

  it("把專案移出清單時，不說它的終端機結束了", async () => {
    const both = [project("acme-web", [row()]), project("acme-api")];
    const app = openApp(herdState({ projects: both }), { read_last_lines: () => "hi" });
    await select("t17p");
    await app.send(herdState({ projects: [project("acme-api")] }));
    expect(screen.getByRole("heading", { name: "從左欄選一個 agent" })).toBeTruthy();
  });

  it("移出裡層的專案後，終端機改列在外層底下：仍選著它，結束時照樣說明", async () => {
    const outer = (rows: Row[]) => project("acme", rows);
    const app = openApp(herdState({ projects: [outer([]), project("acme/apps/web", [row()])] }), {
      read_last_lines: () => "hi",
    });
    await select("t17p");
    await app.send(herdState({ projects: [outer([row()])] }));
    expect(screen.getByRole("button", { name: / t17p / }).getAttribute("aria-current")).toBe("page");
    await app.send(herdState({ projects: [outer([])] }));
    expect(screen.getByRole("heading", { name: "t17p 已經結束" })).toBeTruthy();
  });

  it("讀不到畫面時說出原因", async () => {
    openApp(listed(), { read_last_lines: () => Promise.reject("hc 沒有回應") });
    await select("t17p");
    expect((await screen.findByRole("alert")).textContent).toContain("hc 沒有回應");
  });
});
