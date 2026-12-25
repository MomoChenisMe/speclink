// 專案主區的四頁：變更、已封存、規格與手冊；怎麼切換、內容從哪裡讀、一路點過去再回來。
// 清單與詳情自己的內容見 packages/ui 的 specList、archivedList、manualPage、specDetailPage 與 archivedDetailPage 測試。
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { main } from "./fakeTerminals";
import { onMac } from "./onMac";
import { agentList, board, group, herdState, openApp, openMenu, project, row, select, speclinkStatus, work } from "./openApp";
import { cardOf, change, openBoard, openProject, ROOT, talk } from "./openBoard";
import { acme, archivedItem, manualIndex, reads, specItem, type Library } from "./openLibrary";
import { openByKeys, picker } from "./pickerParts";

const ARCHIVED = [archivedItem("add-rate-limit")];

/** 打開 `acme-web`，專案裡有 `library` 的規格與手冊。 */
const openWith = async (library: Library, first = board([], { archivedChanges: ARCHIVED }), rows: Parameters<typeof openBoard>[1] = []) => {
  const opened = await openBoard(first, rows, reads(library));
  return { ...opened, library };
};
const open = (first?: Parameters<typeof openWith>[1], rows?: Parameters<typeof openWith>[2]) => openWith(acme(), first, rows);

const pages = () => main().getByRole("tablist", { name: "專案的頁面" });
/** 「已封存」後面還有數量。 */
const page = (name: string) => within(pages()).getByRole("tab", { name: new RegExp(`^${name}( \\d+)?$`) });
const goTo = (name: string) => userEvent.click(page(name));
const isOn = (name: string) => page(name).getAttribute("aria-selected") === "true";
/** 正在顯示的那一頁。 */
const here = () => within(main().getAllByRole("tabpanel").find((panel) => !panel.closest("[data-detail-reading]"))!);
const listed = (attribute: string) =>
  [...document.querySelectorAll(`[${attribute}]`)].filter((one) => !one.closest("[hidden]")).map((one) => one.getAttribute(attribute));
