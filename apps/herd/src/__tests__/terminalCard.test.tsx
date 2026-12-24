import { act, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { toast } from "sonner";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Connection, Doing, Row } from "../herdState";
import { fakeTerminals, listed, main, openCard } from "./fakeTerminals";
import { onMac } from "./onMac";
import { herdState, openApp, project, row, select } from "./openApp";

const button = (name: string) => main().getByRole<HTMLButtonElement>("button", { name });
const speclink = (skill: string, name: string): Doing => ({ kind: "speclink", skill, name });

afterEach(() => vi.unstubAllGlobals());

describe("終端機卡上方顯示身分與在做的變更", () => {
  it("寫出編號、做法、變更名稱與工作資料夾", async () => {
    const { app } = await openCard([
      row({ address: "t18k", agent: "codex", doing: speclink("speclink-apply", "bulk-export") }),
    ]);
    expect(main().getByRole("img", { name: "Codex" })).toBeTruthy();
    for (const text of ["t18k", "實作", "bulk-export", "/work/acme-web"]) expect(main().getByText(text)).toBeTruthy();
    await app.expectAccessible();

    await app.send(listed([row({ address: "t18k", doing: speclink("speclink-apply", "add-team-invites") })]));
    expect(main().getByText("add-team-invites")).toBeTruthy();
    expect(main().queryByText("bulk-export")).toBeNull();
    expect(app.calls("terminal_open")).toHaveLength(1);
  });

  it("沒有標籤時只寫正在做的事", async () => {
    await openCard();
    expect(main().getByText("修正登入頁的錯字")).toBeTruthy();
    expect(main().queryByText("實作")).toBeNull();
  });
});

describe("中斷 agent", () => {
  it("只在工作中時可以按；停下來之後不能再按", async () => {
    const { app } = await openCard([row()], { terminal_interrupt: () => "stopped" });
    expect(button("中斷").disabled).toBe(false);
    await userEvent.click(button("中斷"));
    expect(app.calls("terminal_interrupt")).toEqual([{ address: "t17p" }]);
    await app.send(listed([row({ state: "idle" })]));
    expect(button("中斷").disabled).toBe(true);
    expect(main().queryByRole("alert")).toBeNull();
  });

  it("等結果的時候不能再按；還沒停下來就說明，並且可以再按一次", async () => {
    let answer = (_: string) => {};
    const { app } = await openCard([row(), row({ address: "t18k" })], {
      terminal_interrupt: () => new Promise((resolve) => (answer = resolve)),
    });
    await userEvent.click(button("中斷"));
    expect(button("中斷").disabled).toBe(true);
    await act(async () => answer("stillWorking"));
    expect(main().getByRole("alert").textContent).toContain("還沒停下來");
    expect(button("中斷").disabled).toBe(false);
    await app.expectAccessible();

    await userEvent.click(button("中斷"));
    expect(main().queryByRole("alert")).toBeNull();
    // 換到別的終端機後，結果不寫在它上面。
    await select("t18k");
    await act(async () => answer("stillWorking"));
    expect(main().queryByRole("alert")).toBeNull();
  });

  it.each([
    ["stillWorking", "還沒停下來"],
    ["unknown", "看不出有沒有停下來"],
  ])("agent 停下來之後，不再說它%s", async (outcome, message) => {
    const { app } = await openCard([row()], { terminal_interrupt: () => outcome });
    await userEvent.click(button("中斷"));
    expect((await main().findByRole("alert")).textContent).toContain(message);
    await app.send(listed([row({ state: "idle" })]));
    expect(main().queryByRole("alert")).toBeNull();
    // 下一輪又開始工作時，也不拿上一輪的結果出來說。
    await app.send(listed([row()]));
    expect(main().queryByRole("alert")).toBeNull();
  });

  it.each([
    [() => "unknown", "看不出有沒有停下來"],
    [() => Promise.reject("hc 沒有回應"), "hc 沒有回應"],
  ])("看不出結果或送不出去時說明", async (terminal_interrupt, message) => {
    await openCard([row()], { terminal_interrupt });
    await userEvent.click(button("中斷"));
    expect((await main().findByRole("alert")).textContent).toContain(message);
    await userEvent.click(button("關閉說明"));
    expect(main().queryByRole("alert")).toBeNull();
  });
});

describe("在 Finder 打開 agent 的資料夾", () => {
  it("打開它目前的工作資料夾，在 worktree 裡就是 worktree", async () => {
    onMac();
    const folder = "/work/acme-web-worktrees/bulk-export";
    const { app } = await openCard([row({ folder })]);
    await userEvent.click(button("在 Finder 打開"));
    expect(app.calls("open_folder")).toEqual([{ path: folder }]);
  });

  it("打不開時和左欄一樣以提示說明；macOS 以外寫成打開資料夾", async () => {
    await openCard([row()], { open_folder: () => Promise.reject("error.notFolder") });
    await userEvent.click(button("打開資料夾"));
    expect(await screen.findByText("找不到這個資料夾")).toBeTruthy();
    expect(main().queryByRole("alert")).toBeNull();
    act(() => void toast.dismiss());
  });
});

