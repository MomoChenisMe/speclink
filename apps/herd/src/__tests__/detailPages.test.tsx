// 從看板打開的整頁詳情：怎麼進去與回來、內容從哪裡讀、開工與其他動作、用別的 app 打開文件。
// 詳情頁自己的內容見 packages/ui 的 changeDetailPage 與 discussionDetailPage 測試。
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { drop } from "./fakeDrag";
import { listed, main } from "./fakeTerminals";
import { onMac, press as pressShortcut } from "./onMac";
import { board, group, herdState, openMenu, project, row, speclinkStatus, work } from "./openApp";
import { cardOf, change, coded, column, COPY, flow, openBoard, openProject, ready, ROOT, stamped, started, talk } from "./openBoard";
import { isTicked, openByKeys, picker } from "./pickerParts";

vi.mock("@dnd-kit/core", async (original) => (await import("./fakeDrag")).withFakeDrag(await original()));

const TASK = { first: "tsk_01MAMD0MDXA1NDTSN8150PN1HA", second: "tsk_01MAMD0MDX5B2NDDNQAY3B5XTW" };
const TASKS = [
  "## 1. 佇列",
  "",
  `- [x] 1.1 建立佇列 <!-- speclink-task:${TASK.first} -->`,
  `- [ ] 1.2 逐列寫出 <!-- speclink-task:${TASK.second} -->`,
].join("\n");

/** 變更資料夾裡的檔案；測試可以改它，像 agent 改了檔案。 */
const filesOf = (extra: Record<string, string> = {}): Record<string, string> => ({
  "proposal.md": "## Why\n\n大量匯出會逾時。\n",
  "tasks.md": TASKS,
  "specs/export-queue/spec.md": "## ADDED Requirements\n\n### Requirement: 排隊匯出\n\n匯出 SHALL 排隊。\n",
  ...extra,
});
const reading = (files = filesOf()) => ({
  change_document: ({ artifact }: Record<string, unknown>) => files[artifact as string] ?? null,
  change_capabilities: () => ["export-queue"],
  discussion_document: () => ({ content: "# 匯出\n\n先排隊再寫檔。\n", cuts: [] }),
});

const applying = (name: string) => work({ change: name, skill: "speclink-apply" });
const step = { kind: "skill", skill: "speclink-apply" } as const;
const queue = change("add-export-queue");
/** 只有 `export-format` 這一場討論。 */
const TALKING = { active: [talk("export-format")], archived: [] };

/** 詳情的外框；沒有打開詳情時是 null。 */
const page = () => document.querySelector<HTMLElement>("[data-change-detail], [data-discussion-detail]");
/** 正在看的詳情是哪一個。 */
const shown = () => page() && page()!.querySelector("[data-detail-identity] h1")!.textContent;
const inPage = () => within(page()!);
/** 標題列右邊的動作。 */
const actions = () => within(document.querySelector<HTMLElement>("[data-detail-actions]")!);
const back = (to: string) => main().getByRole("button", { name: `返回${to}` });
const isOnBoard = () => page() === null && column("proposed").closest("[inert]") === null;

const open = async (name: string) => {
  await userEvent.click(cardOf(name));
  await waitFor(() => expect(shown()).toBe(name));
};
/** 看板上只有 `add-export-queue`，打開它的詳情。 */
const openQueue = async (commands: Parameters<typeof openBoard>[2] = reading(), rows: Parameters<typeof openBoard>[1] = []) => {
  const opened = await openBoard(board([queue]), rows, commands);
  await open("add-export-queue");
  return opened;
};
const goTo = async (doc: string) => userEvent.click(inPage().getByRole("tab", { name: new RegExp(`^${doc}`) }));
const menuOf = async (scope: ReturnType<typeof within>, name: string) => {
  await userEvent.click(scope.getByRole("button", { name }));
  return within(await screen.findByRole("menu"));
};
const press = (key: string, extra: KeyboardEventInit = {}, on: Element = document.body) =>
  act(async () => void fireEvent.keyDown(on, { key, ...extra }));

afterEach(() => vi.unstubAllGlobals());