const back = (to: string) => main().getByRole("button", { name: `返回${to}` });
const heading = (name: string) => main().findByRole("heading", { level: 1, name });
const press = (key: string, extra: KeyboardEventInit = {}) =>
  act(async () => void fireEvent.keyDown(document.body, { key, ...extra }));

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("專案主區的四頁", () => {
  it("依序是變更、已封存、規格、手冊，圖示和 Desktop 相同；先打開變更", async () => {
    const { app } = await open();
    const tabs = within(pages()).getAllByRole("tab");
    expect(tabs.map((tab) => tab.textContent)).toEqual(["變更", "已封存1", "規格", "手冊"]);
    const icons = ["git-branch", "archive", "file-text", "book-open"];
    expect(tabs.map((tab, at) => tab.querySelector(`.lucide-${icons[at]}`) !== null)).toEqual([true, true, true, true]);
    expect(isOn("變更")).toBe(true);
    await app.expectAccessible();
  });

  it("還沒打開過的頁不讀取，打開時才讀", async () => {
    const { app } = await open();
    expect([app.calls("list_specs"), app.calls("list_manual_pages")]).toEqual([[], []]);
    await goTo("規格");
    await waitFor(() => expect(listed("data-spec")).toEqual(["api-rate-limit", "export-csv"]));
    expect(app.calls("list_specs")[0]).toEqual({ project: ROOT });
    expect(app.calls("list_manual_pages")).toEqual([]);
    await app.expectAccessible({ rows: true });
  });

  it("切到別頁再切回來，搜尋文字與捲動位置都還在", async () => {
    await open();
    await goTo("規格");
    await userEvent.type(await here().findByRole("textbox"), "export");
    expect(listed("data-spec")).toEqual(["export-csv"]);
    const list = document.querySelector<HTMLElement>("[data-spec]")!.closest<HTMLElement>("[data-list-scroll]")!;
    list.scrollTop = 40;
    await goTo("手冊");
    expect(await main().findByText(/從這裡開始/)).toBeTruthy();
    expect(listed("data-spec")).toEqual([]);
    await goTo("規格");
    expect(here().getByRole<HTMLInputElement>("textbox").value).toBe("export");
    expect(listed("data-spec")).toEqual(["export-csv"]);
    expect(document.querySelector("[data-list-scroll]:has([data-spec])")).toBe(list);
    expect(list.scrollTop).toBe(40);
  });

  /** 停在手動驗收並往下捲，再切到「規格」。 */
  const leaveChecks = async () => {
    const tasks = "- [x] 1.1 匯出\n- [ ] [M] 1.2 試一次匯出";
    const first = board([change("bulk-export", { totalTasks: 2, completedTasks: 1, codeTotal: 1, codeComplete: 1, codeRemaining: 0 })]);
    const read_manual_checks = () => ({ changes: [{ name: "bulk-export", tasks }], failed: [], passed: [] });
    const { app } = await openBoard(first, [], { ...reads(acme()), read_manual_checks });
    await userEvent.click(main().getByRole("tab", { name: /^手動驗收/ }));
    const list = (await main().findByRole("region", { name: "現在可以試" })).closest<HTMLElement>(".overflow-y-auto")!;
    list.scrollTop = 40;
    await goTo("規格");
    await waitFor(() => expect(listed("data-spec")).toHaveLength(2));
    return { app, list };
  };

  it("手動驗收切到別頁時留著位置但先不重讀，切回來才補讀", async () => {
    const { app, list } = await leaveChecks();
    const before = app.calls("read_manual_checks").length;
    await app.sendChanged("acme-web");
    expect(app.calls("read_manual_checks")).toHaveLength(before);
    await goTo("變更");
    await waitFor(() => expect(app.calls("read_manual_checks").length).toBeGreaterThan(before));
    expect(main().getByRole("region", { name: "現在可以試" }).closest(".overflow-y-auto")).toBe(list);
    expect(list.scrollTop).toBe(40);
  });

  it("手動驗收捲到一半，在別頁打開詳情再關掉：不重讀，切回來時位置還在", async () => {
    const { app, list } = await leaveChecks();
    const before = app.calls("read_manual_checks").length;
    await userEvent.click(here().getByRole("button", { name: "api-rate-limit" }));
    await heading("api-rate-limit");
    await userEvent.click(back("規格"));
    expect(app.calls("read_manual_checks")).toHaveLength(before);
    await goTo("變更");
    expect(main().getByRole("region", { name: "現在可以試" }).closest(".overflow-y-auto")).toBe(list);
    expect(list.scrollTop).toBe(40);
  });

  it.each([
    ["在終端機按關閉，等它結束時去看手冊：停在手冊", true, "手冊"],
    ["從左欄關閉，等它結束時點進它：回到「變更」", false, "變更"],
  ])("%s", async (_, fromTerminal, expected) => {
    let finish = () => {};
    const close_agents = () =>
      new Promise((done) => (finish = () => done([{ address: "t17p", outcome: "closed", reopens: true }])));
    const { terminals } = await openBoard(board(), [row({ address: "t17p" })], { ...reads(acme()), close_agents });
    const enter = async () => {
      await select("t17p");
      await terminals.ready("t17p");
    };
    const close = (place: ReturnType<typeof main>) => userEvent.click(place.getByRole("button", { name: "關閉 t17p" }));
    if (fromTerminal) {
      await enter();
      await close(main());
      await openProject();
      await goTo("手冊");
    } else {
      await goTo("手冊");
      await close(within(await group("acme-web")));
      await enter();
    }
    await act(async () => finish());
    await waitFor(() => expect(isOn(expected)).toBe(true));
  });

  it("從終端機點專案名稱回來時是「變更」", async () => {
    const { terminals } = await open(undefined, [row({ address: "t17p" })]);
    await goTo("手冊");
    await select("t17p");
    await terminals.ready("t17p");
    await openProject();
    await waitFor(() => expect(isOn("變更")).toBe(true));
  });

  it("從 app 的設定回來時停在原本的那一頁", async () => {
    await open();
    await goTo("規格");
    await userEvent.click(screen.getByRole("button", { name: /^設定/ }));
    await userEvent.click(await screen.findByRole("button", { name: "離開設定" }));
    await waitFor(() => expect(isOn("規格")).toBe(true));
  });

  it("在別的頁按 ⌘F 不會跳回看板", async () => {
    onMac();
    await open();
    await goTo("規格");
    await press("f", { metaKey: true });
    expect(isOn("規格")).toBe(true);
  });

  it.each([
    ["沒有 Speclink", speclinkStatus({ state: "none" })],
    ["規格在團隊的伺服器上", speclinkStatus({ state: "remote" })],
  ])("%s的專案沒有這四頁", async (_, status) => {
    const app = openApp(herdState({ projects: [project("acme-web")] }), { project_speclink: () => status });
    await openProject();
    await waitFor(() => expect(app.calls("project_speclink")).not.toHaveLength(0));
    await waitFor(() => expect(main().queryByText("讀取中…")).toBeNull());
    for (const name of ["變更", "已封存", "規格", "手冊"]) expect(main().queryByRole("tab", { name })).toBeNull();
    expect(app.calls("read_board")).toEqual([]);
  });

  it("「已封存」寫出數量：停在「變更」時封存了一個，數字自己更新", async () => {
    const items = ["a", "b", "c", "d", "e", "f", "g"].map((one) => archivedItem(`add-${one}`));
    const { app, backend } = await open(board([change("add-team-invites")], { archivedChanges: items }));
    expect(page("已封存").textContent).toBe("已封存7");
    backend.board = board([], { archivedChanges: [...items, archivedItem("add-team-invites")] });
    await app.sendChanged("acme-web");
    await waitFor(() => expect(page("已封存").textContent).toBe("已封存8"));
    expect(isOn("變更")).toBe(true);
  });

  it("看板讀不到時「已封存」沒有數量，上方一列照常；讀得到時再出現", async () => {
    const { app, backend } = await open();
    backend.failure = "error.noSpecs";
    await app.sendChanged("acme-web");
    await waitFor(() => expect(page("已封存").textContent).toBe("已封存"));
    expect(within(bar()).getByRole("button", { name: "專案設定" })).toBeTruthy();
    backend.failure = null;
    await app.sendChanged("acme-web");
    await waitFor(() => expect(page("已封存").textContent).toBe("已封存1"));
  });

  it("還沒啟用 Speclink 的專案，它的頁籤和這四頁是同一種樣式", async () => {
    const project_speclink = ({ project }: Record<string, unknown>) => speclinkStatus({ state: project === ROOT ? "ready" : "none" });
    openApp(herdState({ projects: [project("acme-web"), project("api-docs")] }), { project_speclink });
    const styleOf = async (tab: string) => (await main().findByRole("tab", { name: new RegExp(`^${tab}`), selected: false })).className;
    await openProject();
    const style = await styleOf("規格");
    await openProject("api-docs");
    expect(await styleOf("Agent")).toBe(style);
  });
});