describe("主區顯示選到的 agent 畫面", () => {
  it("還沒選任何一列：說明從左欄選一個", async () => {
    openApp(listed());
    expect(await screen.findByRole("heading", { name: "從左欄選一個 agent" })).toBeTruthy();
  });

  it("看的時候終端機結束：說明已經結束，左欄沒有選取", async () => {
    const { app, terminals } = await openCard([row(), row({ address: "t18k" })]);
    await app.send(listed([row({ address: "t18k" })]));
    expect(await screen.findByRole("heading", { name: "t17p 已經結束" })).toBeTruthy();
    expect(document.querySelector("[aria-current]")).toBeNull();
    await waitFor(() => expect(terminals.latest("t17p").closed).toBe(true));
    await app.expectAccessible();
    // 編號之後又出現時也不自己選回去。
    await app.send(listed());
    expect(document.querySelector("[aria-current]")).toBeNull();
  });

  it("程式結束的通知比清單先到：一樣說明已經結束，並關掉畫面", async () => {
    const { app, terminals } = await openCard([row(), row({ address: "t18k" })]);
    await terminals.emit("t17p", { kind: "end", reason: "ended" });
    expect(await screen.findByRole("heading", { name: "t17p 已經結束" })).toBeTruthy();
    expect(document.querySelector("[aria-current]")).toBeNull();
    expect(screen.queryByRole("region", { name: "t17p 的畫面", hidden: true })).toBeNull();
    await waitFor(() => expect(terminals.latest("t17p").closed).toBe(true));
    expect(app.calls("terminal_open")).toHaveLength(1);
  });

  const offline = (state: Connection["state"]) =>
    herdState({ connection: { state, version: null }, projects: [project("acme-web")] });

  it("hc 停了：留著最後的畫面與上方的資料，可以從這裡啟動；接回後仍選著同一列", async () => {
    const { app, terminals } = await openCard();
    await terminals.print("t17p", "最後的畫面");
    await terminals.emit("t17p", { kind: "end", reason: "lost" });
    await app.send(offline("notRunning"));
    expect(main().getByRole("status").textContent).toContain("正在重新連線");
    expect(terminals.text("t17p")).toBe("最後的畫面");
    expect(main().getByText("修正登入頁的錯字")).toBeTruthy();
    expect(button("中斷").disabled).toBe(true);
    await app.expectAccessible();
    await userEvent.click(button("啟動 hc"));
    expect(app.calls("start_core")).toHaveLength(1);

    await app.send(listed());
    expect(screen.getByRole("button", { name: / t17p / }).getAttribute("aria-current")).toBe("page");
    expect(terminals.region("t17p")).toBeTruthy();
  });

  it("版本不合或沒安裝時換成連線說明，不說終端機結束；接回後回到同一個畫面", async () => {
    const { app, terminals } = await openCard();
    await terminals.print("t17p", "最後的畫面");
    await app.send(offline("incompatible"));
    expect(screen.getByRole("heading", { name: "hc 和 Speclink Herd 的版本不合" })).toBeTruthy();
    expect(main().queryByRole("region")).toBeNull();
    await app.send(listed());
    expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
    expect(terminals.text("t17p")).toBe("最後的畫面");
  });

  it("把專案移出清單時，不說它的終端機結束了", async () => {
    const terminals = fakeTerminals();
    const both = [project("acme-web", [row()]), project("acme-api")];
    const app = openApp(herdState({ projects: both }), terminals.commands);
    await select("t17p");
    await app.send(herdState({ projects: [project("acme-api")] }));
    expect(screen.getByRole("heading", { name: "從左欄選一個 agent" })).toBeTruthy();
  });

  it("移出裡層的專案後，終端機改列在外層底下：仍選著它，結束時照樣說明", async () => {
    const terminals = fakeTerminals();
    const outer = (rows: Row[]) => project("acme", rows);
    const app = openApp(herdState({ projects: [outer([]), project("acme/apps/web", [row()])] }), terminals.commands);
    await select("t17p");
    await terminals.ready("t17p");
    await app.send(herdState({ projects: [outer([row()])] }));
    expect(screen.getByRole("button", { name: / t17p / }).getAttribute("aria-current")).toBe("page");
    expect(app.calls("terminal_open")).toHaveLength(1);
    await app.send(herdState({ projects: [outer([])] }));
    expect(screen.getByRole("heading", { name: "t17p 已經結束" })).toBeTruthy();
  });
});
