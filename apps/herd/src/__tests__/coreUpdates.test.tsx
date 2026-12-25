import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { CoreUpdateState } from "../coreUpdate";
import { UNTIL_CLOSED } from "../showError";
import { openCard } from "./fakeTerminals";
import { coreUpdate, herdState, openApp, openMenu, project, row } from "./openApp";

beforeEach(() => localStorage.clear());
afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

const working = herdState({ projects: [project("acme-web", [row()])] });
const stopped = herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] });
const nextGeneration = coreUpdate({ kind: "needsNewerHerd", latest: "0.2.0" });
const managedBy = (installedBy: string, command: string | null = null) =>
  coreUpdate({ kind: "managed", installedBy, command });

/** 打開 app，後端目前的更新狀態是 `state`。 */
const openWith = (state: CoreUpdateState, commands = {}, herd = working) =>
  openApp(herd, { core_update_state: () => state, ...commands });

const column = () => screen.findByRole("complementary");
const notice = async (name: string | RegExp) => within(await column()).findByRole("button", { name });
const dialog = () => screen.findByRole("alertdialog");
const noDialog = () => waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
const button = (name: string, inside: HTMLElement) => within(inside).queryByRole("button", { name }) as HTMLButtonElement | null;

async function openNotice(name: string | RegExp = "hc 0.1.24 可以更新") {
  await userEvent.click(await notice(name));
  return dialog();
}

/** 打開設定的「更新」頁，回傳頁面的內容（不含左欄的分類）。 */
async function openPage() {
  await userEvent.click(await notice("設定"));
  const categories = screen.getByRole("navigation", { name: "設定分類" });
  await userEvent.click(within(categories).getByRole("button", { name: /^更新/ }));
  await screen.findByRole("heading", { level: 2, name: "更新" });
  return screen.getByRole("main");
}

/** 還沒有結果的動作：測試決定它什麼時候完成。更新完成時的結果是換成了哪一版。 */
function pending() {
  let done!: (version?: string) => void;
  let fail!: (reason: string) => void;
  const promise = new Promise<string | undefined>((resolve, reject) => ([done, fail] = [resolve, reject]));
  return { promise, done, fail };
}

describe("有新版時在左欄下方提示", () => {
  it.each([
    ["可以直接更新", coreUpdate(), /^hc 0\.1\.24 可以更新$/],
    ["由套件管理程式安裝", managedBy("homebrew", "brew upgrade herdr-core"), /^hc 0\.1\.24 可以更新$/],
    ["新版不相容", nextGeneration, /^hc 0\.2\.0 推出了\s+要先更新 Speclink Herd$/],
    ["等太久，還在背景更新", coreUpdate({ kind: "overdue" }), /^hc 更新中…$/],
  ])("%s：在設定的下面多一行", async (_, state, name) => {
    const app = openWith(state);
    await notice(name);
    const names = within(await column()).getAllByRole("button").map((item) => item.textContent);
    expect(names[names.length - 2]).toBe("設定");
    expect(names[names.length - 1]).toMatch(name);
    await app.expectAccessible();
  });

  // 更新中的對話框蓋在前面，後面的左欄讀不到，只能直接看文字。
  it("更新中：這一行說正在更新", async () => {
    openWith(coreUpdate({ kind: "updating" }));
    await dialog();
    expect(screen.getByRole("complementary", { hidden: true }).textContent).toMatch(/設定\s*hc 更新中…$/);
  });

  it.each([
    ["沒連上", coreUpdate({ kind: "notConnected", current: null })],
    ["還沒檢查", coreUpdate({ kind: "notChecked", latest: null, notes: null, checkedAt: 0 })],
    ["已經是最新", coreUpdate({ kind: "upToDate", current: "0.1.24" })],
    ["略過了這一版", coreUpdate({ skipped: true })],
    ["檢查失敗", coreUpdate({ kind: "upToDate", lastError: "error.releaseUnreachable" })],
  ])("%s：沒有提示，也沒有跳出通知", async (_, state) => {
    const app = openWith(state);
    await app.sendUpdate(state);
    const names = within(await column()).getAllByRole("button").map((item) => item.textContent);
    expect(names[names.length - 1]).toBe("設定");
    expect(document.body.textContent).not.toContain("連不到");
  });

  it("按下去：看到兩個版本、更新說明，以及按之前要知道的事", async () => {
    const app = openWith(coreUpdate());
    const opened = await openNotice();
    expect(within(opened).getByRole("heading").textContent).toBe("hc 0.1.24 可以更新");
    expect(opened.textContent).toContain("現在是 0.1.23");
    expect(opened.textContent).toContain("agent 會繼續執行，畫面會短暫重新連線");
    expect(within(opened).getByRole("region", { name: "更新說明" }).textContent).toContain("更快了。 (#429)");
    await app.expectAccessible();
    await userEvent.click(button("稍後", opened)!);
    await noDialog();
    expect(app.calls("update_core")).toEqual([]);
    expect(app.calls("skip_core_update")).toEqual([]);
  });

  it("略過這一版：提示消失，設定頁仍看得到，下一版再提示", async () => {
    const app = openWith(coreUpdate());
    await userEvent.click(button("略過這一版", await openNotice())!);
    await noDialog();
    expect(app.calls("skip_core_update")).toEqual([{ version: "0.1.24" }]);
    await app.sendUpdate(coreUpdate({ skipped: true }));
    expect(button("hc 0.1.24 可以更新", await column())).toBeNull();
    const page = await openPage();
    expect(page.textContent).toContain("0.1.24");
    expect(page.textContent).toContain("已略過這一版");
    expect(button("略過這一版", page)).toBeNull();
    await app.sendUpdate(coreUpdate({ latest: "0.1.25" }));
    await userEvent.keyboard("{Escape}");
    await notice("hc 0.1.25 可以更新");
  });

  it("略過沒有存成：說明原因，對話框留著", async () => {
    openWith(coreUpdate(), { skip_core_update: () => Promise.reject("error.settingsUnreadable") });
    const opened = await openNotice();
    await userEvent.click(button("略過這一版", opened)!);
    await screen.findByText("設定檔讀不出來，這次沒有更動它");
    expect(screen.queryByRole("alertdialog")).toBe(opened);
  });
});

