// 「變更」頁的路線圖：和看板切換、每一列寫出誰在做、從列上開工與寫提案。
// 表、圓點、線與圖例怎麼畫的測試在 packages/ui 的 roadmapView.test.tsx。
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { main } from "./fakeTerminals";
import { board, herdState, project, row, work } from "./openApp";
import { cardOf, cardsIn, change, coded, column, COPY, flow, openBoard, openProject, ROOT, started, talk } from "./openBoard";
import { clickSkills, picker } from "./pickerParts";

const [QUEUE, STORAGE, PAGE] = ["add-export-queue", "add-export-storage", "add-export-page"];

const views = () => within(main().getByRole("tablist", { name: "看板檢視" }));
const tab = (name: string) => views().getByRole("tab", { name });
/** 目前顯示的是哪一種看法。 */
const shown = () => views().getByRole("tab", { selected: true }).textContent;
const roadmap = () => document.querySelector<HTMLElement>("[data-roadmap]")!;
/** 路線圖上的一列，包含最右邊的動作。 */
const line = (name: string) =>
  within(roadmap().querySelector(`[data-station="${name}"]`)!.closest<HTMLElement>("[data-roadmap-row]")!);

/** 打開整頁詳情的那顆按鈕：名稱與第二行。 */
const nameOf = (name: string) => line(name).getByRole("button", { name: new RegExp(`^${name}(?! 的選單)`) });
/** 第二行：進度、階段與正在做的事。 */
const second = (name: string) => nameOf(name).querySelector<HTMLElement>("[data-station-status]")!;
/** 一列上的一個 agent。 */
const chip = (at: ReturnType<typeof within>, address: string) => at.getByRole("button", { name: new RegExp(` ${address} `) });
const noChip = (at: ReturnType<typeof within>, address = "t\\d+\\w") =>
  expect(at.queryByRole("button", { name: new RegExp(` ${address} `) })).toBeNull();

/** 打開 acme-web，切到路線圖。 */
async function openRoadmap(...args: Parameters<typeof openBoard>) {
  const opened = await openBoard(...args);
  await userEvent.click(tab("路線圖"));
  return opened;
}

const doing = (name: string, address: string, extra: Partial<Row> = {}) =>
  row({ address, work: work({ change: name, skill: "speclink-apply" }), step: { kind: "skill", skill: "speclink-apply" }, ...extra });

/** 前兩個可以同時做，第三個要等它們。 */
const twoWaves = () => [
  change(QUEUE),
  change(STORAGE),
  change(PAGE, { wave: 2, dependsOn: [QUEUE, STORAGE], blockedBy: [QUEUE, STORAGE] }),
];

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("在看板與路線圖之間切換", () => {
  const search = () => main().getByPlaceholderText<HTMLInputElement>("搜尋看板卡片…");

  it("打開專案是看板；切到路線圖再回來，搜尋與捲動不變，也不重讀", async () => {
    const { app } = await openBoard(board([change("add-team-invites"), change("bulk-export")]));
    expect(shown()).toBe("看板");
    await userEvent.type(search(), "invite");
    await waitFor(() => expect(cardsIn("proposed")).toEqual(["add-team-invites"]));
    const list = column("proposed");
    list.scrollTop = 40;
    const reads = app.calls("read_board").length;

    await userEvent.click(tab("路線圖"));
    expect(shown()).toBe("路線圖");
    // 搜尋只管看板。
    expect(line("bulk-export")).toBeTruthy();
    expect(list.closest("[inert]")).not.toBeNull();
    await app.expectAccessible();

    await userEvent.click(tab("看板"));
    expect(shown()).toBe("看板");
    expect(search().value).toBe("invite");
    expect(cardsIn("proposed")).toEqual(["add-team-invites"]);
    expect(column("proposed")).toBe(list);
    expect(list.scrollTop).toBe(40);
    expect(app.calls("read_board")).toHaveLength(reads);
  });

  it("右上角的「技能」與「全部開工」的小箭頭和看板相同", async () => {
    await openRoadmap(flow(twoWaves()));
    const targets = () => picker().getAllByRole("checkbox").map((one) => [one.getAttribute("aria-label"), one.getAttribute("aria-checked")]);
    await clickSkills();
    await waitFor(() => picker().getByRole("listbox"));
    await userEvent.click(picker().getByRole("button", { name: "關閉" }));
    await userEvent.click(within(roadmap()).getByRole("button", { name: "選要開工的變更" }));
    await waitFor(() => expect(targets()).toEqual([[QUEUE, "true"], [STORAGE, "true"]]));
  });

  it("依賴成環時切換：三種看法的標題前面都沒有別的，標題不會移動", async () => {
    await openBoard(board([change("bulk-export")], { planError: "bulk-export → bulk-export" }));
    for (const name of ["看板", "路線圖", "手動驗收"]) {
      await userEvent.click(tab(name));
      const header = views().getByRole("tab", { selected: true }).closest("[data-page-header]")!;
      expect(header.previousElementSibling, name).toBeNull();
      expect(shown()).toBe(name);
    }
  });

  it("從路線圖進入終端機，再點專案：仍是路線圖", async () => {
    const { terminals } = await openRoadmap(board([started("bulk-export")]), [doing("bulk-export", "t17p")]);
    await userEvent.click(line("bulk-export").getByRole("button", { name: /t17p/ }));
    await terminals.ready("t17p");
    await openProject();
    await waitFor(() => expect(shown()).toBe("路線圖"));
  });

  it("點別的專案：也是路線圖", async () => {
    const { app } = await openRoadmap(board([change("bulk-export")]));
    await app.send(herdState({ projects: [project("acme-web"), project("acme-api")] }));
    await openProject("acme-api");
    await waitFor(() => expect(shown()).toBe("路線圖"));
  });

  it("在路線圖按 ⌘F：換回看板，焦點在搜尋框", async () => {
    await openRoadmap(board([change("bulk-export")]));
    fireEvent.keyDown(window, { key: "f", metaKey: true });
    expect(shown()).toBe("看板");
    expect(document.activeElement).toBe(search());
  });
});

