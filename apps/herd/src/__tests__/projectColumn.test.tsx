import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { toast } from "sonner";
import { afterEach, describe, expect, it } from "vitest";

import type { Row } from "../herdState";
import { onMac } from "./onMac";
import { herdState, openApp, project, row } from "./openApp";

const group = (name: string) => screen.findByRole("region", { name });
const rowsIn = (section: HTMLElement) =>
  within(section)
    .getAllByRole("button")
    .filter((button) => !button.hasAttribute("aria-haspopup"));

describe("左欄依專案列出 agent 與終端機", () => {
  it("兩個專案各有 agent：依清單的順序分兩組", async () => {
    const app = openApp(
      herdState({
        projects: [
          project("acme-web", [row({ address: "t1" }), row({ address: "t2", agent: "codex" })]),
          project("acme-api", [row({ address: "t3" }), row({ address: "t4", agent: "terminal", state: null })]),
        ],
      }),
    );
    expect(rowsIn(await group("acme-web"))).toHaveLength(2);
    expect(rowsIn(await group("acme-api"))).toHaveLength(2);
    const column = screen.getByRole("complementary", { name: "專案與 agent" });
    expect(within(column).getAllByRole("region").map((section) => section.getAttribute("aria-label"))).toEqual([
      "acme-web",
      "acme-api",
    ]);
    await app.expectAccessible();
  });

  it("專案沒有終端機：仍列出專案，寫出沒有執行中的 agent", async () => {
    openApp(herdState({ projects: [project("docs-site")] }));
    expect(within(await group("docs-site")).getByText("沒有執行中的 agent")).toBeTruthy();
  });

  it("還沒讀完專案的檔案：先列出專案，寫出讀取中", async () => {
    const app = openApp(herdState({ projects: [project("docs-site")], reading: true }));
    const docs = within(await group("docs-site"));
    expect(docs.getByText("讀取中…")).toBeTruthy();
    expect(docs.queryByText("沒有執行中的 agent")).toBeNull();
    await app.expectAccessible();
  });

  it("還沒加入任何專案：主區說明要先加入，並有按鈕", async () => {
    const app = openApp(herdState());
    const main = await screen.findByRole("main");
    expect(await within(main).findByRole("heading", { name: "先加入一個專案" })).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(within(main).getByRole("button", { name: "加入專案" }));
    expect(await screen.findByRole("alertdialog", { name: "加入專案" })).toBeTruthy();
  });

  it("連不上時列出專案，但不說它沒有執行中的 agent", async () => {
    openApp(herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] }));
    expect(within(await group("acme-web")).queryByText("沒有執行中的 agent")).toBeNull();
  });
});

describe("每一列顯示編號、狀態與正在做的事", () => {
  const cases: [Partial<Row>, string | null, string][] = [
    [{ state: "blocked", waiting: "permission" }, "在等你允許", "text-status-warning"],
    [{ state: "blocked", waiting: "question" }, "在問你問題", "text-status-warning"],
    [{ state: "blocked", waiting: "auth" }, "在等你登入", "text-status-warning"],
    [{ state: "blocked" }, "在等你回答", "text-status-warning"],
    [{ state: "working" }, "工作中", "text-status-progress"],
    [{ state: "done", seen: false }, "做完了", "text-status-success"],
    [{ state: "done", seen: true }, "做完了", "text-muted-foreground"],
    [{ state: "error" }, "出錯了", "text-destructive"],
    [{ state: "idle" }, "閒著", "text-muted-foreground"],
    [{ state: null }, null, ""],
  ];
  it.each(cases)("%j 寫成 %s", async (extra, text, color) => {
    openApp(herdState({ projects: [project("acme-web", [row(extra)])] }));
    const [item] = rowsIn(await group("acme-web"));
    expect(within(item).getByText("t17p")).toBeTruthy();
    if (text) expect(within(item).getByText(text).className).toContain(color);
    else expect(item.textContent).toMatch(/^t17p\s+修正登入頁的錯字$/);
  });

  it("一般的終端機：用終端機的圖示，寫出目前執行的程式", async () => {
    const shell = row({ agent: "terminal", program: "zsh", state: null, doing: { kind: "text", text: "zsh" } });
    openApp(herdState({ projects: [project("acme-web", [shell])] }));
    expect(within(await group("acme-web")).getByRole("button", { name: "終端機 t17p zsh" })).toBeTruthy();
  });

  it.each([
    ["claude", "Claude Code"],
    ["codex", "Codex"],
    ["pi", "Pi"],
    ["antigravity", "Antigravity"],
    ["other", "其他 agent"],
    ["terminal", "終端機"],
  ] as const)("%s 的圖示念作 %s", async (agent, name) => {
    openApp(herdState({ projects: [project("acme-web", [row({ agent })])] }));
    expect(within(await group("acme-web")).getByRole("img", { name })).toBeTruthy();
  });
});