/** 右下角的提示卡。 */
const card = () => document.querySelector<HTMLElement>("[data-sonner-toast][data-dismissible=false]:not([data-removed=true])");
const shownCard = () => waitFor(() => card() ?? Promise.reject(new Error("沒有提示卡")));
const noCard = () => waitFor(() => expect(card()).toBeNull());
const press = async (name: string) => userEvent.click(button(name, await shownCard())!);

describe("有新版時右下角的提示卡", () => {
  it.each([
    [
      "可以直接更新",
      coreUpdate(),
      ["hc 0.1.24 可以更新", "現在是 0.1.23。更新時 agent 和終端機都不會中斷，畫面會短暫重新連線。"],
      ["更新", "改了什麼", "知道了"],
    ],
    [
      "用 Homebrew 安裝",
      managedBy("homebrew", "brew upgrade herdr-core"),
      ["hc 0.1.24 可以更新", "現在是 0.1.23，要用原本的安裝方式更新。"],
      ["改了什麼", "知道了"],
    ],
    ["新版不相容", nextGeneration, ["hc 0.2.0 推出了", "要先更新 Speclink Herd。"], ["改了什麼", "知道了"]],
  ])("%s：寫出版本與原因，焦點不動", async (_, state, lines, names) => {
    const app = openWith(state);
    const before = document.activeElement;
    const shown = await shownCard();
    expect(["title", "description"].map((part) => shown.querySelector(`[data-${part}]`)!.textContent)).toEqual([
      lines[0],
      lines[1] + names.join(""),
    ]);
    expect(within(shown).getAllByRole("button").map((one) => one.textContent)).toEqual(names);
    expect(document.activeElement).toBe(before);
    await app.expectAccessible();
  });

  it.each([
    ["已經是最新", coreUpdate({ kind: "upToDate" })],
    ["略過了這一版", coreUpdate({ skipped: true })],
    ["已經在更新", coreUpdate({ kind: "updating" })],
    ["等太久，還在背景更新", coreUpdate({ kind: "overdue" })],
  ])("%s：沒有提示卡", async (_, state) => {
    openWith(state);
    await column();
    expect(card()).toBeNull();
  });

  it("從卡片更新：直接開始並顯示進度，完成後卡片與左欄那一行都不見", async () => {
    const updating = pending();
    const app = openWith(coreUpdate(), { update_core: () => updating.promise });
    await press("更新");
    expect(within(await dialog()).getByRole("status").textContent).toContain("正在更新到 0.1.24");
    expect(app.calls("update_core")).toHaveLength(1);
    await noCard();
    await app.sendUpdate(coreUpdate({ kind: "upToDate", current: "0.1.24" }));
    updating.done("0.1.24");
    await noDialog();
    await screen.findByText("hc 已更新到 0.1.24");
    expect(card()).toBeNull();
    expect(button("hc 0.1.24 可以更新", await column())).toBeNull();
  });

  it("改了什麼：打開更新說明，卡片等它關閉才再出現", async () => {
    const app = openWith(coreUpdate({ notes: "- 修好捲動" }));
    await press("改了什麼");
    const opened = await dialog();
    expect(within(opened).getByText("修好捲動")).toBeTruthy();
    await noCard();
    await userEvent.click(button("稍後", opened)!);
    await noDialog();
    await shownCard();
    expect(app.calls("update_core")).toEqual([]);
  });

  it("知道了：重開 app 也沒有卡片，左欄那一行還在；又出了一版時再出現一次", async () => {
    const app = openWith(coreUpdate());
    await press("知道了");
    await noCard();
    expect(app.calls("skip_core_update")).toEqual([]);
    cleanup();

    const again = openWith(coreUpdate());
    await notice("hc 0.1.24 可以更新");
    expect(card()).toBeNull();
    await again.sendUpdate(coreUpdate({ latest: "0.1.25" }));
    expect((await shownCard()).textContent).toContain("hc 0.1.25 可以更新");
  });

  it("知道了：設定的「更新」旁仍有圓點", async () => {
    openWith(coreUpdate());
    await press("知道了");
    await noCard();
    await openPage();
    const categories = within(screen.getByRole("navigation", { name: "設定分類" }));
    expect(categories.getByRole("img", { name: "有新版" }).closest("button")!.textContent).toBe("更新");
  });

  it("沒有地方可以記住「知道了」：這次照樣收起來", async () => {
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("denied");
    });
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("denied");
    });
    openWith(coreUpdate());
    await press("知道了");
    await noCard();
    await notice("hc 0.1.24 可以更新");
  });

  it("略過這一版：卡片跟著左欄那一行一起收起", async () => {
    const app = openWith(coreUpdate());
    await press("改了什麼");
    await userEvent.click(button("略過這一版", await dialog())!);
    await app.sendUpdate(coreUpdate({ skipped: true }));
    await noDialog();
    await noCard();
    expect(button("hc 0.1.24 可以更新", await column())).toBeNull();
  });

  it("留到使用者按下按鈕：不會自己消失，沒有另外的關閉鈕，其他對話框開著時藏起來", async () => {
    openWith(coreUpdate());
    const toast = await shownCard();
    expect(toast.querySelector("[data-close-button]")).toBeNull();
    // jsdom 不套用樣式；藏起來的規則和其他常駐的通知是同一條。
    expect(toast.className).toContain(UNTIL_CLOSED.className);
  });

  it("正在和 agent 工作：卡片在終端機那張卡的右下角，打的字照樣送進終端機", async () => {
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
      const isTerminal = this.matches("[data-drop-zone=terminal]");
      return new DOMRect(0, 0, isTerminal ? window.innerWidth - 400 : 0, isTerminal ? window.innerHeight - 32 : 0);
    });
    const { app, input, terminals } = await openCard([row()], { core_update_state: () => coreUpdate({ kind: "upToDate" }) });
    const corner = () => {
      const { style } = document.querySelector<HTMLElement>("[data-sonner-toaster]")!;
      return [style.getPropertyValue("--offset-right"), style.getPropertyValue("--offset-bottom")];
    };
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    await app.sendUpdate(coreUpdate());
    await shownCard();
    expect(corner()).toEqual(["408px", "40px"]);
    await userEvent.keyboard("ok");
    expect(input()).toBe("ok");
    // 離開終端機之後回到視窗的角落。
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    expect(corner()).toEqual(["16px", "16px"]);
  });

  it("正在終端機裡打字時按卡片的任何地方：焦點不動，接著打的字照樣送進終端機", async () => {
    const { input } = await openCard([row()], { core_update_state: () => coreUpdate() });
    const shown = await shownCard();
    for (const part of [shown, ...shown.querySelectorAll("[data-title], [data-description]")]) await userEvent.click(part);
    await userEvent.keyboard("ok");
    await press("知道了");
    await noCard();
    await userEvent.keyboard("!");
    expect(input()).toBe("ok!");
  });

  it("正在終端機裡打字時按「改了什麼」：關閉說明之後焦點回到終端機", async () => {
    const { input, terminals } = await openCard([row()], { core_update_state: () => coreUpdate() });
    await press("改了什麼");
    await userEvent.click(button("稍後", await dialog())!);
    await noDialog();
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    await userEvent.keyboard("ok");
    expect(input()).toBe("ok");
  });

  it("別的通知出現時先蓋住卡片，那一則關掉之後卡片再回來", async () => {
    openWith(coreUpdate(), {}, herdState({ projects: [project("acme-web", [row()]), project("acme-api")] }));
    const shown = await shownCard();
    await userEvent.click((await openMenu("acme-api")).getByRole("menuitem", { name: "移出清單" }));
    await screen.findByText("已把 acme-api 移出清單");
    await waitFor(() => expect(shown.dataset.visible).toBe("false"));
    await userEvent.click(screen.getByRole("button", { name: "關閉通知" }));
    await waitFor(() => expect(shown.dataset.visible).toBe("true"));
    expect(card()).toBe(shown);
  });
});