describe("路線圖的內容照 Desktop", () => {
  const wave = (name: string) =>
    roadmap()
      .querySelector(`[data-station="${name}"]`)!
      .closest("[data-roadmap-row]")!
      .querySelector("[data-station-node]")!
      .closest("[data-wave-cell]")!
      .getAttribute("data-wave-cell");
  const edges = () => [...roadmap().querySelectorAll("[data-roadmap-edge]")].map((one) => one.getAttribute("data-roadmap-edge"));

  it("波次、依賴的線、下一個、尚未轉出的刀與圖例", async () => {
    await openRoadmap(
      board(twoWaves(), {
        next: QUEUE,
        unpromotedCuts: [
          { discussion: "bulk-export-plan", cut: "cut 4", title: "匯出紀錄", changes: ["add-export-history"], unpromoted: ["add-export-history"] },
        ],
      }),
    );
    expect([QUEUE, STORAGE, PAGE].map(wave)).toEqual(["1", "1", "2"]);
    expect(edges()).toEqual([`${QUEUE}→${PAGE}`, `${STORAGE}→${PAGE}`]);
    expect(line(QUEUE).getByText("下一個")).toBeTruthy();
    expect(roadmap().querySelector("[data-cut-unpromoted]")!.textContent).toBe("add-export-history");
    expect(within(roadmap()).getByRole("list", { name: "圖例" })).toBeTruthy();
    await userEvent.hover(nameOf(STORAGE));
    expect([...roadmap().querySelectorAll("[data-station][data-dimmed]")].map((one) => one.getAttribute("data-station"))).toEqual([QUEUE]);
  });

  it("依賴成環：不畫波次與線，寫出成環的是哪幾個", async () => {
    const one = (name: string, on: string) => change(name, { wave: undefined, blockedBy: undefined, dependsOn: [on] });
    const { app } = await openRoadmap(
      board([one(QUEUE, STORAGE), one(STORAGE, QUEUE)], { planError: `dependency cycle: ${QUEUE} -> ${STORAGE} -> ${QUEUE}` }),
    );
    expect(roadmap().querySelector("[data-roadmap-table], [data-roadmap-edge]")).toBeNull();
    const note = within(roadmap()).getByRole("note").textContent;
    expect(note).toContain(QUEUE);
    expect(note).toContain(STORAGE);
    await app.expectAccessible();
  });

  it("沒有變更，也沒有尚未轉出的刀：說明沒有進行中的變更", async () => {
    await openRoadmap(board());
    expect(within(roadmap()).getByText("沒有進行中的變更")).toBeTruthy();
  });

  it("讀不到專案：不說沒有變更；讀過之後才讀不到的，留著最後一次的", async () => {
    const { app, backend } = await openRoadmap(board([change("bulk-export")]));
    backend.failure = "error.notFolder";
    await app.sendChanged("acme-web");
    expect((await main().findByRole("alert")).textContent).toContain("找不到這個資料夾");
    expect(line("bulk-export")).toBeTruthy();
    expect(within(roadmap()).queryByText("沒有進行中的變更")).toBeNull();
  });

  it("檔案改變時跟著更新", async () => {
    const { app, backend } = await openRoadmap(flow([change("bulk-export")]));
    backend.board = flow([started("bulk-export", 4)]);
    await app.sendChanged("acme-web");
    await waitFor(() => expect(line("bulk-export").getByText(/^4\/8/)).toBeTruthy());
  });
});

