import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { fakeTerminals, listed, main, openCard } from "./fakeTerminals";
import { onMac } from "./onMac";
import { answering, group, herdState, NEEDS_CONFIRM, openApp, openMenu, project, row, rowsIn, select } from "./openApp";

/** `parent` 開的，縮了 `depth` 層。 */
const child = (address: string, parent: string, depth: number, extra: Partial<Row> = {}) => row({ address, parent, depth, ...extra });

afterEach(() => void vi.useRealTimers());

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
  /** 只有一列的左欄：那一列，和它的圓點。 */
  const only = async (extra: Partial<Row> = {}) => {
    const app = openApp(herdState({ projects: [project("acme-web", [row(extra)])] }));
    const [item] = rowsIn(await group("acme-web"));
    return { app, item, dot: item.querySelector(".rounded-full") };
  };

  /** 第二行，和它裡面看得到的文字。 */
  const second = (item: HTMLElement) => {
    const line = within(item).getByText("測試都通過了").parentElement!;
    const seen = [...line.childNodes].filter((one) => !(one instanceof Element && one.classList.contains("sr-only")));
    return { line, text: seen.map((one) => one.textContent).join("").trim() };
  };

  const cases: [Partial<Row>, string, string, boolean][] = [
    [{ state: "blocked", waiting: "permission" }, "在等你允許", "status-warning", true],
    [{ state: "blocked", waiting: "question" }, "在問你問題", "status-warning", true],
    [{ state: "blocked", waiting: "auth" }, "在等你登入", "status-warning", true],
    [{ state: "blocked" }, "在等你回答", "status-warning", true],
    [{ state: "working" }, "工作中", "status-progress", false],
    [{ state: "done", seen: false }, "做完了", "status-success", false],
    [{ state: "done", seen: true }, "做完了", "muted-foreground", false],
    [{ state: "error" }, "出錯了", "destructive", true],
    [{ state: "idle" }, "閒著", "muted-foreground", false],
  ];
  it.each(cases)("%j 是「%s」：圓點是 %s，第二行寫出文字：%s", async (extra, text, color, written) => {
    const { item, dot } = await only(extra);
    expect(dot!.classList).toContain(`bg-${color}`);
    // 圓點在第一行，接在編號後面。
    expect(dot!.parentElement!.previousElementSibling!.textContent).toBe("t17p");
    const { line, text: seen } = second(item);
    expect(seen).toBe(written ? `測試都通過了 · ${text}` : "測試都通過了");
    // 要使用者處理的整行同色，其他的照一般的灰字；沒有寫出來的，提示與螢幕閱讀器都有。
    expect(line.classList).toContain(`text-${written ? color : "muted-foreground"}`);
    // 停在這一行的任何地方都有提示，不只是有字的地方。
    expect([line.title, line.classList.contains("flex-1")]).toEqual([`測試都通過了 · ${text}`, true]);
    expect(item.textContent).toContain(text);
  });

  it("只有工作中的圓點緩慢明暗變化", async () => {
    const moving = (dot: Element | null) => /(^| )animate-/.test(dot!.className);
    expect(moving((await only({ state: "working" })).dot)).toBe(true);
    cleanup();
    expect(moving((await only({ state: "blocked" })).dot)).toBe(false);
  });

  it("沒有回報狀態：沒有狀態文字與圓點", async () => {
    const { item, dot } = await only({ state: null });
    expect(dot).toBeNull();
    expect(item.textContent).toMatch(/^修正登入頁的錯字\s+t17p\s+測試都通過了\s*$/);
    expect(second(item).line.title).toBe("測試都通過了");
  });

  it("念出來的順序是圖示、名稱、編號、正在做的事、狀態", async () => {
    const { app, item } = await only({
      name: { kind: "speclink", text: "bulk-export" },
      step: { kind: "skill", skill: "speclink-apply" },
    });
    expect(screen.getByRole("button", { name: "Claude Code bulk-export t17p 實作 工作中" })).toBe(item);
    await app.expectAccessible();
  });

  describe("一般的終端機只占一行", () => {
    const shell: Partial<Row> = { agent: "terminal", program: "node", state: null };
    const named = (text: string): Partial<Row> => ({ ...shell, name: { kind: "text", text }, step: { kind: "text", text: "node" } });
    /** 看得到的文字；目前執行的程式只念出來。 */
    const seen = (item: HTMLElement) => {
      const copy = item.cloneNode(true) as HTMLElement;
      copy.querySelectorAll(".sr-only").forEach((one) => one.remove());
      return copy.textContent!.trim().split(/\s+/);
    };

    it("一行寫出圖示、名稱與編號；程式名稱在提示裡，也念得出來", async () => {
      const { app, item, dot } = await only(named("dev-server"));
      expect(screen.getByRole("button", { name: "終端機 dev-server t17p node" })).toBe(item);
      expect(seen(item)).toEqual(["dev-server", "t17p"]);
      expect(dot).toBeNull();
      expect(item.classList).toContain("h-7");
      expect(within(item).getByText("dev-server").closest("[title]")!.getAttribute("title")).toBe("dev-server · node");
      await app.expectAccessible();
    });

    it("名稱是一般粗細，選取時也是；太長時截短，編號不會", async () => {
      const long = "跑匯出的端對端測試並把結果寫進報告".repeat(3);
      const { item } = await only(named(long));
      const name = within(item).getByText(long);
      expect(name.closest(".truncate")).toBeTruthy();
      expect(name.closest(".font-semibold")).toBeNull();
      expect(within(item).getByText("t17p").closest(".shrink-0")).toBeTruthy();
      await userEvent.click(item);
      expect(item.getAttribute("aria-current")).toBe("page");
      // 選取的那一列是中等粗細，名稱自己維持一般粗細。
      expect(name.classList).toContain("font-normal");
    });

    it("名稱就是目前執行的程式：只寫一次", async () => {
      const { item } = await only({ ...shell, program: "zsh", name: { kind: "text", text: "zsh" }, step: null });
      expect(screen.getByRole("button", { name: "終端機 zsh t17p" })).toBe(item);
      expect(within(item).getByText("zsh").closest("[title]")!.getAttribute("title")).toBe("zsh");
    });

    it("縮排的也是一行，念得出由哪一個開啟", async () => {
      openApp(
        herdState({ projects: [project("acme-web", [row({ address: "t1" }), row({ ...named("e2e"), address: "t2", parent: "t1", depth: 1 })])] }),
      );
      const [, item] = rowsIn(await group("acme-web"));
      expect(screen.getByRole("button", { name: "終端機 e2e t2 node 由 t1 開啟" })).toBe(item);
      expect(seen(item)).toEqual(["e2e", "t2"]);
    });

    it("回報過狀態的不明程式算 agent，仍是兩行", async () => {
      const { item } = await only({ agent: "other", program: "mytool" });
      expect(seen(item)).toEqual(["修正登入頁的錯字", "t17p", "測試都通過了"]);
      expect(item.classList).not.toContain("h-7");
      expect(within(item).getByText("修正登入頁的錯字").classList).toContain("font-semibold");
    });
  });

  it("名稱與訊息都很長：兩者可以截短，編號、圓點與狀態文字不會", async () => {
    const [long, message] = ["把匯出改成背景執行並補上進度".repeat(4), "正在讀匯出的程式".repeat(8)];
    const { app, item, dot } = await only({
      name: { kind: "text", text: long },
      step: { kind: "text", text: message },
      state: "blocked",
      waiting: "question",
    });
    const name = within(item).getByText(long);
    expect(name.classList).toContain("truncate");
    expect(name.title).toBe(long);
    expect(within(item).getByText(message).classList).toContain("truncate");
    for (const whole of [within(item).getByText("t17p"), dot!, within(item).getByText("在問你問題")]) {
      expect(whole.closest(".shrink-0")).toBeTruthy();
      expect(whole.closest(".truncate")).toBeNull();
    }
    await app.expectAccessible();
  });

  it.each([
    ["claude", "Claude Code"],
    ["codex", "Codex"],
    ["pi", "Pi"],
    ["antigravity", "Antigravity"],
    ["other", "其他 agent"],
  ] as const)("%s 的圖示念作 %s；什麼都沒說時，正在做的事也寫它", async (agent, name) => {
    const { item } = await only({ agent, step: null, state: "idle" });
    expect(within(item).getByRole("img", { name })).toBeTruthy();
    expect(within(item).getByText(name).parentElement!.title).toBe(`${name} · 閒著`);
  });
});