describe("打開整頁詳情", () => {
  it("點沒有 agent 的變更：主區換成它的詳情，先顯示提案；看板藏起來", async () => {
    const { app } = await openQueue();
    expect(await inPage().findByText("大量匯出會逾時。")).toBeTruthy();
    expect(inPage().getByRole("tab", { name: "提案" }).getAttribute("aria-selected")).toBe("true");
    expect(app.calls("change_document")).toContainEqual({ project: ROOT, change: "add-export-queue", artifact: "proposal.md" });
    expect(column("proposed").closest("[inert]")).not.toBeNull();
    expect(main().queryByRole("heading", { name: "提案中" })).toBeNull();
    await app.expectAccessible();
  });

  it("hc 停了：主區換成連線說明，左欄仍標示在看哪個專案；接上之後回到同一個詳情", async () => {
    const { app } = await openQueue();
    const section = await group("acme-web");
    const marks = () => [".bg-primary", ".bg-primary\\/12"].map((mark) => section.querySelectorAll(mark).length);
    expect(marks()).toEqual([1, 1]);
    await app.send({ ...listed([]), connection: { state: "notRunning", version: null } });
    expect([page(), marks()]).toEqual([null, [1, 1]]);
    await app.send(listed([]));
    await waitFor(() => expect(shown()).toBe("add-export-queue"));
  });

  it("點沒有 agent 的討論：顯示那場討論", async () => {
    const { app } = await openBoard(board([], { discussions: TALKING }), [], reading());
    await open("export-format");
    expect(await inPage().findByText("先排隊再寫檔。")).toBeTruthy();
    expect(app.calls("discussion_document")).toContainEqual({ project: ROOT, slug: "export-format" });
    await app.expectAccessible();
  });

  it("有 agent 在做的：點卡片進入終端機；從它的「⋯」選「看整頁詳情」，agent 不受影響", async () => {
    const rows = [
      row({ work: applying("bulk-export") }),
      row({ address: "t19a", work: work({ discussion: "export-format", skill: "speclink-discuss" }) }),
    ];
    const { app, terminals } = await openBoard(board([started("bulk-export")], { discussions: TALKING }), rows, reading());
    for (const [name, address] of [["bulk-export", "t17p"], ["export-format", "t19a"]]) {
      const menu = await menuOf(within(cardOf(name)), `${address} 的選單`);
      await userEvent.click(menu.getByRole("menuitem", { name: "看整頁詳情" }));
      await waitFor(() => expect(shown()).toBe(name));
      await userEvent.click(back("看板"));
    }
    expect(terminals.opened).toHaveLength(0);
    expect([app.calls("interrupt_agent"), app.calls("close_agents")]).toEqual([[], []]);

    await userEvent.click(cardOf("bulk-export"));
    await terminals.ready("t17p");
  });

  it("沒有 agent 的卡片：選單裡沒有「看整頁詳情」，最下面也沒有多一條線", async () => {
    await openBoard(board([queue]));
    const menu = await menuOf(within(cardOf("add-export-queue")), "add-export-queue 的選單");
    expect(menu.queryByRole("menuitem", { name: "看整頁詳情" })).toBeNull();
    expect(screen.getByRole("menu").lastElementChild!.textContent).toBe("更多技能");
  });
});

it("整頁詳情開著時按 ⌘T：開在它的專案，不是清單上的第一個", async () => {
  onMac();
  const { app } = await openBoard(board([queue]), [], { ...reading(), start_agent: () => new Promise(() => {}) });
  await app.send(herdState({ projects: [project("acme-api"), project("acme-web")] }));
  await open("add-export-queue");
  await act(async () => void pressShortcut("t"));
  expect(app.calls("start_agent")).toMatchObject([{ start: { project: ROOT } }]);
});

describe("從詳情打開技能跳窗", () => {
  const discussions = { active: [talk("export-format", { status: "concluded" })], archived: [] };

  it.each(["add-export-queue", "export-format"])("%s：⌘⇧N 與「⋯」的「更多技能」都先選好它，Esc 只關掉跳窗", async (name) => {
    onMac();
    const { app } = await openBoard(board([queue, change("add-export-page")], { discussions }), [], reading());
    await open(name);
    await openByKeys();
    await waitFor(() => expect(isTicked(name)).toBe(true));
    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(shown()).toBe(name);

    const more = actions().getByRole("button", { name: `${name} 的選單` });
    const menu = await menuOf(actions(), `${name} 的選單`);
    await userEvent.click(menu.getByRole("menuitem", { name: "更多技能" }));
    await waitFor(() => expect(isTicked(name)).toBe(true));
    await userEvent.click(picker().getByRole("button", { name: "關閉" }));
    await waitFor(() => expect(document.activeElement).toBe(more));
    expect(shown()).toBe(name);
    await app.expectAccessible();
  });
});