describe("路線圖的列寫出誰在做", () => {
  it("三個同時在做：右邊是自己的 agent，第二行寫出步驟，在等使用者的是橘色", async () => {
    const { app } = await openRoadmap(flow([QUEUE, STORAGE, PAGE].map((name) => started(name))), [
      doing(QUEUE, "t17p"),
      doing(STORAGE, "t18k", { step: { kind: "skill", skill: "speclink-quality" } }),
      doing(PAGE, "t19a", { state: "blocked", waiting: "question" }),
    ]);
    expect(chip(line(QUEUE), "t17p").title).toBe("實作 · 工作中");
    expect(chip(line(STORAGE), "t18k").title).toBe("品質關卡 · 工作中");
    expect(within(chip(line(QUEUE), "t17p")).getByRole("img", { name: "Claude Code" })).toBeTruthy();
    expect([QUEUE, STORAGE, PAGE].map((name) => second(name).textContent)).toEqual([
      "3/8 · 進行中 · 實作",
      "3/8 · 進行中 · 品質關卡",
      "3/8 · 進行中 · 實作 · 在問你問題",
    ]);
    expect(within(second(PAGE)).getByText("實作 · 在問你問題").className).toContain("text-status-warning");
    // 步驟可能是 agent 回報的一長串：和其他列一樣換行，不蓋到右邊的動作。
    expect(within(second(PAGE)).getByText("實作 · 在問你問題").className.split(" ")).toContain("whitespace-normal");
    expect(chip(line(PAGE), "t19a").querySelector("[class*='bg-status-warning']")).not.toBeNull();
    // 工作中的轉圈，等使用者的是圓點。
    expect([[QUEUE, "t17p"], [PAGE, "t19a"]].map(([name, address]) => chip(line(name), address).querySelector(".animate-spin") !== null)).toEqual([true, false]);
    expect(second(QUEUE).innerHTML).not.toContain("text-status-warning");
    await app.expectAccessible();
  });

  it("一個變更有兩個 agent：各有一顆，第二行寫在等使用者的那一個；點哪顆進入哪個，點那一列的其他地方是整頁詳情", async () => {
    const { terminals } = await openRoadmap(flow([started("bulk-export")]), [
      doing("bulk-export", "t17p"),
      doing("bulk-export", "t19a", { state: "blocked", waiting: "question", step: { kind: "skill", skill: "speclink-verify" } }),
    ]);
    const at = line("bulk-export");
    expect([chip(at, "t17p").title, chip(at, "t19a").title]).toEqual(["實作 · 工作中", "驗證 · 在問你問題"]);
    const note = within(second("bulk-export")).getByText("驗證 · 在問你問題");
    expect(note.className).toContain("text-status-warning");
    expect(second("bulk-export").textContent).not.toContain("實作");
    await userEvent.click(nameOf("bulk-export"));
    await waitFor(() => expect(document.querySelector("[data-change-detail] [data-detail-identity] h1")?.textContent).toBe("bulk-export"));
    expect(terminals.opened).toHaveLength(0);
    await userEvent.click(main().getByRole("button", { name: "返回路線圖" }));
    await userEvent.click(chip(line("bulk-export"), "t17p"));
    await terminals.ready("t17p");
  });

  it("兩個 agent 都沒有在等：第二行寫最早開的", async () => {
    await openRoadmap(flow([started("bulk-export")]), [
      doing("bulk-export", "t19a", { created: 2, step: { kind: "skill", skill: "speclink-verify" } }),
      doing("bulk-export", "t17p", { created: 1 }),
    ]);
    expect(second("bulk-export").textContent).toContain("實作");
    expect(second("bulk-export").textContent).not.toContain("驗證");
  });

  it("出錯停下來：第二行換成紅色並寫出來", async () => {
    await openRoadmap(flow([started("bulk-export")]), [doing("bulk-export", "t17p", { state: "error" })]);
    const note = within(second("bulk-export")).getByText(/^實作 · /);
    expect(note.className).toContain("text-destructive");
  });

  it("沒有 agent 的列：點了打開整頁詳情", async () => {
    await openRoadmap(flow([change(QUEUE)]));
    expect(second(QUEUE).textContent).toBe("0/8 · 提案中");
    noChip(line(QUEUE));
    await userEvent.click(nameOf(QUEUE));
    expect(await main().findByRole("heading", { name: QUEUE })).toBeTruthy();
  });

  it("agent 還在忙的列只有它自己；停下來之後才有下一步與「⋯」", async () => {
    const coded = started("bulk-export", 7, { codeRemaining: 0 });
    const { setRows } = await openRoadmap(flow([coded]), [doing("bulk-export", "t17p")]);
    const buttons = () => line("bulk-export").getAllByRole("button").filter((one) => one !== nameOf("bulk-export"));
    expect(buttons()).toEqual([chip(line("bulk-export"), "t17p")]);
    expect(roadmap().textContent).not.toContain("停下來之後才有下一步");
    await setRows([doing("bulk-export", "t17p", { state: "blocked", waiting: "question" })]);
    expect(buttons()).toEqual([chip(line("bulk-export"), "t17p")]);
    await setRows([doing("bulk-export", "t17p", { state: "error" })]);
    expect(line("bulk-export").getByText(/t17p.*錯誤/)).toBeTruthy();
    await setRows([doing("bulk-export", "t17p", { state: "done" })]);
    expect(buttons()).toHaveLength(3);
    expect(line("bulk-export").getByRole("button", { name: "品質關卡" })).toBeTruthy();
  });

  it("agent 結束：那一列換成「開工」", async () => {
    const { setRows } = await openRoadmap(flow([started("add-team-invites", 5, { codeRemaining: 3 })]), [
      doing("add-team-invites", "t18k"),
    ]);
    expect(line("add-team-invites").queryByRole("button", { name: /開工$/ })).toBeNull();
    await setRows([]);
    noChip(line("add-team-invites"));
    expect(line("add-team-invites").getByRole<HTMLButtonElement>("button", { name: /開工$/ }).disabled).toBe(false);
  });
});