describe("子終端機縮排在開它的那個底下", () => {
  /** 每一列的編號、左邊距與念出來的名稱。 */
  const shown = async () =>
    rowsIn(await group("acme-web")).map((item) => ({
      item,
      address: item.textContent!.match(/t\d+/)![0],
      indent: item.parentElement!.style.marginLeft,
    }));

  it("縮排的列念得出由哪一個開啟；最外層的沒有", async () => {
    const app = openApp(
      herdState({
        projects: [
          project("acme-web", [
            row({ address: "t218", created: 1 }),
            row({ address: "t219", created: 3, parent: "t218", depth: 1, agent: "terminal", state: null, name: { kind: "text", text: "e2e" } }),
            row({ address: "t220", created: 4, parent: "t218", depth: 1 }),
            // 開它的已經結束，或在別的專案。
            row({ address: "t2", created: 2, parent: "t1" }),
          ]),
        ],
      }),
    );
    const lines = await shown();
    expect(lines.map(({ address, indent }) => [address, indent])).toEqual([
      ["t218", "0px"],
      ["t219", "18px"],
      ["t220", "18px"],
      ["t2", "0px"],
    ]);
    expect(screen.getByRole("button", { name: "終端機 e2e t219 測試都通過了 由 t218 開啟" })).toBeTruthy();
    // 前一列是同一層的時候，開它的仍是上一層的那一個。
    expect(screen.getByRole("button", { name: /t220 .*由 t218 開啟$/ })).toBeTruthy();
    for (const { item } of [lines[0], lines[3]]) expect(item.textContent).not.toContain("開啟");
    await app.expectAccessible();
  });

  it("超過 4 層：照順序排，縮排停在第 4 層，仍念得出由哪一個開啟", async () => {
    const rows = [0, 1, 2, 3, 4, 5, 6].map((depth) => row({ address: `t${depth + 1}`, parent: `t${depth}`, depth }));
    openApp(herdState({ projects: [project("acme-web", rows)] }));
    const lines = await shown();
    expect(lines.map(({ indent }) => indent)).toEqual(["0px", "18px", "36px", "54px", "72px", "72px", "72px"]);
    expect(lines[6].item.textContent).toContain("由 t6 開啟");
  });
});

