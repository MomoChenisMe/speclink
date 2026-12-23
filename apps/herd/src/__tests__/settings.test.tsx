import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it, vi } from "vitest";

import { loadSettings } from "../appSettings";
import { agent, guideStatus, herdState, openApp, project, row } from "./openApp";

const working = herdState({ projects: [project("acme-web", [row()])] });

const openSettings = async () => userEvent.click(await screen.findByRole("button", { name: "設定" }));
const terminal = () => screen.findByRole("button", { name: /t17p/ });
const showsTerminal = () => screen.queryByRole("region", { name: "t17p 的畫面" }) !== null;
const pageTitle = () => screen.getByRole("heading", { level: 2 }).textContent;

afterEach(() => document.documentElement.removeAttribute("data-theme"));

describe("從左欄下方打開設定", () => {
  it("左欄持續更新，點一列就離開設定並進入那個 agent", async () => {
    const app = openApp(working);
    await openSettings();
    expect(pageTitle()).toBe("一般");
    await app.send(herdState({ projects: [project("acme-web", [row({ state: "blocked", waiting: "question" })])] }));
    const waiting = await screen.findByRole("button", { name: /在問你問題/ });
    expect(waiting.getAttribute("aria-current")).toBeNull();
    await userEvent.click(waiting);
    expect(showsTerminal()).toBe(true);
    expect(screen.queryByRole("button", { name: "完成" })).toBeNull();
  });

  it.each([
    ["按「完成」", () => userEvent.click(screen.getByRole("button", { name: "完成" }))],
    ["按 Esc", () => userEvent.keyboard("{Escape}")],
  ])("%s 回到原本的終端機", async (_, leave) => {
    openApp(working);
    await userEvent.click(await terminal());
    await openSettings();
    expect(showsTerminal()).toBe(false);
    await leave();
    expect(showsTerminal()).toBe(true);
  });

  it("Esc 先關掉展開的選單，不離開設定", async () => {
    openApp(working);
    await openSettings();
    await userEvent.click(screen.getByRole("combobox", { name: "外觀" }));
    await screen.findByRole("listbox");
    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(screen.queryByRole("listbox")).toBeNull());
    expect(pageTitle()).toBe("一般");
  });
});

describe("設定依分類分頁", () => {
  it("切換分類：換成那一頁，標示目前的分類", async () => {
    const app = openApp(working);
    await openSettings();
    const categories = screen.getByRole("navigation", { name: "設定分類" });
    expect(within(categories).getAllByRole("button").map((item) => item.textContent)).toEqual(["一般", "Herdr 用法", "關於"]);
    await userEvent.click(within(categories).getByRole("button", { name: "Herdr 用法" }));
    expect(pageTitle()).toBe("Herdr 用法");
    expect(within(categories).getByRole("button", { current: "page" }).textContent).toBe("Herdr 用法");
    await screen.findByText("沒有找到已安裝的 agent");
    await app.expectAccessible();
  });
});

describe("選擇外觀", () => {
  const choose = async (name: string) => {
    await userEvent.click(screen.getByRole("combobox", { name: "外觀" }));
    await userEvent.click(await screen.findByRole("option", { name }));
  };
  const theme = () => document.documentElement.getAttribute("data-theme");

  it("預設跟隨系統；選了立刻生效並保存", async () => {
    const app = openApp(working);
    await openSettings();
    expect(screen.getByRole("combobox", { name: "外觀" }).textContent).toBe("跟隨系統");
    await app.expectAccessible();
    await choose("亮色");
    expect(theme()).toBe("light");
    expect(app.calls("set_appearance")).toEqual([{ appearance: "light" }]);
    await choose("深色");
    expect(theme()).toBe("dark");
    await choose("跟隨系統");
    expect(theme()).toBeNull();
    expect(app.calls("set_appearance").slice(-1)).toEqual([{ appearance: "system" }]);
  });

  it("保存失敗：回到原本的外觀並說明原因", async () => {
    openApp(working, { set_appearance: () => Promise.reject("error.settingsUnreadable") });
    await openSettings();
    await choose("深色");
    expect(await screen.findByText("設定檔讀不出來，這次沒有更動它")).toBeTruthy();
    expect(theme()).toBeNull();
    expect(screen.getByRole("combobox", { name: "外觀" }).textContent).toBe("跟隨系統");
  });

  it("重開後在畫面出現前就套用保存的外觀", async () => {
    mockIPC(() => ({ appearance: "light", backup: null }));
    expect(await loadSettings()).toEqual({ appearance: "light", backup: null });
    expect(theme()).toBe("light");
  });

  it("讀不到設定時以預設值打開", async () => {
    mockIPC(() => Promise.reject("壞了"));
    expect(await loadSettings()).toEqual({ appearance: "system", backup: null });
    expect(theme()).toBeNull();
  });

  it("設定檔壞掉：說明原因與備份的位置，這次不詢問要不要寫入規則檔", async () => {
    const app = openApp(
      working,
      { guide_status: () => guideStatus([agent("claude", { enabled: null, state: "absent" })]) },
      { appearance: "system", backup: "/config/settings.json.bak" },
    );
    expect(await screen.findByText("設定讀不出來，已經換回預設值")).toBeTruthy();
    expect(screen.getByText(/\/config\/settings\.json\.bak/)).toBeTruthy();
    await waitFor(() => expect(app.calls("guide_status")).toHaveLength(1));
    await openSettings();
    expect(screen.queryByRole("alertdialog")).toBeNull();
    await app.expectAccessible();
  });
});

describe("關於頁顯示版本與來源", () => {
  const openAbout = async () => {
    await openSettings();
    await userEvent.click(screen.getByRole("button", { name: "關於" }));
  };

  it("顯示兩個版本、授權與連結，可以一次複製兩個版本", async () => {
    const app = openApp(working);
    await openAbout();
    expect((await screen.findByRole("group", { name: "Speclink Herd" })).textContent).toContain("0.24.0");
    expect(screen.getByRole("group", { name: "herdr-core" }).textContent).toContain("0.1.23");
    expect(screen.getByText("MIT License")).toBeTruthy();
    await app.expectAccessible();

    const copied = vi.fn(() => Promise.resolve());
    vi.stubGlobal("navigator", Object.assign(Object.create(navigator), { clipboard: { writeText: copied } }));
    await userEvent.click(screen.getByRole("button", { name: "複製版本資訊" }));
    vi.unstubAllGlobals();
    expect(copied).toHaveBeenCalledWith("Speclink Herd 0.24.0\nherdr-core 0.1.23");

    await userEvent.click(screen.getByRole("button", { name: /原始碼/ }));
    await userEvent.click(screen.getByRole("button", { name: /回報問題/ }));
    const urls = app.calls("plugin:opener|open_url").map((args) => args.url);
    expect(urls).toEqual([
      "https://github.com/MomoChenisMe/speclink",
      `https://github.com/MomoChenisMe/speclink/issues/new?body=${encodeURIComponent("Speclink Herd 0.24.0\nherdr-core 0.1.23")}`,
    ]);
  });

  it("沒連上時說明沒有 herdr-core 的版本", async () => {
    openApp(herdState({ connection: { state: "notRunning", version: null } }));
    await openAbout();
    expect((await screen.findByRole("group", { name: "herdr-core" })).textContent).toContain("沒有連上");
  });
});