describe("使用者按了才更新", () => {
  it("更新中：對話框不能關閉，也按不到後面的「啟動 hc」；做完後自己關閉", async () => {
    const updating = pending();
    const app = openWith(coreUpdate(), { update_core: () => updating.promise });
    const opened = await openNotice();
    await userEvent.click(button("更新", opened)!);
    await app.sendUpdate(coreUpdate({ kind: "updating" }));
    // 核心重新啟動時會斷線一次。
    await app.send(stopped);
    await app.sendUpdate(coreUpdate({ kind: "updating", current: null }));
    expect(screen.getByRole("button", { name: "啟動 hc", hidden: true })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "啟動 hc" })).toBeNull();
    expect(within(opened).getByRole("status").textContent).toContain("正在更新到 0.1.24");
    expect(within(opened).getAllByRole("button").every((item) => (item as HTMLButtonElement).disabled)).toBe(true);
    await userEvent.keyboard("{Escape}");
    for (let press = 0; press < 6; press += 1) {
      await userEvent.tab();
      expect(opened.contains(document.activeElement)).toBe(true);
    }
    expect(screen.queryByRole("alertdialog")).toBe(opened);
    await app.expectAccessible();
    expect(app.calls("start_core")).toEqual([]);

    await app.send(working);
    // 上次檢查之後官方又出了一版，裝的是它。
    await app.sendUpdate(coreUpdate({ kind: "upToDate", current: "0.1.25" }));
    updating.done("0.1.25");
    await noDialog();
    await screen.findByText("hc 已更新到 0.1.25");
    expect(app.calls("update_core")).toHaveLength(1);
  });

  it("更新失敗：寫出原因，可以再試一次，也可以關閉", async () => {
    let tries = 0;
    const app = openWith(coreUpdate(), {
      update_core: () => ((tries += 1) === 1 ? Promise.reject("download interrupted") : Promise.reject("error.updateNoChange")),
    });
    const opened = await openNotice();
    await userEvent.click(button("更新", opened)!);
    expect((await within(opened).findByRole("alert")).textContent).toContain("download interrupted");
    await app.expectAccessible();
    await userEvent.click(button("更新", opened)!);
    await waitFor(() => expect(within(opened).getByRole("alert").textContent).toContain("執行中的 hc 還是原本的版本"));
    expect(app.calls("update_core")).toHaveLength(2);
    await userEvent.click(button("稍後", opened)!);
    await noDialog();
    // 再打開時不留著上次的失敗。
    expect(within(await openNotice()).queryByRole("alert")).toBeNull();
  });

  /** 按了「更新」，等太久，對話框不再擋住畫面。 */
  async function overdue() {
    const updating = pending();
    const app = openWith(coreUpdate(), { update_core: () => updating.promise });
    const opened = await openNotice();
    await userEvent.click(button("更新", opened)!);
    await app.sendUpdate(coreUpdate({ kind: "updating" }));
    await app.sendUpdate(coreUpdate({ kind: "overdue" }));
    return { app, updating, opened };
  }

  it("等太久：說明它還在進行，不說沒有完成；對話框可以關閉", async () => {
    const { app, opened } = await overdue();
    expect(within(opened).getByRole("heading").textContent).toBe("hc 還沒更新完");
    expect(opened.textContent).toContain("還在背景進行");
    expect(within(opened).queryByRole("alert")).toBeNull();
    expect(within(opened).getAllByRole("button").map((item) => item.textContent)).toEqual(["關閉"]);
    await app.expectAccessible();
    await userEvent.click(button("關閉", opened)!);
    await noDialog();
    await userEvent.click(await notice("hc 更新中…"));
    expect((await dialog()).textContent).toContain("還在背景進行");
  });

  it("等太久之後它自己做完：對話框關閉，說出換成了哪一版", async () => {
    const { app, updating } = await overdue();
    await app.sendUpdate(coreUpdate({ kind: "upToDate", current: "0.1.24" }));
    updating.done("0.1.24");
    await screen.findByText("hc 已更新到 0.1.24");
    await noDialog();
  });

  it("等太久之後才失敗：開著的對話框換成真正的原因，可以再試一次", async () => {
    const { app, updating, opened } = await overdue();
    await app.sendUpdate(coreUpdate());
    updating.fail("download interrupted");
    expect((await within(opened).findByRole("alert")).textContent).toContain("download interrupted");
    expect(opened.textContent).not.toContain("還在背景進行");
    expect(button("更新", opened)?.disabled).toBe(false);
  });

  it("等太久、關掉之後才失敗：設定頁與再打開的對話框都寫出原因", async () => {
    const { app, updating, opened } = await overdue();
    await userEvent.click(button("關閉", opened)!);
    await noDialog();
    await app.sendUpdate(coreUpdate());
    updating.fail("download interrupted");
    const page = await openPage();
    await within(page).findByText(/更新沒有完成：download interrupted/);
    expect(screen.queryByRole("alertdialog")).toBeNull();
    await app.expectAccessible();
    await userEvent.click(screen.getByRole("button", { name: "離開設定" }));
    expect(within(await openNotice()).getByRole("alert").textContent).toContain("download interrupted");
  });

  it("失敗之後自己在終端機更新了：下一次出新版時，不再提上一次的失敗", async () => {
    const { app, updating, opened } = await overdue();
    await userEvent.click(button("關閉", opened)!);
    await noDialog();
    await app.sendUpdate(coreUpdate());
    updating.fail("download interrupted");
    const page = await openPage();
    await within(page).findByText(/更新沒有完成/);
    await app.sendUpdate(coreUpdate({ kind: "upToDate", current: "0.1.24" }));
    await app.sendUpdate(coreUpdate({ current: "0.1.24", latest: "0.1.25" }));
    expect(page.textContent).toContain("hc 0.1.25 可以更新");
    expect(page.textContent).not.toContain("更新沒有完成");
  });

  it("更新程式結束了但 hc 還沒回來：不說沒有換；回來之後不再留著這段說明", async () => {
    const app = openWith(coreUpdate(), { update_core: () => Promise.reject("error.updateNotBack") });
    const opened = await openNotice();
    await userEvent.click(button("更新", opened)!);
    const alert = await within(opened).findByRole("alert");
    expect(alert.textContent).toContain("等不到 hc 回來");
    expect(alert.textContent).not.toContain("原本的版本");
    await app.sendUpdate(coreUpdate({ kind: "upToDate", current: "0.1.24" }));
    expect(within(opened).queryByRole("alert")).toBeNull();
    expect(opened.textContent).toContain("已經是最新");
    await userEvent.click(button("關閉", opened)!);
    await noDialog();
  });

  it("從設定頁按更新：打開同一個對話框，顯示進行中", async () => {
    const updating = pending();
    const app = openWith(coreUpdate(), { update_core: () => updating.promise });
    const page = await openPage();
    expect(page.textContent).toContain("agent 會繼續執行，畫面會短暫重新連線");
    await userEvent.click(button("更新", page)!);
    const opened = await dialog();
    await app.sendUpdate(coreUpdate({ kind: "updating" }));
    expect(within(opened).getByRole("status").textContent).toContain("正在更新到 0.1.24");
    for (let press = 0; press < 3; press += 1) {
      await userEvent.tab();
      expect(opened.contains(document.activeElement)).toBe(true);
    }
    updating.fail("download interrupted");
    await app.sendUpdate(coreUpdate());
    expect((await within(opened).findByRole("alert")).textContent).toContain("download interrupted");
  });
});