describe("連接線畫出是誰開的", () => {
  const px = (length: string) => Number(length.replace("px", ""));

  /** 每一列的直線與轉角在左欄的什麼位置，由左到右；第 1 層是 24，往裡一層多 18。 */
  const linesOf = async () => {
    const places = rowsIn(await group("acme-web")).map((item) => {
      const box = item.parentElement!;
      const parts = [...box.querySelectorAll<HTMLElement>("[aria-hidden=true].pointer-events-none > *")];
      const at = (ones: HTMLElement[]) => ones.map(({ style }) => px(box.style.marginLeft) + px(style.left)).sort((a, b) => a - b);
      const isCorner = (one: HTMLElement) => one.classList.contains("border-b");
      return [
        item.textContent!.match(/t\d+/)![0],
        { corner: at(parts.filter(isCorner)), straight: at(parts.filter((one) => !isCorner(one))) },
      ];
    });
    return Object.fromEntries(places);
  };

  it("一個 agent 開了兩個 agent：直線穿過孫層，到最後一個為止", async () => {
    const app = openApp(
      herdState({
        projects: [project("acme-web", [row({ address: "t1" }), child("t2", "t1", 1), child("t3", "t2", 2, { agent: "terminal", state: null }), child("t4", "t1", 1)])],
      }),
    );
    expect(await linesOf()).toEqual({
      // 沒有連到上面的線，只從自己的圖示往下接。
      t1: { corner: [], straight: [24] },
      t2: { corner: [24], straight: [24, 42] },
      t3: { corner: [42], straight: [24] },
      t4: { corner: [24], straight: [] },
    });
    await app.expectAccessible();
  });

  it("開它的結束了：移到最外層的沒有連接線，直線只連到還在的", async () => {
    openApp(herdState({ projects: [project("acme-web", [row({ address: "t1" }), child("t4", "t1", 1), child("t3", "t2", 0)])] }));
    expect(await linesOf()).toEqual({
      t1: { corner: [], straight: [24] },
      t4: { corner: [24], straight: [] },
      t3: { corner: [], straight: [] },
    });
  });

  it("超過 4 層的和第 4 層畫在同一個位置", async () => {
    const rows = [0, 1, 2, 3, 4, 5].map((depth) => child(`t${depth + 1}`, `t${depth}`, depth));
    openApp(herdState({ projects: [project("acme-web", rows)] }));
    const lines = await linesOf();
    expect(lines.t4).toEqual({ corner: [60], straight: [78] });
    expect(lines.t5).toEqual({ corner: [78], straight: [78] });
    expect(lines.t6).toEqual({ corner: [78], straight: [] });
  });

  it("不接收滑鼠，也不念出來：橫線在那一列按鈕的範圍裡，點下去就是點那一列", async () => {
    openApp(herdState({ projects: [project("acme-web", [row({ address: "t1" }), child("t2", "t1", 1)])] }));
    const [, item] = rowsIn(await group("acme-web"));
    const corner = item.parentElement!.querySelector<HTMLElement>(".border-b")!;
    expect(corner.closest(".pointer-events-none")!.getAttribute("aria-hidden")).toBe("true");
    // 按鈕從縮排之後開始，8px 寬的轉角整個在它 16px 的左內距裡。
    expect(item.classList).toContain("pl-4");
    expect(corner.classList).toContain("w-2");
    expect(px(corner.style.left)).toBeGreaterThan(0);
    expect(px(corner.style.left) + 8).toBeLessThanOrEqual(16);
  });
});