/** 主區上方的那一列；整頁詳情開著時換成返回與詳情的動作。 */
const bars = () => [...screen.getByRole("main").querySelectorAll<HTMLElement>("[data-tauri-drag-region=deep]")].filter((one) => !one.closest("[hidden]"));
const bar = () => {
  const [one, ...others] = bars();
  expect(others).toEqual([]);
  return one;
};
const inBar = (role: "tab" | "button") => within(bar()).queryAllByRole(role).map((one) => one.textContent);

describe("主區上方只有一列", () => {
  it("有 Speclink 的專案：左邊四頁、右邊技能與專案設定，下面就是「變更」的標題，沒有名稱與路徑", async () => {
    const { app } = await open();
    expect([inBar("tab"), inBar("button")]).toEqual([["變更", "已封存1", "規格", "手冊"], ["技能", "專案設定"]]);
    // 它是主區的第一列，左右各有自己的圖示。
    expect(screen.getByRole("main").querySelector("[data-tauri-drag-region], h1, h2, h3")).toBe(bar());
    const icons = within(bar()).getAllByRole("button").map((one) => one.querySelector("svg")!.getAttribute("class"));
    expect(icons).toEqual([expect.stringContaining("lucide-wand-sparkles"), expect.stringContaining("lucide-sliders-horizontal")]);
    expect(main().getAllByRole("heading")[0].textContent).toBe("變更");
    expect([main().queryByRole("heading", { name: "acme-web" }), main().queryByText(ROOT)]).toEqual([null, null]);
    await app.expectAccessible();

    await userEvent.click(within(bar()).getByRole("button", { name: "技能" }));
    expect(await screen.findByRole("alertdialog", { name: "技能" })).toBeTruthy();
  });

  it("在路線圖打開詳情再回來：期間是返回與詳情的動作，回來後是四頁，停在路線圖", async () => {
    await open(board([change("add-export-queue")]));
    await userEvent.click(main().getByRole("tab", { name: "路線圖" }));
    await userEvent.click(document.querySelector("[data-station=add-export-queue]")!);
    await waitFor(() => expect(within(bar()).getByRole("button", { name: "返回路線圖" })).toBeTruthy());
    expect([inBar("tab"), screen.queryByRole("tablist", { name: "專案的頁面" })]).toEqual([[], null]);
    await userEvent.click(back("路線圖"));
    expect(inBar("tab")).toEqual(["變更", "已封存", "規格", "手冊"].map((name) => (name === "已封存" ? "已封存0" : name)));
    expect(main().getByRole("tab", { name: "路線圖" }).getAttribute("aria-selected")).toBe("true");
  });

  it.each([
    ["規格在團隊的伺服器上", { project_speclink: () => speclinkStatus({ state: "remote" }) }, {}, ["Agent1"], ["技能", "開 Claude Code"]],
    ["設定檔讀不懂", { project_speclink: () => speclinkStatus({ state: "broken", reason: "壞了" } as never) }, {}, ["Agent1"], ["技能", "專案設定", "開 Claude Code"]],
    ["找不到資料夾", {}, { missing: true }, ["Agent1"], ["技能", "開 Claude Code"]],
    ["沒有 Speclink", { project_speclink: () => speclinkStatus({ state: "none" }) }, {}, ["Agent1", "Speclink還沒啟用"], ["技能", "開 Claude Code"]],
    ["只有規格資料夾", { project_speclink: () => speclinkStatus({ state: "needsAdopt", renames: false } as never) }, {}, ["Agent1", "Speclink還沒啟用"], ["技能", "開 Claude Code"]],
  ])("%s", async (_, commands, extra, tabs, buttons) => {
    const app = openApp(herdState({ projects: [project("acme-api", [row()], extra)] }), { ...commands, start_agent: () => "t18k" });
    await userEvent.click(within(await group("acme-api")).getByRole("button", { name: /^acme-api(?! 的選單)/ }));
    await waitFor(() => expect([inBar("tab"), inBar("button")]).toEqual([tabs, buttons]));
    expect(main().queryByRole("heading", { name: "acme-api" })).toBeNull();
    await app.expectAccessible();
    await userEvent.click(within(bar()).getByRole("button", { name: "開 Claude Code" }));
    expect(app.calls("start_agent")).toEqual([{ start: { project: "/work/acme-api", display: expect.anything() } }]);
  });

  it("還在確認有沒有 Speclink 時是空的一列，仍然可以拖動視窗", async () => {
    openApp(herdState({ projects: [project("acme-web")] }), { project_speclink: () => new Promise(() => {}) });
    await openProject();
    await main().findByText("讀取中…");
    expect(bar().textContent).toBe("");
  });
});