describe("不能直接更新的時候", () => {
  it.each([
    ["Homebrew", managedBy("homebrew", "brew upgrade herdr-core"), "用 Homebrew 安裝", "brew upgrade herdr-core"],
    ["mise", managedBy("mise", "mise upgrade herdr-core"), "用 mise 安裝", "mise upgrade herdr-core"],
    ["Nix", managedBy("nix"), "請改自己的 Nix 設定來更新", null],
    ["不認得的名稱", managedBy("pacman"), "由 pacman 安裝，請用原本的安裝方式更新", null],
  ])("%s：說明怎麼更新，沒有「更新」按鈕", async (_, state, text, command) => {
    const user = userEvent.setup();
    const app = openWith(state);
    const opened = await openNotice();
    expect(opened.textContent).toContain(text);
    expect(button("更新", opened)).toBeNull();
    const copy = button("複製更新指令", opened);
    if (command) {
      await user.click(copy!);
      expect(await navigator.clipboard.readText()).toBe(command);
    } else {
      expect(copy).toBeNull();
    }
    await app.expectAccessible();
    await user.click(button("稍後", opened)!);
    await noDialog();
    const page = await openPage();
    expect(page.textContent).toContain(text);
    expect(button("更新", page)).toBeNull();
  });

  it("新版不相容：要先更新 Speclink Herd，兩個地方都沒有「更新」按鈕", async () => {
    const app = openWith(nextGeneration);
    const opened = await openNotice(/hc 0\.2\.0 推出了/);
    expect(opened.textContent).toContain("要先更新 Speclink Herd");
    expect(button("更新", opened)).toBeNull();
    await app.expectAccessible();
    await userEvent.click(button("稍後", opened)!);
    await noDialog();
    const page = await openPage();
    expect(page.textContent).toContain("要先更新 Speclink Herd");
    expect(button("更新", page)).toBeNull();
    expect(app.calls("update_core")).toEqual([]);
  });
});