describe("收起一列底下的終端機", () => {
  /** 跑測試用的一般終端機。 */
  const testTerminal = (address: string, parent = "t218", depth = 1) =>
    child(address, parent, depth, { agent: "terminal", state: null, name: { kind: "text", text: `e2e-${address}` } });
  const t218 = row({ address: "t218" });
  const five = [t218, ...["t219", "t220", "t221", "t222"].map((address) => testTerminal(address))];
  /** `t1` 開了 `t218`，`t218` 開了 `t219`。 */
  const nested = [row({ address: "t1" }), child("t218", "t1", 1), testTerminal("t219", "t218", 2)];

  const column = async () => within(await group("acme-web"));
  const collapse = async (address: string) => userEvent.click((await column()).getByRole("button", { name: `收起 ${address} 開的終端機` }));
  const expand = async (address: string) => userEvent.click((await column()).getByRole("button", { name: `展開 ${address} 開的終端機` }));
  const arrowOf = async (address: string) => (await column()).getByRole("button", { name: new RegExp(`^(收起|展開) ${address} 開的終端機$`) });
  /** `opener` 底下收起的那一行。 */
  const lineOf = async (opener: string, text: string) => (await column()).getByRole("button", { name: `${text} 由 ${opener} 開啟` });
  const closeOf = async (address: string) => (await column()).getByRole("button", { name: `關閉 ${address}` });
  const rowOf = async (address: string) => rowsIn(await group("acme-web")).find((one) => within(one).queryByText(address))!;
  /** 由上到下的每一項：編號，或收起的那一行看得到的字。 */
  const shown = async () =>
    [...(await group("acme-web")).querySelectorAll<HTMLElement>("button")]
      .filter((one) => rowsIn(one.parentElement!).includes(one) || /^收起 \d+ 個/.test(one.textContent!))
      .map((one) => one.textContent!.match(/^收起.*(?= 由)|t\d+/)?.[0])
      .filter(Boolean);
  const current = () => document.querySelector("aside [aria-current]")?.textContent?.match(/t\d+/)?.[0];

  it("四個測試用的終端機換成一行；那一列仍是選取的，主區與終端機都不受影響", async () => {
    const { app, terminals, input } = await openCard(five);
    await waitFor(() => expect(terminals.region("t218").contains(document.activeElement)).toBe(true));
    const arrow = (await column()).getByRole("button", { name: "收起 t218 開的終端機" });
    expect(arrow.getAttribute("aria-expanded")).toBe("true");
    await app.expectAccessible();

    await collapse("t218");
    expect(await shown()).toEqual(["t218", "收起 4 個"]);
    expect([arrow.getAttribute("aria-label"), arrow.getAttribute("aria-expanded")]).toEqual(["展開 t218 開的終端機", "false"]);
    expect(current()).toBe("t218");
    expect(app.calls("close_agents")).toEqual([]);
    expect(terminals.latest("t218").closed).toBe(false);
    // 正在打字的終端機沒有失去焦點。
    await userEvent.keyboard("ls");
    await waitFor(() => expect(input()).toBe("ls"));
    await app.expectAccessible();

    await expand("t218");
    expect(await shown()).toEqual(["t218", "t219", "t220", "t221", "t222"]);
  });

  it("沒有開其他終端機的列沒有小箭頭", async () => {
    openApp(listed([...five, row({ address: "t300" })]));
    expect((await column()).getAllByRole("button", { name: /開的終端機$/ })).toHaveLength(1);
  });

  it("主區正在看的那一個被收起來：主區不變，左欄沒有選取的列，專案的方塊仍是主色", async () => {
    const { terminals } = await openCard(five);
    await select("t219");
    await terminals.ready("t219");
    await collapse("t218");
    expect(current()).toBeUndefined();
    expect(main().getByText("t219")).toBeTruthy();
    expect((await group("acme-web")).querySelector("button > [aria-hidden]")!.classList).toContain("bg-primary");
    // 從設定回到原本的終端機不算換，仍是收起來的。
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await userEvent.click(screen.getByRole("button", { name: "完成" }));
    expect(main().getByText("t219")).toBeTruthy();
    expect([current(), await shown()]).toEqual([undefined, ["t218", "收起 4 個"]]);
  });

  it("展開外層時，裡層自己收起的仍是收起來的", async () => {
    openApp(listed(nested));
    await collapse("t218");
    await collapse("t1");
    expect(await shown()).toEqual(["t1", "收起 2 個"]);
    await expand("t1");
    expect(await shown()).toEqual(["t1", "t218", "收起 1 個"]);
  });

  it("收起來之後又開了新的：仍收著，數量加一；hc 停了再接回來也是", async () => {
    const app = openApp(listed(five));
    await collapse("t218");
    const more = listed([...five, testTerminal("t223")]);
    await app.send(more);
    expect(await shown()).toEqual(["t218", "收起 5 個"]);
    await app.send({ ...listed([]), connection: { state: "notRunning", version: null } });
    await app.send(more);
    expect(await shown()).toEqual(["t218", "收起 5 個"]);
  });

  it("開它的結束了：還在執行的出現在最外層", async () => {
    const app = openApp(listed(five));
    await collapse("t218");
    await app.send(listed([{ ...testTerminal("t219"), depth: 0 }]));
    expect(await shown()).toEqual(["t219"]);
  });

  it("打開設定再回來，仍是收起來的；重新打開 app 後全部展開", async () => {
    openApp(listed(five));
    await collapse("t218");
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await userEvent.click(screen.getByRole("button", { name: "完成" }));
    expect(await shown()).toEqual(["t218", "收起 4 個"]);
    cleanup();
    openApp(listed(five));
    expect(await shown()).toHaveLength(5);
  });

  it("連接線：收起的那一行接在開它們的那一列底下，畫在第一個子項的位置", async () => {
    openApp(listed([...nested, child("t4", "t1", 1)]));
    await collapse("t218");
    const line = await lineOf("t218", "收起 1 個");
    expect(line.classList).toContain("h-7");
    expect(line.parentElement!.style.marginLeft).toBe("36px");
    // 自己的轉角，和穿過它接到 `t4` 的外層直線。
    expect(line.parentElement!.querySelector("[aria-hidden=true]")!.children).toHaveLength(2);
  });

  describe("收起來時寫出有幾個與誰要處理", () => {
    const inside = (blocked: number, error: number) =>
      [0, 1, 2, 3, 4].map((at) =>
        child(`t${300 + at}`, "t1", 1, { state: at < blocked ? "blocked" : at < blocked + error ? "error" : "working" }),
      );
    const opened = (blocked: number, error: number) => listed([row({ address: "t1" }), ...inside(blocked, error)]);

    it.each([
      [0, 0, "收起 5 個", "muted-foreground"],
      [1, 0, "收起 5 個 · 1 個在等你", "status-warning"],
      [0, 2, "收起 5 個 · 2 個出錯了", "destructive"],
      [1, 2, "收起 5 個 · 1 個在等你 · 2 個出錯了", "status-warning"],
    ])("%i 個在等、%i 個出錯：「%s」", async (blocked, error, text, color) => {
      const app = openApp(opened(blocked, error));
      await collapse("t1");
      const line = await lineOf("t1", text);
      const label = within(line).getByText(text);
      expect(label.classList).toContain(`text-${color}`);
      // 太長時截短，停在上面看得到全文。
      expect(label.closest("[title]")!.getAttribute("title")).toBe(text);
      await app.expectAccessible();
    });

    it("裡面的 agent 開始等使用者：那一行跟著改變，列的數量不變", async () => {
      const app = openApp(opened(0, 0));
      await collapse("t1");
      expect(await shown()).toEqual(["t1", "收起 5 個"]);
      const line = await lineOf("t1", "收起 5 個");
      act(() => line.focus());
      await app.send(opened(1, 0));
      expect(await shown()).toEqual(["t1", "收起 5 個 · 1 個在等你"]);
      expect(document.activeElement).toBe(line);
    });

    it("用鍵盤按那一行：展開，焦點在小箭頭，主區沒有改變", async () => {
      await openCard([t218, row({ address: "t1" }), ...inside(0, 0)]);
      await collapse("t1");
      const line = await lineOf("t1", "收起 5 個");
      expect(line.getAttribute("aria-expanded")).toBe("false");
      act(() => line.focus());
      await userEvent.keyboard("{Enter}");
      expect(await shown()).toHaveLength(7);
      expect(document.activeElement).toBe((await column()).getByRole("button", { name: "收起 t1 開的終端機" }));
      expect(current()).toBe("t218");
    });
  });

  /** 在 `opener` 收起的那一行連按兩下，第二下落在 `find` 找到的地方；它有沒有被當成按下。 */
  const pressTwice = async (opener: string, text: string, find: () => Promise<HTMLElement>) => {
    fireEvent.click(await lineOf(opener, text), { detail: 1 });
    const second = await find();
    // 按下時不拿走小箭頭的焦點。
    expect(fireEvent.mouseDown(second, { detail: 2 })).toBe(false);
    fireEvent.click(second, { detail: 2 });
    expect(document.activeElement).toBe(await arrowOf(opener));
  };

  it.each(["t218", "t219"])("主區是 %s，在收起的那一行連按兩下：只展開，第二下落在第一個子項上也不換主區", async (address) => {
    const { terminals } = await openCard(five);
    await select(address);
    await terminals.ready(address);
    await collapse("t218");
    await pressTwice("t218", "收起 4 個", () => rowOf("t219"));
    expect(await shown()).toHaveLength(5);
    expect(current()).toBe(address);
    expect(main().getByText(address)).toBeTruthy();
  });

  it.each([
    ["小箭頭", () => arrowOf("t218")],
    ["關閉按鈕", () => closeOf("t218")],
  ])("在收起的那一行連按兩下，第二下落在第一個子項的%s：也只展開；之後照常可以按", async (_, find) => {
    const app = openApp(listed(nested), answering(NEEDS_CONFIRM));
    await collapse("t1");
    await pressTwice("t1", "收起 2 個", find);
    expect(await shown()).toEqual(["t1", "t218", "t219"]);
    expect(app.calls("close_agents")).toEqual([]);
    // 小箭頭從它自己開始連按時，兩下都算。
    await userEvent.dblClick(await arrowOf("t218"));
    expect(await shown()).toEqual(["t1", "t218", "t219"]);
    await collapse("t218");
    expect(await shown()).toEqual(["t1", "t218", "收起 1 個"]);
  });

  it("在列上連按兩下：換成那個終端機，焦點在裡面；正在看的那一列也是", async () => {
    const { terminals } = await openCard(five);
    await select("t219");
    await terminals.ready("t219");
    for (const address of ["t218", "t218", "t219"]) {
      await userEvent.dblClick(await rowOf(address));
      expect(current()).toBe(address);
      await waitFor(() => expect(terminals.region(address).contains(document.activeElement)).toBe(true));
    }
  });

  it("焦點在同一列的關閉按鈕：收起、展開、底下的都結束，焦點都留在原地", async () => {
    const { app } = await openCard(five);
    const close = await closeOf("t218");
    act(() => close.focus());
    await collapse("t218");
    expect(document.activeElement).toBe(close);
    await expand("t218");
    expect(document.activeElement).toBe(close);
    await collapse("t218");
    await app.send(listed([t218]));
    expect(document.activeElement).toBe(close);
  });

  it("焦點在關閉按鈕，主區正在看的那一個自己結束：焦點留在原地", async () => {
    const { app, terminals } = await openCard(five);
    await select("t219");
    await terminals.ready("t219");
    const close = await closeOf("t218");
    act(() => close.focus());
    await app.send(listed(five.filter(({ address }) => address !== "t219")));
    expect(current()).toBeUndefined();
    expect(document.activeElement).toBe(close);
  });

  it("按了關閉還沒回應就展開：之後不再問「關閉？」，焦點留在小箭頭", async () => {
    let answer = (_: unknown) => {};
    await openCard(five, { close_agents: () => new Promise((resolve) => (answer = resolve)) });
    await collapse("t218");
    await userEvent.click(await closeOf("t218"));
    await userEvent.click(await lineOf("t218", "收起 4 個"));
    await act(async () => answer([{ address: "t218", outcome: "needsConfirm", children: 4 }]));
    expect(document.querySelector("[data-close=asking]")).toBeNull();
    expect(document.activeElement).toBe(await arrowOf("t218"));
    expect((await closeOf("t218")).hasAttribute("disabled")).toBe(false);
  });

  it("「關閉？」還在時按收起的那一行：先恢復原狀，焦點才移到小箭頭", async () => {
    const { app } = await openCard(five, answering({ outcome: "needsConfirm", children: 4 }));
    await collapse("t218");
    await userEvent.click(await closeOf("t218"));
    const asking = () => document.querySelector("[data-close=asking]");
    expect(asking()).toBeTruthy();
    const arrow = await arrowOf("t218");
    // 「關閉？」在的時候小箭頭是隱藏的，瀏覽器不讓它得到焦點。
    const seen: unknown[] = [];
    arrow.addEventListener("focus", () => seen.push(asking()));
    await userEvent.click(await lineOf("t218", "收起 4 個"));
    expect(seen).toEqual([null]);
    expect(document.activeElement).toBe(arrow);
    expect(await closeOf("t218")).toBeTruthy();
    expect(app.calls("close_agents")).toHaveLength(1);
  });

  it.each([
    ["裡層的小箭頭", () => arrowOf("t218")],
    ["裡層收起的那一行", () => lineOf("t218", "收起 1 個")],
    ["裡層的列", () => rowOf("t218")],
  ])("焦點在%s時收起外層：焦點移到按下的小箭頭", async (_, find) => {
    openApp(listed(nested));
    await collapse("t218");
    const inner = await find();
    act(() => inner.focus());
    await collapse("t1");
    expect(inner.isConnected).toBe(false);
    expect(document.activeElement).toBe(await arrowOf("t1"));
  });

  it.each([
    ["小箭頭", () => arrowOf("t218")],
    ["收起的那一行", () => lineOf("t218", "收起 4 個")],
  ])("焦點在%s時，底下的都結束了：焦點移到開它們的那一列，主區不變", async (_, find) => {
    const { app } = await openCard([row({ address: "t1" }), ...five]);
    await collapse("t218");
    const gone = await find();
    act(() => gone.focus());
    await app.send(listed([row({ address: "t1" }), t218]));
    expect(gone.isConnected).toBe(false);
    expect(document.activeElement).toBe(await rowOf("t218"));
    expect(current()).toBe("t1");
  });
});