describe("回到原本的地方", () => {
  it.each([
    ["左上角的按鈕", () => userEvent.click(back("看板"))],
    ["Esc", () => press("Escape")],
  ])("%s：回到看板，捲動位置與搜尋的文字都在", async (_, leave) => {
    await openBoard(board([queue, change("add-export-page")]), [], reading());
    const search = main().getByPlaceholderText<HTMLInputElement>("搜尋看板卡片…");
    await userEvent.type(search, "queue");
    const scroller = column("proposed").querySelector<HTMLElement>(".overflow-y-auto")!;
    scroller.scrollTop = 120;
    await open("add-export-queue");
    await leave();
    expect(isOnBoard()).toBe(true);
    expect(search.isConnected && search.value).toBe("queue");
    expect(scroller.isConnected && scroller.scrollTop).toBe(120);
  });

  it("macOS 上 Esc 也一樣", async () => {
    onMac();
    await openQueue();
    await press("Escape");
    expect(isOnBoard()).toBe(true);
  });

  it("選單或對話框開著時，Esc 只關掉它", async () => {
    await openQueue();
    await menuOf(actions(), "更多動作");
    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
    expect(shown()).toBe("add-export-queue");

    await userEvent.click((await menuOf(actions(), "更多動作")).getByRole("menuitem", { name: "刪除" }));
    await screen.findByRole("alertdialog");
    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(shown()).toBe("add-export-queue");
    await press("Escape");
    expect(isOnBoard()).toBe(true);
  });

  it.each<[string, KeyboardEventInit]>([
    ["按住不放時重複的", { repeat: true }],
    ["加了修飾鍵的", { metaKey: true }],
  ])("%s Esc 不算", async (_, extra) => {
    await openQueue();
    await press("Escape", extra);
    expect(shown()).toBe("add-export-queue");
  });

  it("從變更點到來源討論、再點回另一個變更：一層一層回去", async () => {
    const lists = { active: [talk("export-format", { promotedTo: ["add-export-queue", "add-export-page"] })], archived: [] };
    const from = { fromDiscussions: ["export-format"] };
    await openBoard(board([change("add-export-queue", from), change("add-export-page", from)], { discussions: lists }), [], reading());
    await open("add-export-queue");
    await userEvent.click(inPage().getByRole("button", { name: /export-format/ }));
    await waitFor(() => expect(shown()).toBe("export-format"));
    await userEvent.click(inPage().getByRole("button", { name: /add-export-page/ }));
    await waitFor(() => expect(shown()).toBe("add-export-page"));
    await userEvent.click(inPage().getByRole("button", { name: "add-export-queue" }));
    await waitFor(() => expect(shown()).toBe("add-export-queue"));

    await userEvent.click(back(" add-export-page"));
    await userEvent.click(back(" export-format"));
    expect(shown()).toBe("export-format");
    await userEvent.click(back(" add-export-queue"));
    expect(shown()).toBe("add-export-queue");
    await userEvent.click(back("看板"));
    expect(isOnBoard()).toBe(true);
  });

  it("從左欄點別的：不再回到詳情", async () => {
    const { terminals } = await openQueue(reading(), [row()]);
    await openProject();
    expect(isOnBoard()).toBe(true);

    await open("add-export-queue");
    await userEvent.click(within(await group("acme-web")).getByRole("button", { name: / t17p / }));
    await terminals.ready("t17p");
    await openProject();
    await waitFor(() => expect(isOnBoard()).toBe(true));
  });

  it.each([
    ["設定", () => userEvent.click(screen.getByRole("button", { name: "設定" }))],
    [
      "專案設定",
      async () => {
        const menu = await openMenu("acme-web");
        await userEvent.click(await menu.findByRole("menuitem", { name: "專案設定…" }));
      },
    ],
  ])("打開%s再按 Esc：只離開設定，還是同一頁詳情", async (_, openSettings) => {
    await openQueue();
    await openSettings();
    await waitFor(() => expect(page()).toBeNull());
    await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
    await press("Escape");
    await waitFor(() => expect(shown()).toBe("add-export-queue"));
  });

  it("詳情收起來的時候專案的設定壞了：回來是專案頁，標題列也是專案的", async () => {
    let state: "ready" | "broken" = "ready";
    await openQueue({ ...reading(), project_speclink: () => speclinkStatus({ state, reason: "讀不懂" } as never) });
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    state = "broken";
    await press("Escape");
    expect(await main().findByText("讀不懂")).toBeTruthy();
    await waitFor(() => expect(main().getByRole("tab", { name: /^Agent/ })).toBeTruthy());
    expect(main().queryByRole("button", { name: /^返回/ })).toBeNull();
  });

  it("打開詳情之後，剛才按下去開的 agent 不會把主區換走", async () => {
    const { setRows, terminals } = await openBoard(board([queue]), [], { ...reading(), start_agent: () => "t18k" });
    await userEvent.click(screen.getByRole("button", { name: "在 acme-web 開新的 agent" }));
    await open("add-export-queue");
    await setRows([row({ address: "t18k" })]);
    expect(shown()).toBe("add-export-queue");
    expect(terminals.opened).toHaveLength(0);
  });
});