describe("正在做的事優先取 Speclink 的標籤", () => {
  it.each([
    ["speclink-discuss", "討論"],
    ["speclink-propose", "寫提案"],
    ["speclink-ingest", "併入新需求"],
    ["speclink-apply", "實作"],
    ["speclink-apply-with-worktree", "實作"],
    ["speclink-analyze", "檢查文件"],
    ["speclink-drift", "比對落差"],
    ["speclink-quality", "品質關卡"],
    ["speclink-review", "審查"],
    ["speclink-verify", "驗證"],
    ["speclink-archive", "封存"],
    ["speclink-worktree-merge", "合併"],
    ["speclink-commit", "提交"],
    ["speclink-manual", "manual"],
  ])("%s 寫成 %s", async (skill, name) => {
    const doing = { kind: "speclink", skill, name: "bulk-export" } as const;
    openApp(herdState({ projects: [project("acme-web", [row({ doing })])] }));
    expect(within(await group("acme-web")).getByText(`${name} · bulk-export`)).toBeTruthy();
  });
});

describe("專案選單", () => {
  // 提示存在套件自己的全域狀態裡，不清掉會帶到下一條測試。
  afterEach(() => {
    act(() => void toast.dismiss());
  });

  const openMenu = async (name: string) => {
    await userEvent.click(within(await group(name)).getByRole("button", { name: `${name} 的選單` }));
    return screen.findByRole("menu");
  };

  it("macOS：在 Finder 打開專案的主資料夾", async () => {
    onMac();
    const app = openApp(herdState({ projects: [project("acme-web")] }));
    await userEvent.click(within(await openMenu("acme-web")).getByRole("menuitem", { name: "在 Finder 打開" }));
    expect(app.calls("open_folder")).toEqual([{ path: "/work/acme-web" }]);
  });

  it("其他平台寫成打開資料夾", async () => {
    openApp(herdState({ projects: [project("acme-web")] }));
    const menu = await openMenu("acme-web");
    expect(within(menu).getByRole("menuitem", { name: "打開資料夾" })).toBeTruthy();
    expect(within(menu).queryByText(/Finder/)).toBeNull();
  });

  it("資料夾不見了：標示找不到資料夾、不能打開，仍可以移出", async () => {
    onMac();
    const app = openApp(herdState({ projects: [project("acme-web", [], { missing: true })] }));
    expect(within(await group("acme-web")).getByText("找不到資料夾")).toBeTruthy();
    const menu = await openMenu("acme-web");
    expect(within(menu).getByRole("menuitem", { name: "在 Finder 打開" }).getAttribute("aria-disabled")).toBe("true");
    await userEvent.click(within(menu).getByRole("menuitem", { name: "移出清單" }));
    expect(app.calls("remove_project")).toEqual([{ path: "/work/acme-web" }]);
  });

  it("移出清單：只送出移出，左欄照後端的新內容更新", async () => {
    const app = openApp(herdState({ projects: [project("acme-web", [row()]), project("acme-api")] }));
    await userEvent.click(within(await openMenu("acme-web")).getByRole("menuitem", { name: "移出清單" }));
    await app.send(herdState({ projects: [project("acme-api")] }));
    expect(screen.queryByRole("region", { name: "acme-web" })).toBeNull();
    expect(screen.getByRole("region", { name: "acme-api" })).toBeTruthy();
  });

  it("移出失敗時說出原因", async () => {
    openApp(herdState({ projects: [project("acme-web")] }), {
      remove_project: () => Promise.reject("Permission denied (os error 13)"),
    });
    await userEvent.click(within(await openMenu("acme-web")).getByRole("menuitem", { name: "移出清單" }));
    expect(await screen.findByText("Permission denied (os error 13)")).toBeTruthy();
    expect(screen.getByRole("button", { name: "關閉通知" })).toBeTruthy();
  });
});

it("清單檔案壞掉：說明原因與備份檔的位置", async () => {
  const backup = "/settings/projects.json.bak";
  const app = openApp(herdState({ notice: { kind: "projectsReset", backup } }));
  expect(await screen.findByText("專案清單讀不出來，已經從空的清單開始")).toBeTruthy();
  expect(screen.getByText(new RegExp(backup))).toBeTruthy();
  await app.expectAccessible();
});

it("還沒收到第一份狀態時不顯示任何說明；收到事件後不被較晚回來的舊狀態蓋掉", async () => {
  let answer = (_: unknown) => {};
  const late = openApp(new Promise((resolve) => (answer = resolve)) as never);
  await waitFor(() => expect(late.calls("herd_state")).toHaveLength(1));
  expect(screen.queryByRole("heading")).toBeNull();
  await late.send(herdState({ projects: [project("acme-web")] }));
  await act(async () => {
    answer(herdState());
    await new Promise((done) => setTimeout(done));
  });
  expect(screen.getByRole("region", { name: "acme-web" })).toBeTruthy();
});