describe("名稱優先取變更或討論", () => {
  it("變更與討論的名稱用等寬字型；標籤換成別的變更時名稱跟著換，編號不變", async () => {
    const named = (text: string) => row({ address: "t18k", name: { kind: "speclink", text } });
    const app = openApp(herdState({ projects: [project("acme-web", [named("bulk-export")])] }));
    expect(within(await group("acme-web")).getByText("bulk-export").classList).toContain("font-mono");
    await app.send(herdState({ projects: [project("acme-web", [named("add-team-invites")])] }));
    const [item] = rowsIn(await group("acme-web"));
    expect(within(item).getByText("add-team-invites")).toBeTruthy();
    expect(within(item).getByText("t18k")).toBeTruthy();
    expect(within(item).queryByText("bulk-export")).toBeNull();
  });

  it.each([
    ["terminal", "終端機"],
    ["claude", "Claude Code"],
  ] as const)("%s 還不知道叫什麼：名稱寫「%s」，不是空白", async (agent, kind) => {
    openApp(herdState({ projects: [project("acme-web", [row({ agent, name: { kind: "text", text: "" }, step: null })])] }));
    const [item] = rowsIn(await group("acme-web"));
    const [name] = within(item).getAllByText(kind);
    expect(name.closest("[title]")!.getAttribute("title")).toBe(kind);
  });

  it("其他的名稱照一般字型", async () => {
    openApp(herdState({ projects: [project("acme-web", [row()])] }));
    expect(within(await group("acme-web")).getByText("修正登入頁的錯字").classList).not.toContain("font-mono");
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
    ["speclink-improve", "找改善點"],
    ["speclink-audit", "安全檢查"],
    ["speclink-trace", "查來龍去脈"],
    ["speclink-lookup", "查規格"],
    ["speclink-manual", "產生手冊"],
    ["speclink-baseline", "建立初始規格"],
    ["speclink-config", "整理專案說明"],
    ["speclink-example", "example"],
  ])("%s 寫成 %s", async (skill, name) => {
    openApp(herdState({ projects: [project("acme-web", [row({ step: { kind: "skill", skill } })])] }));
    expect(within(await group("acme-web")).getByText(name)).toBeTruthy();
  });
});