describe("從路線圖打開", () => {
  const mode = () => main().getByRole("tab", { name: /^(看板|路線圖)$/, selected: true }).textContent;
  const list = () => document.querySelector<HTMLElement>("[data-roadmap]")!;
  const isOnRoadmap = () => page() === null && mode() === "路線圖" && list().closest("[inert]") === null;
  /** 打開 acme-web，切到路線圖，再打開 `add-export-queue` 的詳情。 */
  const openFromRoadmap = async () => {
    const opened = await openBoard(board([queue, change("add-export-page")]), [], reading());
    await userEvent.click(main().getByRole("tab", { name: "路線圖" }));
    const scroller = list();
    scroller.scrollTop = 80;
    await userEvent.click(within(scroller).getByRole("button", { name: /^add-export-queue(?! 的選單)/ }));
    await waitFor(() => expect(shown()).toBe("add-export-queue"));
    return { ...opened, scroller };
  };

  it.each([
    ["左上角的按鈕", () => userEvent.click(back("路線圖"))],
    ["Esc", () => press("Escape")],
  ])("點沒有 agent 的列打開詳情；%s回到路線圖，捲動位置不變", async (_, leave) => {
    const { app, scroller } = await openFromRoadmap();
    expect(await inPage().findByText("大量匯出會逾時。")).toBeTruthy();
    expect(scroller.closest("[inert]")).not.toBeNull();
    await app.expectAccessible();
    await leave();
    expect(isOnRoadmap()).toBe(true);
    expect(list()).toBe(scroller);
    expect(scroller.scrollTop).toBe(80);
  });

  it("在詳情按 ⌘F：回去仍是路線圖，不會換成看板", async () => {
    await openFromRoadmap();
    await press("f", { metaKey: true });
    expect(shown()).toBe("add-export-queue");
    await press("Escape");
    expect(isOnRoadmap()).toBe(true);
  });

  it("詳情開著時變更封存了：按鈕寫回到路線圖", async () => {
    const { app, backend } = await openFromRoadmap();
    backend.board = board([], { archivedChanges: [{ datedName: "2026-12-25-add-export-queue", date: "2026-12-25", name: "add-export-queue" }] });
    await app.sendChanged("acme-web");
    await userEvent.click(await main().findByRole("button", { name: "回到路線圖" }));
    expect(isOnRoadmap()).toBe(true);
  });
});