describe("三頁的內容", () => {
  it("在規格搜尋 rate，點 api-rate-limit：看得到需求與情境，左上角回到清單，搜尋文字還在", async () => {
    const { app } = await open();
    await goTo("規格");
    await userEvent.type(await here().findByRole("textbox"), "rate");
    await userEvent.click(here().getByRole("button", { name: "api-rate-limit" }));
    expect(await heading("api-rate-limit")).toBeTruthy();
    // 內文與本頁目錄都有。
    await waitFor(() => expect(main().getAllByText("每分鐘的上限")).toHaveLength(2));
    expect(main().getByText("第 61 次")).toBeTruthy();
    expect(app.calls("spec_document")).toContainEqual({ project: ROOT, name: "api-rate-limit" });
    expect(screen.queryByRole("tablist", { name: "專案的頁面" })).toBeNull();
    await app.expectAccessible();
    await userEvent.click(back("規格"));
    expect(isOn("規格")).toBe(true);
    expect(here().getByRole<HTMLInputElement>("textbox").value).toBe("rate");
  });

  it("已封存的變更看得到每一份文件，沒有任何寫入動作；按 Esc 回到已封存", async () => {
    const { app } = await open();
    await goTo("已封存");
    await userEvent.click(here().getByRole("button", { name: "add-rate-limit" }));
    expect(await main().findByText("有人一直重試。")).toBeTruthy();
    const datedName = "2026-12-20-add-rate-limit";
    expect(app.calls("archived_document")).toContainEqual({ project: ROOT, change: datedName, artifact: "proposal.md" });
    await userEvent.click(main().getByRole("tab", { name: /^任務/ }));
    const task = await main().findByRole("checkbox");
    expect((task as HTMLButtonElement).disabled).toBe(true);
    const buttons = main().getAllByRole("button").map((button) => button.textContent ?? "");
    expect(buttons.filter((name) => /開工|封存$|刪除|退回|分析|提案$/.test(name) && !name.startsWith("返回"))).toEqual([]);
    expect(back("已封存")).toBeTruthy();
    await app.expectAccessible();
    await press("Escape");
    expect(isOn("已封存")).toBe(true);
  });

  it("品質關卡沒有過就封存的，看得到留下的紀錄", async () => {
    const item = archivedItem("add-rate-limit", { reviewStatus: "reviewedNotPassed" });
    const { app } = await open(board([], { archivedChanges: [item] }));
    await goTo("已封存");
    await userEvent.click(here().getByRole("button", { name: "add-rate-limit" }));
    await userEvent.click(await main().findByRole("tab", { name: /^審查/ }));
    expect(app.calls("archived_ticket")).toContainEqual({ project: ROOT, change: item.datedName, station: "review" });
  });

  it("已封存開著時剛封存的，出現在最上面", async () => {
    const { app, backend } = await open();
    await goTo("已封存");
    expect(listed("data-archived")).toEqual(["2026-12-20-add-rate-limit"]);
    const fresh = archivedItem("cleanup-api-errors", { datedName: "2026-12-25-cleanup-api-errors", date: "2026-12-25" });
    backend.board = board([], { archivedChanges: [...ARCHIVED, fresh] });
    await app.sendChanged("acme-web");
    await waitFor(() => expect(listed("data-archived")).toEqual(["2026-12-25-cleanup-api-errors", "2026-12-20-add-rate-limit"]));
  });

  it("檔案改變時，打開著的規格與手冊都換成新的內容", async () => {
    const { app, library } = await open();
    await goTo("手冊");
    expect(await main().findByText(/從這裡開始/)).toBeTruthy();
    await goTo("規格");
    await waitFor(() => expect(listed("data-spec")).toHaveLength(2));
    library.specs = [...library.specs, specItem("team-invites")];
    library.files["manual/index"] = "# 手冊首頁\n\n改寫過了。\n";
    await app.sendChanged("acme-web");
    await waitFor(() => expect(listed("data-spec")).toContain("team-invites"));
    await goTo("手冊");
    expect(await main().findByText("改寫過了。")).toBeTruthy();
  });

  it("一份規格讀不到：它的詳情說明原因，其他的照常可看", async () => {
    const library = acme();
    library.files["spec/api-rate-limit"] = new Error("Permission denied (os error 13)");
    await openWith(library);
    await goTo("規格");
    await userEvent.click(await here().findByRole("button", { name: "api-rate-limit" }));
    expect(await main().findByText("讀不到這份文件：Permission denied (os error 13)")).toBeTruthy();
    await userEvent.click(back("規格"));
    await userEvent.click(here().getByRole("button", { name: "export-csv" }));
    expect(await main().findByText("export-csv 的內文")).toBeTruthy();
  });

  it.each([
    ["規格", "specs", () => listed("data-spec").length === 2],
    ["手冊", "manual", () => main().queryByText(/從這裡開始/) !== null],
  ] as const)("%s的清單讀不到：說明原因，再試一次就好；其他頁不受影響", async (name, list, isShown) => {
    const library = acme();
    library.problems[list] = "Permission denied (os error 13)";
    const { app } = await openWith(library);
    await goTo(name);
    const problem = within(await here().findByRole("alert"));
    expect(problem.getByText("Permission denied (os error 13)")).toBeTruthy();
    await app.expectAccessible();
    await goTo("已封存");
    expect(listed("data-archived")).toHaveLength(1);
    expect(main().queryByRole("alert")).toBeNull();
    await goTo(name);
    library.problems = {};
    await userEvent.click(within(here().getByRole("alert")).getByRole("button", { name: "再試一次" }));
    await waitFor(() => expect(isShown()).toBe(true));
    expect(main().queryByRole("alert")).toBeNull();
  });

  it("規格的清單讀不到：手冊照常可看，也說明出處為什麼打不開", async () => {
    const library = acme();
    library.problems.specs = "Permission denied (os error 13)";
    await openWith(library);
    await goTo("手冊");
    expect(await main().findByText(/從這裡開始/)).toBeTruthy();
    expect(within(await here().findByRole("alert")).getByText("Permission denied (os error 13)")).toBeTruthy();
    await userEvent.click(main().getByRole("button", { name: /^匯出/ }));
    await main().findByText("按「匯出」下載。");
    expect(main().queryByRole("button", { name: "api-rate-limit" })).toBeNull();
  });

  it("一頁手冊讀不到：說明原因，其他頁照常", async () => {
    const library = acme();
    library.files["manual/export"] = new Error("Permission denied (os error 13)");
    await openWith(library);
    await goTo("手冊");
    await userEvent.click(await main().findByRole("button", { name: /^匯出/ }));
    expect(await main().findByText("讀不到這份文件：Permission denied (os error 13)")).toBeTruthy();
    await userEvent.click(main().getByRole("button", { name: /^手冊首頁/ }));
    expect(await main().findByText(/從這裡開始/)).toBeTruthy();
    expect(main().queryByText(/讀不到這份文件/)).toBeNull();
  });

  it("清單讀過之後才讀不到：上一次的還在，並說明原因", async () => {
    const { app, library } = await open();
    await goTo("規格");
    await waitFor(() => expect(listed("data-spec")).toHaveLength(2));
    library.problems.specs = "Permission denied (os error 13)";
    await app.sendChanged("acme-web");
    expect(await here().findByRole("alert")).toBeTruthy();
    expect(listed("data-spec")).toHaveLength(2);
  });

  it("看板讀不到：已封存說明原因並可以再試一次，規格與手冊照常", async () => {
    const { app, backend } = await open();
    backend.failure = "error.noSpecs";
    await app.sendChanged("acme-web");
    await goTo("已封存");
    expect(await here().findByRole("alert")).toBeTruthy();
    await goTo("規格");
    await waitFor(() => expect(listed("data-spec")).toHaveLength(2));
    expect(main().queryByRole("alert")).toBeNull();
    await goTo("已封存");
    backend.failure = null;
    await userEvent.click(within(here().getByRole("alert")).getByRole("button", { name: "再試一次" }));
    await waitFor(() => expect(main().queryByRole("alert")).toBeNull());
  });
});