describe("有新版時標示設定的「更新」分類", () => {
  const marked = async () => {
    await userEvent.click(await notice("設定"));
    const categories = screen.getByRole("navigation", { name: "設定分類" });
    const news = within(categories).queryAllByRole("img", { name: "有新版" });
    return news.map((dot) => dot.closest("button")!.textContent);
  };

  it.each([
    ["有新版：只有「更新」有圓點", coreUpdate(), ["更新"]],
    ["略過之後：沒有圓點", coreUpdate({ skipped: true }), []],
    ["已經是最新：沒有圓點", coreUpdate({ kind: "upToDate" }), []],
    ["還在背景更新：有圓點", coreUpdate({ kind: "overdue" }), ["更新"]],
  ])("%s", async (_, state, expected) => {
    const app = openWith(state);
    expect(await marked()).toEqual(expected);
    await app.expectAccessible();
  });
});

describe("更新中的設定頁", () => {
  it("分類旁有圓點，頁面寫更新中，沒有「更新」按鈕", async () => {
    const app = openWith(coreUpdate());
    const page = await openPage();
    await app.sendUpdate(coreUpdate({ kind: "updating" }));
    // 對話框蓋在前面，後面的內容要連隱藏的一起找。
    await dialog();
    const categories = screen.getByRole("navigation", { name: "設定分類", hidden: true });
    expect(within(categories).getAllByRole("img", { name: "有新版", hidden: true })).toHaveLength(1);
    expect(within(page).getByRole("group", { name: "執行中的版本", hidden: true }).textContent).toContain("更新中…");
    expect(within(page).queryByRole("button", { name: "更新", hidden: true })).toBeNull();
  });
});