describe("詳情的內容", () => {
  it("任務、規格與排程都看得到；還沒寫的設計說明沒有", async () => {
    await openBoard(board([queue, change("add-export-page")]), [], reading());
    await open("add-export-queue");
    await goTo("任務");
    expect(await inPage().findByText("逐列寫出")).toBeTruthy();
    await goTo("規格");
    expect(await inPage().findAllByText("排隊匯出")).not.toHaveLength(0);
    await goTo("設計");
    expect(await inPage().findByText("（此 change 無設計文件）")).toBeTruthy();
    await goTo("排程");
    expect(await inPage().findByText("尚無前置")).toBeTruthy();
  });

  it("檔案改變：內容跟著更新，停在原本那一份文件，捲動位置不變", async () => {
    const files = filesOf();
    const { app } = await openQueue(reading(files));
    await goTo("任務");
    await inPage().findByText("逐列寫出");
    const scroller = page()!.querySelector("[data-detail-reading]")!;
    scroller.scrollTop = 90;
    files["tasks.md"] = TASKS.replace("逐列寫出", "一次寫完");
    await app.sendChanged("acme-web");
    expect(await inPage().findByText("一次寫完")).toBeTruthy();
    expect(scroller.isConnected && scroller.scrollTop).toBe(90);
    expect(inPage().getByRole("tab", { name: /^任務/ }).getAttribute("aria-selected")).toBe("true");
  });

  it("品質關卡進行中：看得到紀錄", async () => {
    const rounds = [{ index: 1, scope: ["src/csv.rs"], findings: [], notes: [] }];
    const { app } = await openBoard(board([started("bulk-export", 7, { ...coded, reviewStatus: "inReview" })]), [], {
      ...reading(),
      station_ticket: () => ({ rounds }),
    });
    await open("bulk-export");
    await goTo("審查");
    expect(app.calls("station_ticket")).toContainEqual({ project: ROOT, change: "bulk-export", station: "review" });
    expect(await inPage().findAllByText(/第 1 輪/)).not.toHaveLength(0);
  });

  it("一份文件讀不到：寫出原因，其他文件照常可以看", async () => {
    const files = reading();
    await openQueue({
      ...files,
      change_document: (args: Record<string, unknown>) =>
        args.artifact === "design.md" ? Promise.reject("Permission denied (os error 13)") : files.change_document(args),
    });
    expect(await inPage().findByText("大量匯出會逾時。")).toBeTruthy();
    await goTo("設計");
    expect(await inPage().findByText("讀不到這份文件：Permission denied (os error 13)")).toBeTruthy();
  });

  it("文件裡的連結用瀏覽器打開，不讓視窗自己換頁；不是網址的說明打不開", async () => {
    const files = filesOf({ "proposal.md": "## Why\n\n見 [設計稿](https://example.com/a) 與 [設計](design.md)。\n" });
    const { app } = await openQueue({
      ...reading(files),
      open_url: ({ url }) => (url === "design.md" ? Promise.reject("error.notWebAddress") : null),
    });
    // 回傳 false 是已經攔下來。
    const link = async (name: string) => inPage().findByRole("link", { name });
    await act(async () => expect(fireEvent.click(await link("設計稿"))).toBe(false));
    expect(app.calls("open_url")).toEqual([{ url: "https://example.com/a" }]);
    await act(async () => expect(fireEvent.click(await link("設計"))).toBe(false));
    expect(await screen.findByText("只能打開 http 與 https 的網址")).toBeTruthy();
    // 右鍵選單的「打開連結」也會讓視窗自己換頁。
    expect(fireEvent.contextMenu(await link("設計稿"))).toBe(false);
    expect(fireEvent.contextMenu(inPage().getByText(/^見/))).toBe(true);
  });

  it("討論的記錄讀不到：寫出原因", async () => {
    await openBoard(board([], { discussions: TALKING }), [], { discussion_document: () => Promise.reject("error.discussionGone") });
    await open("export-format");
    expect(await inPage().findByText("讀不到這份文件：找不到這場討論，它可能剛封存或刪除")).toBeTruthy();
  });

  it("看板讀不到了：寫出原因，已經讀到的內容留著", async () => {
    const { app, backend } = await openQueue();
    await inPage().findByText("大量匯出會逾時。");
    backend.failure = "error.noSpecs";
    await app.sendChanged("acme-web");
    expect((await main().findByRole("alert")).textContent).toContain("這個專案的資料夾裡沒有規格");
    expect(inPage().getByText("大量匯出會逾時。")).toBeTruthy();
  });

  it.each([
    ["封存了", [{ datedName: "2026-12-25-add-export-queue", date: "2026-12-25", name: "add-export-queue" }], "add-export-queue 已經封存", ["回到看板", "打開已封存的那一份"]],
    ["刪除了", [], "找不到 add-export-queue，它可能已經刪除，或檔案讀不到", ["回到看板"]],
  ])("詳情開著時變更被%s：說明原因，並回得去看板", async (_, archivedChanges, title, buttons) => {
    const { app, backend } = await openQueue();
    backend.board = board([], { archivedChanges });
    await app.sendChanged("acme-web");
    const said = (await main().findByText(title)).parentElement!;
    expect(within(said).getAllByRole("button").map((one) => one.textContent)).toEqual(buttons);
    expect(page()).toBeNull();
    await app.expectAccessible();
    await userEvent.click(main().getByRole("button", { name: "回到看板" }));
    expect(isOnBoard()).toBe(true);
  });

  it("來源討論已經封存：打開唯讀的記錄，再回得去變更", async () => {
    const lists = { active: [], archived: [talk("export-format")] };
    await openBoard(board([change("add-export-queue", { fromDiscussions: ["export-format"] })], { discussions: lists }), [], reading());
    await open("add-export-queue");
    await userEvent.click(inPage().getByRole("button", { name: /export-format/ }));
    expect(await main().findByRole("heading", { level: 1, name: "export-format" })).toBeTruthy();
    expect(page()).toBeNull();
    await userEvent.click(back(" add-export-queue"));
    expect(shown()).toBe("add-export-queue");
  });
});

describe("在詳情裡開工與跑下一步", () => {
  it("看完就開工：主區停在詳情，右上角寫出 agent；按它進入終端機", async () => {
    const { app, setRows, terminals } = await openBoard(flow([queue]), [], { ...reading(), start_agent: () => "t18k" });
    await open("add-export-queue");
    // 一定會開新的，所以只帶標誌，旁邊和提示都不寫。
    const start = actions().getByRole("button", { name: "Claude Code 開工" });
    expect(start.title).toBe("");
    expect(actions().queryByText(/^開新的/)).toBeNull();
    await userEvent.click(start);
    await userEvent.click(actions().getByRole("button", { name: "用 worktree" }));
    expect(app.calls("start_agent")).toMatchObject([
      { start: { prompt: "/speclink-apply-with-worktree add-export-queue", work: { change: "add-export-queue" } } },
    ]);
    await setRows([row({ address: "t18k", work: applying("add-export-queue"), step })]);
    expect(shown()).toBe("add-export-queue");
    expect(terminals.opened).toHaveLength(0);
    const agent = actions().getByRole("button", { name: /t18k 實作 工作中$/ });
    await app.expectAccessible();
    await userEvent.click(agent);
    await terminals.ready("t18k");
  });

  it("被擋住：沒有「開工」，寫出在等哪兩個", async () => {
    const waiting = change("add-export-page", { wave: 2, blockedBy: ["add-export-queue", "add-export-storage"] });
    await openBoard(board([waiting]), [], reading());
    await open("add-export-page");
    expect(actions().queryByRole("button", { name: /開工/ })).toBeNull();
    expect(actions().getByText("等待：add-export-queue、add-export-storage")).toBeTruthy();
  });

  it("下一步送給正在做它的 agent，和卡片相同", async () => {
    const rows = [row({ address: "t18k", state: "done", work: applying("bulk-export") })];
    const { app } = await openBoard(board([started("bulk-export", 7, coded)]), rows, reading());
    const menu = await menuOf(within(cardOf("bulk-export")), "bulk-export 的選單");
    await userEvent.click(menu.getByRole("menuitem", { name: "看整頁詳情" }));
    await waitFor(() => expect(shown()).toBe("bulk-export"));
    expect(actions().getByText("送給 t18k")).toBeTruthy();
    await userEvent.click(actions().getByRole("button", { name: "品質關卡" }));
    expect(app.calls("send_work")).toHaveLength(1);
    expect(shown()).toBe("bulk-export");
  });

  it("討論也有下一步", async () => {
    const lists = { active: [talk("export-format", { status: "concluded", concluded: true })], archived: [] };
    const { app } = await openBoard(board([], { discussions: lists }), [], { ...reading(), start_agent: () => "t18k" });
    await open("export-format");
    await userEvent.click(actions().getByRole("button", { name: /寫提案$/ }));
    expect(app.calls("start_agent")).toMatchObject([{ start: { work: { discussion: "export-format", skill: "propose" } } }]);
    expect(shown()).toBe("export-format");
  });
});