describe("從文件連到相關的內容", () => {
  it("手冊的出處打開規格，再打開改過它的已封存變更；按兩次回去是原本那一頁手冊，捲動位置不變", async () => {
    await open();
    await goTo("手冊");
    await userEvent.click(await main().findByRole("button", { name: /^匯出/ }));
    expect(await main().findByText("按「匯出」下載。")).toBeTruthy();
    const scroller = main().getByText("按「匯出」下載。").closest<HTMLElement>("[data-manual-content] .overflow-y-auto")!;
    scroller.scrollTop = 120;

    // 內文上方與最下面都有出處。
    await userEvent.click(main().getAllByRole("button", { name: "api-rate-limit" })[0]);
    expect(await heading("api-rate-limit")).toBeTruthy();
    await userEvent.click(await main().findByRole("tab", { name: /^溯源/ }));
    await userEvent.click(document.querySelector("[data-trace-row=add-rate-limit]")!);
    expect(await main().findByText("有人一直重試。")).toBeTruthy();

    await userEvent.click(back(" api-rate-limit"));
    expect(await heading("api-rate-limit")).toBeTruthy();
    await userEvent.click(back("手冊"));
    expect(isOn("手冊")).toBe(true);
    expect(main().getByText("按「匯出」下載。").closest("[data-manual-content] .overflow-y-auto")).toBe(scroller);
    expect(scroller.scrollTop).toBe(120);
  });

  it("手冊裡的跨頁連結在同一頁換過去，網址交給瀏覽器打開", async () => {
    const library = acme();
    library.files["manual/index"] += "\n也看[官網](https://example.com/)。\n";
    const { app } = await openWith(library);
    await goTo("手冊");
    await userEvent.click(await main().findByText("官網"));
    expect(app.calls("open_url")).toEqual([{ url: "https://example.com/" }]);
    await userEvent.click(main().getByText("匯出", { selector: "a" }));
    expect(await main().findByText("按「匯出」下載。")).toBeTruthy();
    expect(app.calls("open_url")).toHaveLength(1);
  });

  it("變更的詳情裡，已經有正式規格的能力打得開；新的能力沒有", async () => {
    const library = acme();
    const change_document = ({ artifact }: Record<string, unknown>) =>
      ({
        "proposal.md": "## Capabilities\n\n### New Capabilities\n\n- `export-queue`: 排隊\n",
        "specs/api-rate-limit/spec.md": "## MODIFIED Requirements\n\n### Requirement: 每分鐘的上限\n\n改成 120 次。\n",
        "specs/export-queue/spec.md": "## ADDED Requirements\n\n### Requirement: 排隊\n\n排隊。\n",
      })[artifact as string] ?? null;
    const commands = { ...reads(library), change_document, change_capabilities: () => ["api-rate-limit", "export-queue"] };
    await openBoard(board([change("add-export-queue")]), [], commands);
    await userEvent.click(cardOf("add-export-queue"));
    await userEvent.click(await main().findByRole("tab", { name: /^規格/ }));
    await main().findByText("改成 120 次。");
    const links = main().getAllByRole("button", { name: "看正式規格" });
    expect(links).toHaveLength(1);
    await userEvent.click(links[0]);
    expect(await heading("api-rate-limit")).toBeTruthy();
    await userEvent.click(back(" add-export-queue"));
    expect(await heading("add-export-queue")).toBeTruthy();
  });

  it("變更的來源討論已經封存：打開唯讀的記錄，再從它打開轉出的變更", async () => {
    const lists = { active: [], archived: [talk("export-format", { status: "promoted", promotedTo: ["add-rate-limit"] })] };
    const first = board([change("add-export-queue", { fromDiscussions: ["export-format"] })], { discussions: lists, archivedChanges: ARCHIVED });
    const discussion_document = () => ({ content: "# 匯出\n\n## Conclusion\n\n**Decision**: 分兩刀。\n", cuts: [] });
    const { app } = await openBoard(first, [], { ...reads(acme()), discussion_document });
    await userEvent.click(cardOf("add-export-queue"));
    await userEvent.click(await main().findByRole("button", { name: /^export-format/ }));
    expect(await heading("export-format")).toBeTruthy();
    expect(await main().findByText(/分兩刀/)).toBeTruthy();
    expect(app.calls("discussion_document")).toContainEqual({ project: ROOT, slug: "export-format" });
    await userEvent.click(main().getAllByRole("button", { name: /add-rate-limit/ })[0]);
    expect(await main().findByText("有人一直重試。")).toBeTruthy();
    expect(back(" export-format")).toBeTruthy();
  });

  it("討論的背景提到的規格與已封存的討論都打得開，再回得去", async () => {
    const lists = { active: [talk("export-format")], archived: [talk("rate-limit-plan")] };
    const discussion_document = ({ slug }: Record<string, unknown>) => ({
      content: [
        `---\ntopic: ${slug}\nslug: ${slug}\nstatus: concluded\ncreated: 2026-12-20\n---\n`,
        `# Discussion: ${slug}\n`,
        "## Context\n\n先看 api-rate-limit 與 rate-limit-plan。\n",
        "## Rounds\n\n### Round 1 — clarify (2026-12-20)\n\n**Focus**: 格式\n",
        "## Conclusion\n\n**Decision**: 分兩刀\n",
      ].join("\n"),
      cuts: [],
    });
    await openBoard(board([], { discussions: lists }), [], { ...reads(acme()), discussion_document });
    await userEvent.click(cardOf("export-format"));
    await userEvent.click(await main().findByRole("tab", { name: /^背景/ }));
    const mentioned = (name: string) =>
      waitFor(() => {
        const found = document.querySelector<HTMLElement>(`[data-name-chip$=":${name}"]`);
        expect(found).not.toBeNull();
        return found!;
      });
    await userEvent.click(await mentioned("api-rate-limit"));
    expect(await heading("api-rate-limit")).toBeTruthy();
    await userEvent.click(back(" export-format"));
    await userEvent.click(await main().findByRole("tab", { name: /^背景/ }));
    await userEvent.click(await mentioned("rate-limit-plan"));
    expect(await heading("rate-limit-plan")).toBeTruthy();
  });

  it("用別的 app 打開時，說的是規格、手冊頁或已封存的哪一份", async () => {
    const locate = { document_location: ({ document }: Record<string, unknown>) => ({ path: "/x", relative: JSON.stringify(document) }) };
    const { app } = await openBoard(board([], { archivedChanges: ARCHIVED }), [], { ...reads(acme()), ...locate });
    const openWithDefault = async () => {
      await userEvent.click(await main().findByRole("button", { name: /^開啟/ }));
      await userEvent.click(within(await screen.findByRole("menu")).getByRole("menuitem", { name: /預設/ }));
    };
    await goTo("手冊");
    await main().findByText(/從這裡開始/);
    await openWithDefault();
    await goTo("規格");
    await userEvent.click(await here().findByRole("button", { name: "api-rate-limit" }));
    await main().findByText("第 61 次");
    await openWithDefault();
    await userEvent.click(back("規格"));
    await goTo("已封存");
    await userEvent.click(here().getByRole("button", { name: "add-rate-limit" }));
    await main().findByText("有人一直重試。");
    await openWithDefault();
    expect(app.calls("open_document").map(({ document }) => document)).toEqual([
      { kind: "manual", name: "index" },
      { kind: "spec", name: "api-rate-limit" },
      { kind: "archived", name: "2026-12-20-add-rate-limit", artifact: "proposal.md" },
    ]);
  });

  it("規格的詳情開著時打開技能跳窗，不會帶進不能用的對象", async () => {
    onMac();
    await open();
    await goTo("規格");
    await userEvent.click(await here().findByRole("button", { name: "api-rate-limit" }));
    await heading("api-rate-limit");
    await openByKeys();
    expect(picker().queryByText("api-rate-limit")).toBeNull();
  });
});