describe("設定頁顯示版本與檢查時間", () => {
  const group = (page: HTMLElement, name: string) => within(page).getByRole("group", { name }).textContent;
  const time = new Date("2026-12-24T09:30:00").toLocaleString("zh-TW");

  it("寫出兩個版本、上次檢查的時間，已經是最新", async () => {
    const app = openWith(coreUpdate({ kind: "upToDate", current: "0.1.24" }));
    const page = await openPage();
    expect(group(page, "執行中的版本")).toContain("0.1.24");
    expect(group(page, "執行中的版本")).toContain("已經是最新");
    expect(group(page, "官方最新版")).toContain("0.1.24");
    expect(group(page, "上次檢查")).toContain(time);
    expect(button("更新", page)).toBeNull();
    await app.expectAccessible();
  });

  it("手動檢查時沒有網路：說明原因，上次成功檢查的時間不變", async () => {
    const checking = pending();
    const app = openWith(coreUpdate({ kind: "upToDate" }), { check_core_update: () => checking.promise });
    const page = await openPage();
    await userEvent.click(button("再檢查一次", page)!);
    expect(button("檢查中…", page)?.disabled).toBe(true);
    await app.sendUpdate(coreUpdate({ kind: "upToDate", lastError: "error.releaseUnreachable" }));
    checking.done();
    await waitFor(() => expect(button("再檢查一次", page)?.disabled).toBe(false));
    expect(group(page, "上次檢查")).toContain(time);
    expect(group(page, "上次檢查")).toContain("這次沒有檢查成功：連不到 herdr-core 的發佈網站");
    await app.expectAccessible();
  });

  it("還沒連上：說明連上之後才能比較，沒有「更新」按鈕", async () => {
    const app = openWith(coreUpdate({ kind: "notConnected", current: null }), {}, stopped);
    const page = await openPage();
    expect(group(page, "執行中的版本")).toContain("連上之後才能比較版本");
    expect(button("更新", page)).toBeNull();
    await app.expectAccessible();
  });

  it("從來沒檢查過：不寫成 1970 年", async () => {
    openWith(coreUpdate({ kind: "notChecked", latest: null, notes: null, checkedAt: 0 }));
    const page = await openPage();
    expect(group(page, "官方最新版")).toContain("還沒檢查");
    expect(group(page, "上次檢查")).toContain("還沒有成功檢查過");
    expect(page.textContent).not.toContain("1970");
  });
});