describe("詳情裡的其他動作", () => {
  const REPORT = { change_id: "add-export-queue", dimensions: [], findings: [], artifacts_analyzed: ["proposal"], artifacts_missing: [] };

  it("分析：結果顯示在頁內；失敗時寫出原因", async () => {
    let fail = false;
    const { app } = await openQueue({
      ...reading(),
      analyze_change: () =>
        fail ? Promise.reject("error.changeGone") : { validate: { valid: true, errors: [] }, analyze: REPORT },
    });
    await userEvent.click(actions().getByRole("button", { name: "分析" }));
    expect(await inPage().findByText("結構驗證通過")).toBeTruthy();
    expect(app.calls("analyze_change")).toEqual([{ project: ROOT, change: "add-export-queue" }]);
    await userEvent.click(actions().getByRole("button", { name: "分析" }));
    expect(inPage().queryByText("結構驗證通過")).toBeNull();
    fail = true;
    await userEvent.click(actions().getByRole("button", { name: "分析" }));
    expect(await inPage().findByText("找不到這個變更，它可能剛封存或刪除")).toBeTruthy();
  });

  it("退回提案中：先確認；已經做過的寫出原因", async () => {
    const refused = JSON.stringify({ kind: "revertBlocked", checkedTasks: 3, touchedFiles: [] });
    const { app } = await openBoard(board([started("bulk-export")]), [], {
      ...reading(),
      revert_change: () => Promise.reject(refused),
    });
    await open("bulk-export");
    await userEvent.click(actions().getByRole("button", { name: "退回提案中" }));
    const dialog = within(await screen.findByRole("alertdialog", { name: "退回提案中？" }));
    expect(app.calls("revert_change")).toEqual([]);
    await userEvent.click(dialog.getByRole("button", { name: "退回" }));
    const why = within(await screen.findByRole("alertdialog", { name: "無法退回提案中" }));
    expect(why.getByText("可於任務分頁取消勾選後重試。")).toBeTruthy();
    await userEvent.click(why.getByRole("button"));
    expect(shown()).toBe("bulk-export");
  });

  const remove = async () => {
    await userEvent.click((await menuOf(actions(), "更多動作")).getByRole("menuitem", { name: "刪除" }));
    return within(await screen.findByRole("alertdialog", { name: "刪除變更？" }));
  };

  it("刪除提案：確認後主區回到看板，看板上沒有它", async () => {
    const { app, backend } = await openBoard(board([queue, change("add-export-history")]), [], {
      ...reading(),
      delete_change: () => void (backend.board = board([queue])),
    });
    await open("add-export-history");
    const dialog = await remove();
    expect(dialog.getByText(/add-export-history/)).toBeTruthy();
    await app.expectAccessible();
    expect(app.calls("delete_change")).toEqual([]);
    await userEvent.click(dialog.getByRole("button", { name: "刪除" }));
    expect(app.calls("delete_change")).toEqual([{ project: ROOT, change: "add-export-history" }]);
    await waitFor(() => expect(isOnBoard()).toBe(true));
    await waitFor(() => expect(cardOf("add-export-history")).toBeNull());
  });

  it("還在刪的時候去看別的變更：刪完後停在正在看的那一頁", async () => {
    let finish = () => {};
    const { app } = await openBoard(board([queue, change("add-export-page")]), [], {
      ...reading(),
      delete_change: () => new Promise<void>((done) => (finish = done)),
    });
    await open("add-export-queue");
    await userEvent.click((await remove()).getByRole("button", { name: "刪除" }));
    await waitFor(() => expect(app.calls("delete_change")).toHaveLength(1));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    await press("Escape");
    await open("add-export-page");
    await act(async () => finish());
    expect(shown()).toBe("add-export-page");
  });

  it("刪不掉：停在詳情，寫出原因", async () => {
    await openQueue({ ...reading(), delete_change: () => Promise.reject("Permission denied") });
    await userEvent.click((await remove()).getByRole("button", { name: "刪除" }));
    expect(await screen.findByText("Permission denied")).toBeTruthy();
    expect(shown()).toBe("add-export-queue");
  });

  it("勾任務：用任務的 ID；寫不進去時恢復成沒有勾，寫出原因", async () => {
    let fail = false;
    const { app } = await openBoard(board([started("bulk-export")]), [], {
      ...reading(),
      set_task_done: () => (fail ? Promise.reject("error.changeGone") : null),
    });
    await open("bulk-export");
    await goTo("任務");
    const box = () => inPage().getByRole("checkbox", { name: "任務 2" });
    await inPage().findByText("逐列寫出");
    const reads = app.calls("read_board").length;
    await userEvent.click(box());
    expect(app.calls("set_task_done")).toEqual([{ project: ROOT, change: "bulk-export", task: TASK.second, done: true }]);
    await waitFor(() => expect(app.calls("read_board").length).toBeGreaterThan(reads));

    // 檔案沒有真的改變，重讀之後又是沒有勾。
    await waitFor(() => expect(box().getAttribute("aria-checked")).toBe("false"));
    fail = true;
    await userEvent.click(box());
    expect(await inPage().findByText("寫回失敗：找不到這個變更，它可能剛封存或刪除")).toBeTruthy();
    expect(box().getAttribute("aria-checked")).toBe("false");
  });

  it("全部已完成與重置任務；寫不進去時寫出原因並重讀", async () => {
    let fail = false;
    const { app } = await openBoard(board([started("bulk-export")]), [], {
      ...reading(),
      set_all_tasks: () => (fail ? Promise.reject("Permission denied") : null),
    });
    await open("bulk-export");
    await goTo("任務");
    await userEvent.click(await inPage().findByRole("button", { name: "全部已完成" }));
    await userEvent.click(await inPage().findByRole("button", { name: "重置任務" }));
    expect(app.calls("set_all_tasks")).toEqual([
      { project: ROOT, change: "bulk-export", done: true },
      { project: ROOT, change: "bulk-export", done: false },
    ]);
    fail = true;
    const reads = app.calls("read_board").length;
    await userEvent.click(inPage().getByRole("button", { name: "全部已完成" }));
    expect(await screen.findByText("Permission denied")).toBeTruthy();
    await waitFor(() => expect(app.calls("read_board").length).toBeGreaterThan(reads));
  });

  it("移動任務：說出從第幾項移到第幾項；讀到移動之後的看板前，清單不能再動", async () => {
    const cards = board([started("bulk-export")]);
    /** 還在讀看板的；叫了就讀完。 */
    const pending: (() => void)[] = [];
    let slow = false;
    const { app } = await openBoard(cards, [], {
      ...reading(filesOf({ "tasks.md": `${TASKS}\n\n## 2. 收尾\n\n- [ ] 2.1 寫說明\n` })),
      read_board: () => (slow ? new Promise((done) => pending.push(() => done(cards))) : cards),
    });
    const finishOne = async () => {
      await waitFor(() => expect(pending).toHaveLength(1));
      await act(async () => pending.pop()!());
    };
    await open("bulk-export");
    await goTo("任務");
    await inPage().findByText("逐列寫出");
    const locked = () => inPage().getByRole<HTMLButtonElement>("button", { name: "重置任務" }).disabled;
    expect(locked()).toBe(false);
    slow = true;
    // agent 剛改了檔案，看板已經在讀了。
    await app.sendChanged("acme-web");
    await waitFor(() => expect(pending).toHaveLength(1));
    // 放在下一組的標題上：排到那一組的最前面。
    drop(2, "g-3");
    await waitFor(() => expect(app.calls("move_task")).toHaveLength(1));
    expect(app.calls("move_task")).toEqual([{ project: ROOT, change: "bulk-export", from: 2, to: 3, before: true }]);
    await finishOne();
    expect(locked()).toBe(true);
    await finishOne();
    await waitFor(() => expect(locked()).toBe(false));
  });

  it("移除前置；引擎拒絕時寫出原因", async () => {
    let fail = false;
    const { app } = await openBoard(
      board([change("add-export-page", { wave: 2, blockedBy: ["add-export-queue"], dependsOn: ["add-export-queue"] }), queue]),
      [],
      { ...reading(), set_change_depends: () => (fail ? Promise.reject("依賴成環") : null) },
    );
    await open("add-export-page");
    await goTo("排程");
    const drop = () => inPage().findByRole("button", { name: "移除前置 add-export-queue" });
    await userEvent.click(await drop());
    expect(app.calls("set_change_depends")).toEqual([
      { project: ROOT, change: "add-export-page", on: ["add-export-queue"], remove: true },
    ]);
    fail = true;
    await userEvent.click(await drop());
    expect(await screen.findByText("依賴成環")).toBeTruthy();
  });

  it("沒有直接封存：已就緒的變更與有結論的討論都沒有", async () => {
    const lists = { active: [talk("export-format", { status: "concluded", concluded: true })], archived: [] };
    await openBoard(board([change("cleanup-api-errors", { ...ready, ...stamped })], { discussions: lists }), [], reading());
    await open("cleanup-api-errors");
    // 「封存並提交」是交給 agent 的下一步。
    const names = () => actions().getAllByRole("button").map((one) => one.getAttribute("aria-label") ?? one.textContent!.trim());
    expect(names()).not.toContain("封存");
    const menu = await menuOf(actions(), "更多動作");
    expect(menu.getAllByRole("menuitem").map((one) => one.textContent)).toEqual([expect.stringMatching(/^刪除/)]);
    await userEvent.keyboard("{Escape}");
    await userEvent.click(back("看板"));
    await open("export-format");
    expect(names()).not.toContain("封存");
  });
});