describe("從路線圖開工與跑下一步", () => {
  const press = (name: string, label: RegExp) => userEvent.click(line(name).getByRole("button", { name: label }));
  const all = () => within(roadmap()).queryByRole("button", { name: / 全部開工/ });

  it("看著順序開工：在那一列選「用 worktree」，之後寫出它的編號與「實作」，主區仍是路線圖", async () => {
    const { app, setRows, terminals } = await openRoadmap(flow(twoWaves()), [], { start_agent: () => "t18k" });
    await press(QUEUE, /開工$/);
    const choices = within(line(QUEUE).getByRole("group", { name: "在哪裡做" }));
    expect(choices.getAllByRole("button").map((one) => one.textContent)).toEqual(["用 worktree", "主資料夾", "取消"]);
    await app.expectAccessible();
    await press(QUEUE, /用 worktree$/);
    expect(app.calls("start_agent")[0].start).toMatchObject({
      prompt: `/speclink-apply-with-worktree ${QUEUE}`,
      folder: ROOT,
      work: { change: QUEUE, skill: "apply-with-worktree" },
    });
    expect(line(QUEUE).getByRole<HTMLButtonElement>("button", { name: "開工中" }).disabled).toBe(true);
    await setRows([doing(QUEUE, "t18k", { step: { kind: "skill", skill: "speclink-apply-with-worktree" } })]);
    expect(chip(line(QUEUE), "t18k").title).toBe("實作 · 工作中");
    expect(second(QUEUE).textContent).toContain("實作");
    expect(shown()).toBe("路線圖");
    expect(terminals.opened).toHaveLength(0);
  });

  it("在等前面的變更：沒有按鈕，寫出在等哪些；前一波封存之後移到第 1 波，出現「開工」", async () => {
    const { app, backend } = await openRoadmap(flow(twoWaves()));
    expect(line(PAGE).getByText(`等待：${QUEUE}、${STORAGE}`)).toBeTruthy();
    expect(line(PAGE).getAllByRole("button")).toHaveLength(1);
    backend.board = flow([change(PAGE, { dependsOn: [QUEUE, STORAGE] })]);
    await app.sendChanged("acme-web");
    await waitFor(() => expect(line(PAGE).getByRole("button", { name: /開工$/ })).toBeTruthy());
    expect(roadmap().querySelector("[data-station-node]")!.closest("[data-wave-cell]")!.getAttribute("data-wave-cell")).toBe("1");
  });

  it("在等前面的變更，但有別的下一步：路線圖仍然沒有按鈕", async () => {
    await openRoadmap(flow([change(QUEUE), change(PAGE, { wave: 2, blockedBy: [QUEUE], restaleFrom: ["export-plan"] })]));
    expect(line(PAGE).getAllByRole("button")).toHaveLength(1);
  });

  it.each(["看板", "路線圖"])("下一步送給正在做的 agent，結果和看板相同：從%s按", async (where) => {
    const { app } = await openBoard(flow([started("bulk-export", 7, coded)]), [doing("bulk-export", "t18k", { state: "done" })]);
    await userEvent.click(tab(where));
    const place = where === "看板" ? within(cardOf("bulk-export")) : line("bulk-export");
    const quality = place.getByRole("button", { name: "品質關卡" });
    expect(quality.title).toBe("送給 t18k");
    expect(within(quality).queryByRole("img")).toBeNull();
    await userEvent.click(quality);
    expect(app.calls("send_work")).toEqual([
      { project: ROOT, address: "t18k", text: "/speclink-quality bulk-export", work: { change: "bulk-export", skill: "quality" } },
    ]);
    expect(app.calls("start_agent")).toEqual([]);
  });

  it("在看板的選單送出一步，再切到路線圖：要開新 agent 的「合併」也停用", async () => {
    const built = started("bulk-export", 7, { ...coded, worktree: COPY });
    const { app } = await openBoard(flow([built]), [doing("bulk-export", "t18k", { state: "done", folder: COPY.path })]);
    await userEvent.click(within(cardOf("bulk-export")).getByRole("button", { name: "bulk-export 的選單" }));
    await userEvent.click(within(await screen.findByRole("menu")).getByRole("menuitem", { name: /^審查/ }));
    expect(app.calls("send_work")).toHaveLength(1);
    await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
    await userEvent.click(tab("路線圖"));
    expect(line("bulk-export").getByRole<HTMLButtonElement>("button", { name: /合併$/ }).disabled).toBe(true);
    expect(line("bulk-export").getByText("剛送出，等 t18k 開始")).toBeTruthy();
  });

  it("從列的「⋯」跑別的技能：開一個新的，主區仍是路線圖", async () => {
    const { app, terminals } = await openRoadmap(flow([started("add-sso-login", 7, coded)]), [], { start_agent: () => "t18k" });
    await userEvent.click(line("add-sso-login").getByRole("button", { name: "add-sso-login 的選單" }));
    const menu = within(await screen.findByRole("menu"));
    expect(menu.getByRole("menuitem", { name: "退回提案中" })).toBeTruthy();
    await app.expectAccessible({ menuOpen: true });
    await userEvent.click(menu.getByRole("menuitem", { name: /^審查/ }));
    expect(app.calls("start_agent")[0].start).toMatchObject({
      prompt: "/speclink-review add-sso-login",
      folder: ROOT,
      work: { change: "add-sso-login", skill: "review" },
    });
    expect(shown()).toBe("路線圖");
    expect(terminals.opened).toHaveLength(0);
  });

  it("主資料夾有人在做：寫出是哪一個，和看板相同", async () => {
    await openRoadmap(board([started("improve-search-ranking"), change(QUEUE)]), [doing("improve-search-ranking", "t17p")]);
    expect(line(QUEUE).getByRole<HTMLButtonElement>("button", { name: /開工$/ }).disabled).toBe(true);
    expect(line(QUEUE).getByText("improve-search-ranking 還沒做完")).toBeTruthy();
  });

  it("沒有開起來：說明原因，那一列恢復原狀", async () => {
    await openRoadmap(board([change(QUEUE)]), [], { start_agent: () => Promise.reject({ kind: "folderMissing" }) });
    await press(QUEUE, /開工$/);
    expect(await screen.findByText("找不到這個資料夾")).toBeTruthy();
    expect(line(QUEUE).getByRole<HTMLButtonElement>("button", { name: /開工$/ }).disabled).toBe(false);
  });

  it("右上角的「全部開工」：和看板的那一顆相同；切換看法不影響進行中的整批開工", async () => {
    const { app } = await openRoadmap(flow(twoWaves()), [], { start_agent: () => "t18k" });
    expect(all()!.textContent).toBe(" 全部開工 2");
    expect(within(all()!).getByRole("img", { name: "Claude Code" })).toBeTruthy();
    expect(all()!.closest("[data-page-header]")).not.toBeNull();
    await userEvent.click(all()!);
    expect(app.calls("start_agent").map(({ start }) => (start as { prompt: string }).prompt)).toEqual([
      `/speclink-apply-with-worktree ${QUEUE}`,
    ]);
    expect(all()).toBeNull();
    expect(await main().findByText("正在開第 1 個，共 2 個")).toBeTruthy();
    expect(line(STORAGE).getByRole<HTMLButtonElement>("button", { name: "等著開工" }).disabled).toBe(true);
    await userEvent.click(tab("看板"));
    await userEvent.click(tab("路線圖"));
    expect(main().getByText("正在開第 1 個，共 2 個")).toBeTruthy();
    expect(main().queryByRole("alert")).toBeNull();
    expect(app.calls("start_agent")).toHaveLength(1);
  });

  it("能開工的不到兩個：沒有「全部開工」", async () => {
    await openRoadmap(flow([change(QUEUE), change(PAGE, { wave: 2, blockedBy: [QUEUE] })]));
    expect(all()).toBeNull();
  });
});