describe("專案標題列", () => {
  /** 標題列的文字，不含底下的列。 */
  const heading = async (name: string) => (await group(name)).firstElementChild as HTMLElement;

  it("以字母方塊開頭，方塊裡是名稱的第一個字", async () => {
    const app = openApp(herdState({ projects: [project("acme-web"), project("文件站")] }));
    for (const [name, initial] of [["acme-web", "A"], ["文件站", "文"]]) {
      expect((await heading(name)).querySelector("button")!.firstElementChild!.textContent).toBe(initial);
    }
    await app.expectAccessible();
  });

  it("有還沒推送的提交：分支後面接數量，念得出是什麼", async () => {
    const branch = { name: "main", ahead: 2 };
    const app = openApp(herdState({ projects: [project("acme-web", [], { branch })] }));
    const title = await heading("acme-web");
    expect(title.textContent).toMatch(/acme-web\s*main\s*↑2$/);
    expect(within(title).getByLabelText("2 個提交還沒推送").textContent).toBe("↑2");
    await app.expectAccessible();

    await app.send(herdState({ projects: [project("acme-web", [], { branch: { name: "main", ahead: 0 } })] }));
    expect((await heading("acme-web")).textContent).toMatch(/acme-web\s*main\s*$/);
  });

  it("沒有對應的遠端分支：只寫分支；名稱很長時截短，滑鼠停在上面有全文", async () => {
    const name = "feature/把匯出改成背景執行並補上進度".repeat(3);
    openApp(herdState({ projects: [project("acme-web", [], { branch: { name, ahead: null } })] }));
    const title = await heading("acme-web");
    const branch = within(title).getByText(name);
    expect(branch.classList).toContain("truncate");
    expect(branch.title).toBe(name);
    expect(title.textContent).not.toContain("↑");
  });

  it("不是 git 專案：只有方塊與名稱，沒有錯誤", async () => {
    openApp(herdState({ projects: [project("docs-site")] }));
    expect((await heading("docs-site")).textContent).toBe("Ddocs-site");
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

describe("專案整列都可以點", () => {
  const button = async (name: string) => (await group(name)).querySelector("button")!;
  const classes = (element: Element) => element.className.split(/\s+/);
  /** 填滿主色的字母方塊屬於哪些專案。 */
  const filled = () =>
    [...document.querySelectorAll("aside section")]
      .filter((section) => classes(section.querySelector("button > [aria-hidden]")!).includes("bg-primary"))
      .map((section) => section.getAttribute("aria-label"));
  /** 淡主色底在哪裡：專案的名稱，或那一列的編號。 */
  const tinted = () =>
    [...document.querySelectorAll("aside section .bg-primary\\/12")].map(
      (one) => one.textContent!.match(/t\d\w+/)?.[0] ?? one.closest("section")!.getAttribute("aria-label"),
    );
  const two = (extra = {}) =>
    herdState({
      projects: [
        project("acme-web", [], { branch: { name: "main", ahead: 2 }, ...extra }),
        project("acme-api", [row({ address: "t1a2" })]),
      ],
    });

  it("名稱、分支與兩者之間的空白是同一個按鈕，填滿「＋」以外的寬度；按下打開專案的頁面", async () => {
    const app = openApp(two());
    const item = await button("acme-web");
    for (const text of ["acme-web", "main", "↑2"]) expect(within(item).getByText(text)).toBeTruthy();
    expect(classes(item)).toContain("flex-1");
    expect(within(await group("acme-web")).getByRole("button", { name: "acme-web main 2 個提交還沒推送" })).toBe(item);
    expect(filled()).toEqual([]);
    await userEvent.click(item);
    expect(await main().findByRole("heading", { name: "acme-web" })).toBeTruthy();
    expect(item.getAttribute("aria-current")).toBe("page");
    expect([filled(), tinted()]).toEqual([["acme-web"], ["acme-web"]]);
    await app.expectAccessible();
  });

  it("看著 agent 時，只有它的專案填滿主色；淡主色底在 agent 那一列", async () => {
    openApp(two(), fakeTerminals().commands);
    await select("t1a2");
    expect([filled(), tinted()]).toEqual([["acme-api"], ["t1a2"]]);
    expect((await button("acme-api")).getAttribute("aria-current")).toBeNull();
    // 設定頁不屬於任何專案。
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    expect([filled(), tinted()]).toEqual([[], []]);
  });

  it("按「＋」與小箭頭不會打開那個專案的頁面", async () => {
    const app = openApp(two(), { start_agent: () => "t18k" });
    await userEvent.click(await button("acme-web"));
    await userEvent.click(within(await group("acme-api")).getByRole("button", { name: "在 acme-api 開新的 agent" }));
    expect(app.calls("start_agent")).toMatchObject([{ start: { project: "/work/acme-api" } }]);
    await openMenu("acme-api");
    expect(filled()).toEqual(["acme-web"]);
  });

  it("找不到資料夾的專案也可以點，說明寫在名稱後面", async () => {
    openApp(two({ missing: true, branch: null }));
    expect((await button("acme-web")).textContent).toMatch(/^Aacme-web\s*找不到資料夾$/);
  });
});

describe("左欄最下面", () => {
  const item = (name: string) => screen.findByRole("button", { name });

  it("加入專案是有加號的資料夾；設定的右邊寫出 ⌘,", async () => {
    onMac();
    openApp(herdState({ projects: [project("acme-web")] }));
    expect((await item("加入專案")).querySelector("svg")!.classList).toContain("lucide-folder-plus");
    const keys = (await item("設定")).querySelector("kbd")!;
    expect(keys.textContent).toBe("⌘,");
    expect(keys.classList).not.toContain("font-mono");
  });

  it("沒有快捷鍵的平台不寫按鍵", async () => {
    openApp(herdState({ projects: [project("acme-web")] }));
    expect((await item("設定")).querySelector("kbd")).toBeNull();
  });
});

describe("專案選單", () => {
  it("macOS：在 Finder 打開專案的主資料夾", async () => {
    onMac();
    const app = openApp(herdState({ projects: [project("acme-web")] }));
    await userEvent.click((await openMenu("acme-web")).getByRole("menuitem", { name: "在 Finder 打開" }));
    expect(app.calls("open_folder")).toEqual([{ path: "/work/acme-web" }]);
  });

  it("其他平台寫成打開資料夾", async () => {
    openApp(herdState({ projects: [project("acme-web")] }));
    const menu = await openMenu("acme-web");
    expect(menu.getByRole("menuitem", { name: "打開資料夾" })).toBeTruthy();
    expect(menu.queryByText(/Finder/)).toBeNull();
  });

  it("資料夾不見了：標示找不到資料夾、不能打開，仍可以移出", async () => {
    onMac();
    const app = openApp(herdState({ projects: [project("acme-web", [], { missing: true })] }));
    expect(within(await group("acme-web")).getByText("找不到資料夾")).toBeTruthy();
    const menu = await openMenu("acme-web");
    expect(menu.getByRole("menuitem", { name: "在 Finder 打開" }).getAttribute("aria-disabled")).toBe("true");
    await userEvent.click(menu.getByRole("menuitem", { name: "移出清單" }));
    expect(app.calls("remove_project")).toEqual([{ path: "/work/acme-web" }]);
  });

  it("移出清單：只送出移出，左欄照後端的新內容更新", async () => {
    const app = openApp(herdState({ projects: [project("acme-web", [row()]), project("acme-api")] }));
    await userEvent.click((await openMenu("acme-web")).getByRole("menuitem", { name: "移出清單" }));
    await app.send(herdState({ projects: [project("acme-api")] }));
    expect(screen.queryByRole("region", { name: "acme-web" })).toBeNull();
    expect(screen.getByRole("region", { name: "acme-api" })).toBeTruthy();
  });

  it("移出失敗時說出原因", async () => {
    openApp(herdState({ projects: [project("acme-web")] }), {
      remove_project: () => Promise.reject("Permission denied (os error 13)"),
    });
    await userEvent.click((await openMenu("acme-web")).getByRole("menuitem", { name: "移出清單" }));
    expect(await screen.findByText("Permission denied (os error 13)")).toBeTruthy();
    expect(screen.getByRole("button", { name: "關閉通知" })).toBeTruthy();
  });
});

describe("移出清單後可以放回來", () => {
  const all = [project("acme-web"), project("acme-api", [row()]), project("docs-site")];
  /** 移出中間的 `acme-api`，等到說明出現。 */
  const removeApi = async (commands: Parameters<typeof openApp>[1] = {}) => {
    const app = openApp(herdState({ projects: all }), { remove_project: () => ({ index: 1 }), ...commands });
    await userEvent.click((await openMenu("acme-api")).getByRole("menuitem", { name: "移出清單" }));
    await app.send(herdState({ projects: [all[0], all[2]] }));
    await screen.findByText("已把 acme-api 移出清單");
    return app;
  };
  const buttons = () => screen.queryAllByRole("button", { name: "放回來" });
  const restore = async () => {
    // 換成新的一則時，舊的要一點時間才離開。
    await waitFor(() => expect(buttons()).toHaveLength(1));
    await userEvent.click(buttons()[0]);
  };

  it("說明資料夾與 agent 都沒有動；按「放回來」就帶著原本的位置放回去", async () => {
    const app = await removeApi();
    expect(screen.getByText("資料夾和裡面的 agent 都沒有動。")).toBeTruthy();
    await app.expectAccessible();
    await restore();
    expect(app.calls("restore_project")).toEqual([{ path: "/work/acme-api", index: 1 }]);
    await app.send(herdState({ projects: all }));
    expect(rowsIn(await group("acme-api"))).toHaveLength(1);
    await waitFor(() => expect(screen.queryByRole("button", { name: "放回來" })).toBeNull());
  });

  it("放不回去：說明原因，可以再按一次，時間重新計算", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const answers = [() => Promise.reject("Permission denied (os error 13)"), () => null];
    const app = await removeApi({ restore_project: () => answers.shift()!() });
    await act(() => vi.advanceTimersByTimeAsync(9000));
    await user.click(screen.getByRole("button", { name: "放回來" }));
    expect(await screen.findByText("沒有放回 acme-api")).toBeTruthy();
    expect(screen.getByText("Permission denied (os error 13)")).toBeTruthy();
    // 滑鼠停在通知上時不計時。
    await user.hover(screen.getByRole("main"));
    await act(() => vi.advanceTimersByTimeAsync(9000));
    await user.click(screen.getByRole("button", { name: "放回來" }));
    await waitFor(() => expect(screen.queryByRole("button", { name: "放回來" })).toBeNull());
    expect(app.calls("restore_project")).toHaveLength(2);
  });

  it("連續移出兩個：合在同一則，一次都放回原本的位置", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const app = await removeApi();
    await act(() => vi.advanceTimersByTimeAsync(9000));
    await userEvent.click((await openMenu("docs-site")).getByRole("menuitem", { name: "移出清單" }));
    await app.send(herdState({ projects: [all[0]] }));
    await screen.findByText("已把 acme-api、docs-site 移出清單");
    await act(() => vi.advanceTimersByTimeAsync(5000));
    await restore();
    // 後移出的先放回去，位置才對得上。
    await waitFor(() =>
      expect(app.calls("restore_project").map(({ path }) => path)).toEqual(["/work/docs-site", "/work/acme-api"]),
    );
  });

  it("先移出的比較晚有結果：仍照移出的先後放回", async () => {
    const answers: Record<string, (removed: { index: number }) => void> = {};
    const app = openApp(herdState({ projects: all }), {
      remove_project: ({ path }) => new Promise((done) => (answers[path as string] = done)),
    });
    for (const name of ["acme-web", "acme-api"]) {
      await userEvent.click((await openMenu(name)).getByRole("menuitem", { name: "移出清單" }));
    }
    await act(async () => answers["/work/acme-api"]({ index: 0 }));
    await screen.findByText("已把 acme-api 移出清單");
    await act(async () => answers["/work/acme-web"]({ index: 0 }));
    await screen.findByText("已把 acme-web、acme-api 移出清單");
    await restore();
    await waitFor(() =>
      expect(app.calls("restore_project").map(({ path }) => path)).toEqual(["/work/acme-api", "/work/acme-web"]),
    );
  });

  it("兩個裡有一個放不回去：只留下那一個", async () => {
    const app = await removeApi({
      restore_project: ({ path }) => (path === "/work/acme-api" ? Promise.reject("Permission denied (os error 13)") : null),
    });
    await userEvent.click((await openMenu("docs-site")).getByRole("menuitem", { name: "移出清單" }));
    await screen.findByText("已把 acme-api、docs-site 移出清單");
    await restore();
    expect(await screen.findByText("沒有放回 acme-api")).toBeTruthy();
    await restore();
    await waitFor(() => expect(app.calls("restore_project")).toHaveLength(3));
  });

  it("上一則已經關掉：之後移出的不會帶到它", async () => {
    await removeApi();
    await userEvent.click(screen.getByRole("button", { name: "關閉通知" }));
    await waitFor(() => expect(screen.queryByRole("button", { name: "放回來" })).toBeNull());
    await userEvent.click((await openMenu("docs-site")).getByRole("menuitem", { name: "移出清單" }));
    expect(await screen.findByText("已把 docs-site 移出清單")).toBeTruthy();
  });

  it("10 秒後消失", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await removeApi();
    await act(() => vi.advanceTimersByTimeAsync(9000));
    expect(screen.getByRole("button", { name: "放回來" })).toBeTruthy();
    await act(() => vi.advanceTimersByTimeAsync(2000));
    expect(screen.queryByRole("button", { name: "放回來" })).toBeNull();
  });

  it("沒有移出成功時，沒有「放回來」", async () => {
    openApp(herdState({ projects: all }), { remove_project: () => Promise.reject("Permission denied (os error 13)") });
    await userEvent.click((await openMenu("acme-api")).getByRole("menuitem", { name: "移出清單" }));
    await screen.findByText("Permission denied (os error 13)");
    expect(screen.queryByRole("button", { name: "放回來" })).toBeNull();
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