describe("用別的 app 打開文件", () => {
  const SPEC = "speclink/changes/bulk-export/specs/export-queue/spec.md";
  const located = { path: `${COPY.path}/${SPEC}`, relative: SPEC };
  const openWith = () => menuOf(inPage(), "開啟");
  const specFile = { kind: "change", name: "bulk-export", artifact: "specs/export-queue/spec.md" };

  it("只說是哪一份文件，不傳路徑；複製的是後端查到的位置", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    onMac();
    const { app } = await openBoard(board([started("bulk-export", 3, { worktree: COPY })]), [], {
      ...reading(),
      document_location: () => located,
    });
    vi.stubGlobal("navigator", Object.assign(Object.create(navigator), { clipboard: { writeText } }));
    await open("bulk-export");
    await goTo("規格");
    await inPage().findAllByText("排隊匯出");
    for (const label of ["以預設 App 開啟", "在 Finder 顯示", "複製路徑"]) {
      const menu = await openWith();
      await waitFor(() => expect(menu.getByRole("menuitem", { name: label }).getAttribute("aria-disabled")).toBeNull());
      await userEvent.click(menu.getByRole("menuitem", { name: label }));
    }
    expect(app.calls("document_location")[0]).toEqual({ project: ROOT, document: specFile });
    expect(app.calls("open_document")).toEqual([{ project: ROOT, document: specFile }]);
    expect(app.calls("reveal_document")).toEqual([{ project: ROOT, document: specFile }]);
    expect(writeText).toHaveBeenCalledWith(located.path);
  });

  it.each([
    ["檔案不見了", () => null],
    ["變更剛封存", () => Promise.reject("error.changeGone")],
  ])("%s：每一項都停用", async (_, location) => {
    const { app } = await openQueue({ ...reading(), document_location: location });
    const menu = await openWith();
    await waitFor(() => expect(app.calls("document_location")).toHaveLength(1));
    const items = menu.getAllByRole("menuitem");
    expect(items).toHaveLength(3);
    for (const one of items) expect(one.getAttribute("aria-disabled")).toBe("true");
  });

  it.each([
    ["檔案剛剛才不見", "error.documentGone", "找不到這份文件，它可能剛移走或刪除"],
    ["其實是別種檔案", "fs.notDocument", "只能以預設 App 開啟 markdown 文件"],
  ])("打不開，%s：寫出原因", async (_, reason, text) => {
    const { app } = await openBoard(board([], { discussions: TALKING }), [], {
      ...reading(),
      document_location: () => ({ path: "/x.md", relative: "x.md" }),
      open_document: () => Promise.reject(reason),
    });
    await open("export-format");
    const menu = await openWith();
    await waitFor(() => expect(menu.getAllByRole("menuitem")[0].getAttribute("aria-disabled")).toBeNull());
    await userEvent.click(menu.getAllByRole("menuitem")[0]);
    expect(app.calls("open_document")).toEqual([{ project: ROOT, document: { kind: "discussion", name: "export-format" } }]);
    expect(await screen.findByText(text)).toBeTruthy();
  });
});

it("hc 停了：詳情收起來，接回來之後還在；這時按 Esc 不會把它關掉", async () => {
  const { app } = await openQueue();
  await app.send(herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] }));
  expect(page()).toBeNull();
  await press("Escape");
  await app.send(herdState({ projects: [project("acme-web")] }));
  await waitFor(() => expect(shown()).toBe("add-export-queue"));
});