describe("請 agent 重生過期的手冊", () => {
  const REWRITE = { name: /請 agent 重生這一頁$/ };
  const rewrite = () => main().getByRole<HTMLButtonElement>("button", REWRITE);
  /** 正在寫手冊的 agent。 */
  const writing = (address: string, extra: Partial<Row> = {}) =>
    row({ address, state: "working", work: work({ skill: "speclink-manual" }), ...extra });

  /** 「匯出」過期了，打開它。`starts` 是每次開 agent 的回應。 */
  const openStale = async (starts: () => unknown = () => "t30", rows: Row[] = []) => {
    const library = acme();
    const page = library.manual.pages[1];
    library.manual = { ...library.manual, pages: [library.manual.pages[0], { ...page, stale: true }] };
    let settle: (failed: boolean) => void = () => {};
    const failed_to_start = () => new Promise<boolean>((done) => (settle = done));
    const opened = await openBoard(board(), rows, { ...reads(library), start_agent: starts, failed_to_start });
    await goTo("手冊");
    await userEvent.click(await main().findByRole("button", { name: /^匯出/ }));
    await main().findByText("按「匯出」下載。");
    /** 開好之後過了 3 秒，沒有一開就結束。 */
    const settled = () => act(async () => settle(false));
    return { ...opened, library, page, settled };
  };

  it("開一個新的 agent 只重生這一頁，寫出是誰在做；寫好後換成新的內容，提示框消失", async () => {
    let opened: (address: string) => void = () => {};
    const { app, library, page, setRows } = await openStale(() => new Promise<string>((done) => (opened = done)));
    await app.expectAccessible();
    await userEvent.dblClick(rewrite());
    const start = { project: ROOT, agent: "claude", prompt: "/speclink-manual 只重生 export.md 這一頁，其他頁都不要改，包括 index.md 與 about.md", folder: ROOT, work: { skill: "manual" } };
    expect(app.calls("start_agent")).toEqual([{ start: expect.objectContaining(start) }]);
    expect(rewrite().disabled).toBe(true);
    expect(main().getByText("正在開 agent")).toBeTruthy();

    await act(async () => opened("t30"));
    expect(main().getByText("t30 正在重生這一頁")).toBeTruthy();
    await setRows([writing("t30")]);
    expect(main().getByText("t30 正在重生這一頁")).toBeTruthy();
    expect(rewrite().disabled).toBe(true);
    expect(isOn("手冊")).toBe(true);
    await app.expectAccessible();

    library.manual = { ...library.manual, pages: [library.manual.pages[0], page] };
    library.files["manual/export"] = "# 匯出\n\n改按「下載」。\n";
    await app.sendChanged("acme-web");
    expect(await main().findByText("改按「下載」。")).toBeTruthy();
    expect(main().queryByRole("button", REWRITE)).toBeNull();
    expect(main().queryByText(/正在重生/)).toBeNull();
  });

  it.each([
    ["結束了", []],
    ["停下來了", [writing("t30", { state: "done" })]],
    ["結束而終端機還在", [writing("t30", { agent: "terminal", state: null })]],
  ])("agent 還沒寫好就%s：提示框還在，可以再按", async (_, after) => {
    const { app, setRows, settled } = await openStale();
    await userEvent.click(rewrite());
    await setRows([writing("t30")]);
    await settled();
    expect(rewrite().disabled).toBe(true);
    await setRows(after);
    await waitFor(() => expect(rewrite().disabled).toBe(false));
    expect(main().queryByText(/正在重生/)).toBeNull();
    await userEvent.click(rewrite());
    expect(app.calls("start_agent")).toHaveLength(2);
  });

  it("剛開好、還沒開始做時閒著：不當成停下來，做過之後閒下來才是", async () => {
    const { setRows, settled } = await openStale();
    await userEvent.click(rewrite());
    await setRows([writing("t30", { state: "idle" })]);
    await settled();
    expect(main().getByText("t30 正在重生這一頁")).toBeTruthy();
    expect(rewrite().disabled).toBe(true);
    await setRows([writing("t30")]);
    await setRows([writing("t30", { state: "idle" })]);
    await waitFor(() => expect(rewrite().disabled).toBe(false));
    expect(main().queryByText(/正在重生/)).toBeNull();
  });

  it("開好之後一直沒有開始做：過了 30 秒可以再按", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app, setRows, settled } = await openStale();
    await userEvent.click(rewrite());
    await setRows([writing("t30", { state: "idle" })]);
    await settled();
    await act(() => vi.advanceTimersByTimeAsync(20000));
    expect(rewrite().disabled).toBe(true);
    await act(() => vi.advanceTimersByTimeAsync(10000));
    expect(rewrite().disabled).toBe(false);
    await userEvent.click(rewrite());
    expect(app.calls("start_agent")).toHaveLength(2);
  });

  it("agent 停下來問問題時，寫出它在等回答", async () => {
    const { setRows } = await openStale();
    await userEvent.click(rewrite());
    await setRows([writing("t30", { state: "blocked" })]);
    expect(main().getByText("t30 在等你回答")).toBeTruthy();
    expect(rewrite().disabled).toBe(true);
  });

  it("別的頁不受影響，切回來時仍寫出是誰在做", async () => {
    const { library, app, setRows } = await openStale();
    library.manual = { ...library.manual, pages: library.manual.pages.map((page) => ({ ...page, stale: true })) };
    await app.sendChanged("acme-web");
    await userEvent.click(rewrite());
    await setRows([writing("t30")]);
    await userEvent.click(main().getByRole("button", { name: /^手冊首頁/ }));
    await main().findByText(/從這裡開始/);
    expect(rewrite().disabled).toBe(false);
    expect(main().queryByText(/^t30/)).toBeNull();
    await goTo("變更");
    await goTo("手冊");
    await userEvent.click(main().getByRole("button", { name: /^匯出/ }));
    expect(await main().findByText("t30 正在重生這一頁")).toBeTruthy();
  });

  it("不知道在寫哪一頁的，只寫出有 agent 在寫手冊，仍然可以按", async () => {
    await openStale(undefined, [writing("t9")]);
    expect(main().getByText("t9 正在寫手冊")).toBeTruthy();
    expect(rewrite().disabled).toBe(false);
  });

  it("專案沒有手冊的技能：在提示框裡說明要安裝哪一份，按鈕打開「AI 工具」", async () => {
    const { app } = await openStale(() => Promise.reject({ kind: "skillMissing", agent: "claude" }));
    await userEvent.click(rewrite());
    const problem = within(await main().findByRole("alert"));
    expect(problem.getByText("acme-web 沒有 Claude Code 的 Speclink 技能")).toBeTruthy();
    expect(problem.getByText("speclink update")).toBeTruthy();
    expect(screen.queryByText("Notifications")?.querySelector("li")).toBeFalsy();
    await app.expectAccessible();
    await userEvent.click(problem.getByRole("button", { name: "到「AI 工具」安裝" }));
    expect(await main().findByRole("button", { name: "專案設定", pressed: true })).toBeTruthy();
  });

  it("開不起來：原因寫在提示框裡，再按一次就收起來", async () => {
    let refuse = true;
    await openStale(() => (refuse ? Promise.reject({ kind: "failed", reason: "hc 沒有回應" }) : "t30"));
    await userEvent.click(rewrite());
    expect(await main().findByRole("alert")).toHaveProperty("textContent", "hc 沒有回應");
    expect(rewrite().disabled).toBe(false);
    refuse = false;
    await userEvent.click(rewrite());
    expect(main().queryByRole("alert")).toBeNull();
    expect(main().getByText("t30 正在重生這一頁")).toBeTruthy();
  });

  it.each([
    ["手冊的另一頁", async () => {
      await userEvent.click(main().getByRole("button", { name: /^手冊首頁/ }));
      await main().findByText(/從這裡開始/);
    }],
    ["「變更」", () => goTo("變更")],
  ])("還在開時換到%s才開不起來：以提示說明原因", async (_, leave) => {
    let refuse = () => {};
    await openStale(() => new Promise((_, reject) => (refuse = () => reject({ kind: "failed", reason: "hc 沒有回應" }))));
    await userEvent.click(rewrite());
    await leave();
    expect(screen.queryByText("hc 沒有回應")).toBeNull();
    await act(async () => refuse());
    const shown = (await screen.findAllByText("hc 沒有回應")).filter((one) => !one.closest("[hidden]"));
    expect(shown).toHaveLength(1);
    expect(main().queryByRole("alert")).toBeNull();
  });

  it("沒有手冊時請 agent 產生，寫好後就是手冊", async () => {
    const library = acme();
    const { manual } = library;
    library.manual = manualIndex();
    const { app, setRows } = await openBoard(board(), [], { ...reads(library), start_agent: () => "t30" });
    await goTo("手冊");
    const write = () => main().getByRole<HTMLButtonElement>("button", { name: /請 agent 產生手冊$/ });
    expect(await main().findByText("尚無手冊")).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(write());
    expect(app.calls("start_agent")).toEqual([{ start: expect.objectContaining({ prompt: "/speclink-manual", work: { skill: "manual" } }) }]);
    await setRows([writing("t30")]);
    expect(main().getByText("t30 正在寫手冊")).toBeTruthy();
    expect(write().disabled).toBe(true);
    library.manual = manual;
    await app.sendChanged("acme-web");
    expect(await main().findByText(/從這裡開始/)).toBeTruthy();
  });

  it.each<[string, () => unknown, string]>([
    ["還不知道裝了哪些 agent", () => new Promise(() => {}), "還在確認可用的 agent"],
    ["一種都沒有安裝", () => agentList({}, { agents: [] }), "找不到有 speclink 技能的 agent"],
    ["能用技能的都隱藏了", () => agentList({ claude: { hidden: true }, codex: { hidden: true }, pi: { hidden: true } }), "找不到有 speclink 技能的 agent"],
  ])("%s：不能產生手冊，寫出原因", async (_, list_agents, reason) => {
    const library = acme();
    library.manual = manualIndex();
    const { app } = await openBoard(board(), [], { ...reads(library), list_agents });
    await goTo("手冊");
    expect(await main().findByText(reason)).toBeTruthy();
    const write = main().getByRole<HTMLButtonElement>("button", { name: /請 agent 產生手冊$/ });
    expect(write.disabled).toBe(true);
    await userEvent.click(write);
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("沒有手冊、已經有 agent 在寫的，不再開一個", async () => {
    const library = acme();
    library.manual = manualIndex();
    await openWith(library, board(), [writing("t9")]);
    await goTo("手冊");
    expect(await main().findByText("t9 正在寫手冊")).toBeTruthy();
    expect(main().getByRole<HTMLButtonElement>("button", { name: /請 agent 產生手冊$/ }).disabled).toBe(true);
  });
});