describe("從路線圖寫提案", () => {
  const PLAN = "bulk-export-plan";
  const HISTORY = "add-export-history";
  const cut = (id: string, ...unpromoted: string[]) => ({ discussion: PLAN, cut: id, title: "", changes: unpromoted, unpromoted });
  const [first, second] = [cut("cut 4", PAGE), cut("cut 5", HISTORY)];
  const planned = (cuts = [first, second], changes = [change(QUEUE)]) =>
    flow(changes, { unpromotedCuts: cuts, discussions: { active: [talk(PLAN, { status: "promoted", hold: true, promotedTo: [QUEUE] })], archived: [] } });
  const agent = (extra: Partial<Row> = {}) =>
    row({
      address: "t20b",
      state: "idle",
      work: work({ discussion: PLAN, skill: "speclink-discuss" }),
      step: { kind: "skill", skill: "speclink-discuss" },
      ...extra,
    });
  const writing = (extra: Partial<Row> = {}) =>
    agent({ state: "working", work: work({ discussion: PLAN, skill: "speclink-propose" }), step: { kind: "skill", skill: "speclink-propose" }, ...extra });
  const wrote = { discussion: PLAN, skill: "propose" };
  const only = (name: string) => `/speclink-propose --from-discussion ${PLAN} ${name}`;

  /** 尚未轉出的每一列寫的「討論 · 刀的編號」。 */
  const heads = () => [...roadmap().querySelectorAll("[data-cut-head]")];
  /** 尚未轉出的一刀那一列，`id` 是刀的編號。 */
  const cutLine = (id: string) =>
    within(heads().find((one) => one.textContent!.endsWith(` ${id}`))!.closest<HTMLElement>("[data-roadmap-cut]")!);
  const write = (id: string) => cutLine(id).getByRole<HTMLButtonElement>("button", { name: /寫提案$/ });
  const pressWrite = (id: string) => userEvent.click(write(id));
  const dialog = () => screen.findByRole("alertdialog");
  /** 不知道在寫哪一刀：每一刀都寫出是 `address` 在寫，都不能按。 */
  const expectUnknownCut = (address: string) => {
    for (const id of ["cut 4", "cut 5"]) {
      expect(chip(cutLine(id), address)).toBeTruthy();
      expect(write(id).disabled).toBe(true);
      expect(cutLine(id).getByText(`要等 ${address} 寫完`)).toBeTruthy();
    }
  };
  /** `address` 在寫 cut 4：那一列寫出它，沒有按鈕；cut 5 要等。 */
  const expectWritingFirst = (address: string) => {
    expect(chip(cutLine("cut 4"), address)).toBeTruthy();
    expect(cutLine("cut 4").queryByRole("button", { name: /寫提案$/ })).toBeNull();
    noChip(cutLine("cut 5"));
    expect(write("cut 5").disabled).toBe(true);
    expect(cutLine("cut 5").getByText("要等 cut 4 寫完")).toBeTruthy();
  };

  it("寫其中一刀：送給當初討論的 agent，只帶那一刀；寫的時候別的刀不能按，寫好後移到所屬的波次", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app, backend, setRows } = await openRoadmap(planned(), [agent()]);
    expect(write("cut 4").title).toBe("送給 t20b");
    expect(roadmap().textContent).not.toContain("/speclink-propose");
    await app.expectAccessible();
    await pressWrite("cut 4");
    await waitFor(() =>
      expect(app.calls("send_work")).toEqual([{ project: ROOT, address: "t20b", text: only(PAGE), work: wrote }]),
    );
    expect(app.calls("cut_waits")).toEqual([{ project: ROOT, discussion: PLAN, cut: "cut 4" }]);
    expect(write("cut 4").disabled).toBe(true);
    expect(cutLine("cut 4").getByText("剛送出，等 t20b 開始")).toBeTruthy();
    expect(write("cut 5").disabled).toBe(true);
    expect(cutLine("cut 5").getByText("要等 cut 4 寫完")).toBeTruthy();

    await setRows([writing()]);
    expect(chip(cutLine("cut 4"), "t20b").title).toBe("寫提案 · 工作中");
    expect(cutLine("cut 4").queryByRole("button", { name: /寫提案$/ })).toBeNull();
    noChip(cutLine("cut 5"));
    expect(write("cut 5").disabled).toBe(true);
    expect(cutLine("cut 5").getByText("要等 cut 4 寫完")).toBeTruthy();
    await app.expectAccessible();

    backend.board = planned([second], [change(QUEUE), change(PAGE, { wave: 2, dependsOn: [QUEUE], blockedBy: [QUEUE] })]);
    await app.sendChanged("acme-web");
    await waitFor(() => expect(line(PAGE).getByText(`等待：${QUEUE}`)).toBeTruthy());
    expect(heads().map((one) => one.textContent)).toEqual([`${PLAN} · cut 5`]);
    // 變更建好了，提案還沒寫完。
    expect(cutLine("cut 5").getByText("要等 cut 4 寫完")).toBeTruthy();
    await act(() => vi.advanceTimersByTimeAsync(5000));
    expect(write("cut 5").disabled).toBe(true);
    await setRows([writing({ state: "done" })]);
    expect(write("cut 5").disabled).toBe(false);
  });

  it("一刀有兩個變更：名稱都帶上", async () => {
    const { app } = await openRoadmap(planned([cut("cut 4", PAGE, HISTORY)]), [agent()]);
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("send_work")[0]).toMatchObject({ text: only(`${PAGE} ${HISTORY}`) }));
  });

  it("當初的 agent 關掉了：開一個新的；開好之前別的刀也不能按", async () => {
    const { app, setRows } = await openRoadmap(planned(), [], { start_agent: () => "t21c" });
    expect(write("cut 4").title).toBe("開新的 Claude Code");
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("start_agent")[0].start).toMatchObject({ prompt: only(PAGE), folder: ROOT, work: wrote }));
    const expectOpening = () => {
      expect(cutLine("cut 4").getByRole<HTMLButtonElement>("button", { name: "正在開 agent" }).disabled).toBe(true);
      noChip(cutLine("cut 4"));
      expect(write("cut 5").disabled).toBe(true);
      expect(cutLine("cut 5").getByText("要等 cut 4 寫完")).toBeTruthy();
    };
    expectOpening();
    // 左欄先出現的是還在載入 shell 的一般終端機。
    await setRows([writing({ address: "t21c", agent: "terminal", state: null })]);
    expectOpening();
    await setRows([writing({ address: "t21c" })]);
    expect(chip(cutLine("cut 4"), "t21c")).toBeTruthy();
    expect(cutLine("cut 5").getByText("要等 cut 4 寫完")).toBeTruthy();
  });

  it.each([
    ["終端機也關了", []],
    ["自己在終端機裡開的，終端機還在", [agent({ agent: "terminal", state: null, step: null })]],
  ])("寫到一半停下來（%s）：那一刀留著，「寫提案」可以再按", async (_, left) => {
    const { app, setRows } = await openRoadmap(planned(), [agent()], { start_agent: () => "t21c" });
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("send_work")).toHaveLength(1));
    await setRows([writing()]);
    await setRows(left);
    expect([write("cut 4").disabled, write("cut 5").disabled]).toEqual([false, false]);
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("start_agent")).toHaveLength(1));
  });

  it("打開 app 時已經在寫：不知道是哪一刀，每一刀都寫出是哪個 agent，都不能按", async () => {
    const { terminals } = await openRoadmap(planned(), [writing({ state: "blocked" })]);
    expectUnknownCut("t20b");
    await userEvent.click(cutLine("cut 5").getByRole("button", { name: /t20b/ }));
    await terminals.ready("t20b");
  });

  it.each([
    ["使用者自己叫它接著寫", async () => {}],
    [
      "從看板的討論卡送出整場討論",
      async () => {
        await userEvent.click(tab("看板"));
        await userEvent.click(within(cardOf(PLAN)).getByRole("button", { name: "寫提案" }));
        await userEvent.click(tab("路線圖"));
      },
    ],
  ])("寫完 cut 4 之後又開始寫（%s）：不再說是 cut 4", async (_, again) => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { app, setRows } = await openRoadmap(planned(), [agent()]);
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("send_work")).toHaveLength(1));
    await setRows([writing()]);
    await act(() => vi.advanceTimersByTimeAsync(5000));
    expectWritingFirst("t20b");
    await setRows([writing({ state: "done" })]);
    await again();
    await setRows([writing()]);
    expectUnknownCut("t20b");
  });

  it("已經開始寫、標記還沒換：也認得出是在寫 cut 4", async () => {
    const { app, setRows } = await openRoadmap(planned(), [agent()]);
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("send_work")).toHaveLength(1));
    await setRows([agent({ state: "working" })]);
    expectWritingFirst("t20b");
  });

  it("新開的 agent 還沒開始寫時閒著：仍然是它在寫 cut 4，做過之後閒下來才可以再按", async () => {
    let settle: (failed: boolean) => void = () => {};
    const failed_to_start = () => new Promise<boolean>((done) => (settle = done));
    const { app, setRows } = await openRoadmap(planned(), [], { start_agent: () => "t21c", failed_to_start });
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("failed_to_start")).toHaveLength(1));
    await setRows([writing({ address: "t21c", state: "idle" })]);
    await act(async () => settle(false));
    expectWritingFirst("t21c");
    await setRows([writing({ address: "t21c" })]);
    await setRows([writing({ address: "t21c", state: "idle" })]);
    expect([write("cut 4").disabled, write("cut 5").disabled]).toEqual([false, false]);
  });

  it("談這場討論的有兩個 agent：一個收下之後，不會再交給另一個", async () => {
    const both = ["t20b", "t33x"];
    const { app, setRows } = await openRoadmap(planned(), both.map((address) => agent({ address })));
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("send_work")).toHaveLength(1));
    const taken = app.calls("send_work")[0].address as string;
    await setRows(both.map((address) => agent({ address, state: address === taken ? "working" : "idle" })));
    expectWritingFirst(taken);
  });

  it("送出之後，換成別的 agent 在寫：不說是原本那一刀", async () => {
    const { app, setRows } = await openRoadmap(planned(), [agent()]);
    await pressWrite("cut 4");
    await waitFor(() => expect(app.calls("send_work")).toHaveLength(1));
    await setRows([writing({ address: "t33x" })]);
    expectUnknownCut("t33x");
  });

  it("還在討論：只有那個 agent，和變更的列相同", async () => {
    await openRoadmap(planned(), [agent({ state: "working" })]);
    expect(chip(cutLine("cut 4"), "t20b").title).toBe("討論 · 工作中");
    expect(cutLine("cut 4").queryByRole("button", { name: /寫提案$/ })).toBeNull();
    expect(cutLine("cut 4").queryByText("停下來之後才有下一步")).toBeNull();
  });

  it("沒有送到：說明原因，兩刀都恢復原狀；之後它自己開始寫，不說是 cut 4", async () => {
    const { setRows } = await openRoadmap(planned(), [agent()], { send_work: () => Promise.reject({ kind: "blocked" }) });
    await pressWrite("cut 4");
    expect(await screen.findByText("t20b 沒有收到「寫提案」")).toBeTruthy();
    expect([write("cut 4").disabled, write("cut 5").disabled]).toEqual([false, false]);
    await setRows([writing()]);
    expectUnknownCut("t20b");
  });

  it("沒有開起來：說明原因，兩刀都恢復原狀；之後有別的 agent 在寫，不說是 cut 4", async () => {
    const { setRows } = await openRoadmap(planned(), [], { start_agent: () => Promise.reject({ kind: "folderMissing" }) });
    await pressWrite("cut 4");
    expect(await screen.findByText("找不到這個資料夾")).toBeTruthy();
    expect([write("cut 4").disabled, write("cut 5").disabled]).toEqual([false, false]);
    await setRows([writing()]);
    expectUnknownCut("t20b");
  });

  it("要等條件的刀：先說明在等什麼，取消就不送，確認後才送出", async () => {
    const waits = "使用者試過匯出頁之後";
    const { app } = await openRoadmap(planned(), [agent()], { cut_waits: ({ cut }) => (cut === "cut 5" ? waits : null) });
    await pressWrite("cut 5");
    expect((await dialog()).textContent).toContain(waits);
    await app.expectAccessible({ menuOpen: true });
    await userEvent.click(within(await dialog()).getByRole("button", { name: "取消" }));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(app.calls("send_work")).toEqual([]);

    await pressWrite("cut 5");
    await userEvent.click(within(await dialog()).getByRole("button", { name: "寫提案" }));
    await waitFor(() => expect(app.calls("send_work")).toMatchObject([{ address: "t20b", text: only(HISTORY) }]));
    expect(cutLine("cut 4").getByText("要等 cut 5 寫完")).toBeTruthy();
  });

  it("確認之前，那個 agent 開始做別的事：收起說明，不送出", async () => {
    const { app, setRows } = await openRoadmap(planned(), [agent()], { cut_waits: () => "試用之後" });
    await pressWrite("cut 5");
    await dialog();
    await setRows([agent({ state: "working" })]);
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    await setRows([agent()]);
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(app.calls("send_work")).toEqual([]);
  });

  it("註明了要等，但沒有寫等什麼：還是要確認", async () => {
    const { app } = await openRoadmap(planned(), [agent()], { cut_waits: () => "" });
    await pressWrite("cut 4");
    await dialog();
    expect(app.calls("send_work")).toEqual([]);
  });

  it("很快按了兩刀：只送先按的那一刀", async () => {
    const answers: (() => void)[] = [];
    const { app } = await openRoadmap(planned(), [agent()], {
      cut_waits: () => new Promise((answer) => answers.push(() => answer(null))),
    });
    await pressWrite("cut 4");
    await pressWrite("cut 5");
    await act(async () => answers.forEach((answer) => answer()));
    expect(app.calls("send_work").map(({ text }) => text)).toEqual([only(PAGE)]);
    expect(cutLine("cut 5").getByText("要等 cut 4 寫完")).toBeTruthy();
  });

  it("讀不到結論，不知道要不要先等什麼：說明原因，不送出，可以再按", async () => {
    const { app } = await openRoadmap(planned(), [agent()], { cut_waits: () => Promise.reject("error.discussionGone") });
    await pressWrite("cut 4");
    expect(await screen.findByText("找不到這場討論，它可能剛封存或刪除")).toBeTruthy();
    expect(app.calls("send_work")).toEqual([]);
    expect(write("cut 4").disabled).toBe(false);
  });

  it("點討論的名稱打開那場討論的詳情，有 agent 在談時也是；按裡面的 agent 進入終端機", async () => {
    const { setRows, terminals } = await openRoadmap(planned(), []);
    const page = () => document.querySelector<HTMLElement>("[data-discussion-detail]");
    for (const rows of [[], [agent()]]) {
      await setRows(rows);
      await userEvent.click(within(roadmap()).getAllByRole("button", { name: PLAN })[0]);
      await waitFor(() => expect(page()?.querySelector("[data-detail-identity] h1")?.textContent).toBe(PLAN));
      expect(terminals.opened).toHaveLength(0);
      if (rows.length === 0) await userEvent.click(main().getByRole("button", { name: "返回路線圖" }));
    }
    const actions = document.querySelector<HTMLElement>("[data-detail-actions]")!;
    await userEvent.click(within(actions).getByRole("button", { name: /t20b / }));
    await terminals.ready("t20b");
  });
});