describe("更新說明是不可信的內容", () => {
  const notesOf = async (notes: string) => {
    const app = openWith(coreUpdate({ notes }));
    const opened = await openNotice();
    return { app, opened, region: within(opened).getByRole("region", { name: "更新說明" }) };
  };

  it("字級維持 13px，不跟著文件頁的字級變大", async () => {
    const { region } = await notesOf("## 新功能");
    expect(region.querySelector(".markdown")!.className).toContain("text-[13px]!");
  });

  it("不執行 HTML、不載入圖片", async () => {
    const { region } = await notesOf(
      [
        "前文 <b onclick=\"steal()\">粗體</b>",
        "<script>steal()</script>",
        "<img src=\"https://evil.example/a.png\">",
        "![像素](https://evil.example/b.png) !![兩個驚嘆號](https://evil.example/c.png) ![參照][pixel]",
        "[pixel]: https://evil.example/d.png",
      ].join("\n\n"),
    );
    expect(region.textContent).toContain("前文");
    expect(region.querySelectorAll("img, script, b, iframe, [onclick]")).toHaveLength(0);
  });

  it("只有 https 的連結能打開，而且用瀏覽器打開", async () => {
    const { app, region } = await notesOf(
      "[安全](https://herdr.dev/core/) [不加密](http://herdr.dev/) [信箱](mailto:a@example.com) [相對](notes.md) [協定](javascript:steal())",
    );
    for (const name of ["不加密", "信箱", "相對", "協定", "安全"]) {
      const link = within(region).queryByText(name)?.closest("a");
      // 事件都要攔下來：放過去的話，視窗會自己換頁，或由外掛交給系統打開。
      if (link) expect(fireEvent.click(link), name).toBe(false);
    }
    expect(app.calls("open_url")).toEqual([{ url: "https://herdr.dev/core/" }]);
  });

  it("連結上沒有右鍵選單，它的「打開連結」會讓視窗自己換頁；一般文字照常", async () => {
    const { region } = await notesOf("前文 [安全](https://herdr.dev/core/)");
    expect(fireEvent.contextMenu(within(region).getByText("安全"))).toBe(false);
    expect(fireEvent.contextMenu(within(region).getByText(/前文/))).toBe(true);
  });

  it("太長時截斷，附上官方的完整紀錄", async () => {
    const { app, opened, region } = await notesOf(`${"字".repeat(20_000)}尾巴`);
    expect(region.textContent).not.toContain("尾巴");
    await userEvent.click(within(opened).getByRole("button", { name: "看完整的更新紀錄" }));
    expect(app.calls("open_url")).toEqual([{ url: "https://github.com/herdrdev/herdr-core/blob/HEAD/CHANGELOG.md" }]);
  });

  it("沒有說明時照樣可以更新", async () => {
    openWith(coreUpdate({ notes: null }));
    const opened = await openNotice();
    expect(within(opened).queryByRole("region", { name: "更新說明" })).toBeNull();
    expect(button("更新", opened)).toBeTruthy();
  });
});
