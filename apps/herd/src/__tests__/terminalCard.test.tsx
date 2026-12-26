import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { toast } from "sonner";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Connection, Row } from "../herdState";
import { announced, fakeTerminals, listed, main, openCard, received } from "./fakeTerminals";
import { onMac } from "./onMac";
import { board, group, herdState, openApp, project, row, rowsIn, select, speclinkStatus, work } from "./openApp";
import { agentOn, cardsIn, change, column, openBoard, openCardMenu, started } from "./openBoard";

const button = (name: string) => main().getByRole<HTMLButtonElement>("button", { name });
/** 正在做某個變更的 agent。 */
const doing = (change: string): Partial<Row> => ({
  name: { kind: "speclink", text: change },
  step: { kind: "skill", skill: "speclink-apply" },
});

afterEach(() => vi.unstubAllGlobals());

describe("終端機卡上方和左欄寫同一個名稱", () => {
  /** 卡片上方，與左欄被選取的那一列。 */
  const header = () => main().getByRole("button", { name: "中斷" }).parentElement!;
  const selectedRow = () => document.querySelector<HTMLElement>("[aria-current]")!;

  it("依序是圖示、名稱、編號、正在做的事，並有狀態圓點與文字，和左欄相同", async () => {
    // 還沒有 Speclink 的專案，上方沒有換變更的選單。
    const { app } = await openCard([row({ address: "t18k", agent: "codex", ...doing("bulk-export") })], {
      read_board: () => Promise.reject("error.noSpecs"),
    });
    const [back, icon] = header().children;
    expect(within(back as HTMLElement).getByRole("button", { name: "返回看板" })).toBeTruthy();
    expect(main().getByRole("img", { name: "Codex" })).toBe(icon);
    expect(header().textContent).toMatch(/^看板\s*bulk-export\s*t18k\s*實作\s*\/work\/acme-web\s*中斷\s*工作中$/);
    for (const text of ["bulk-export", "t18k", "實作", "工作中"]) {
      expect(within(header()).getByText(text).closest(".sr-only")).toBeNull();
      expect(within(selectedRow()).getByText(text)).toBeTruthy();
    }
    for (const place of [header(), selectedRow()]) {
      expect([...place.querySelector(".rounded-full")!.classList]).toEqual(expect.arrayContaining(["animate-spin", "text-status-progress"]));
    }
    expect(within(header()).getByText("bulk-export").closest("[title]")!.classList).toContain("font-semibold");
    await app.expectAccessible();
  });

  it("狀態改變時換成新的圓點與文字；換了變更時換成新的名稱，不重新打開終端機", async () => {
    const { app } = await openCard([row({ address: "t18k", ...doing("bulk-export") })]);
    const asking: Partial<Row> = { state: "blocked", waiting: "question" };
    await app.send(listed([row({ address: "t18k", ...doing("bulk-export"), ...asking })]));
    expect(within(header()).getByText("在問你問題").classList).toContain("text-status-warning");
    expect(header().querySelector(".rounded-full")!.classList).toContain("bg-status-warning");
    expect(within(header()).queryByText("工作中")).toBeNull();

    await app.send(listed([row({ address: "t18k", ...doing("add-team-invites"), ...asking })]));
    expect(within(header()).getByText("add-team-invites")).toBeTruthy();
    expect(within(header()).queryByText("bulk-export")).toBeNull();
    expect(app.calls("terminal_open")).toHaveLength(1);
  });

  it("送出下一步：上方與左欄第二行的提示都換成新的做法", async () => {
    const { app } = await openCard([row({ address: "t18k", ...doing("bulk-export") })]);
    /** 左欄那一列第二行的提示。 */
    const hint = () => selectedRow().querySelector("[title*=' · ']")!.getAttribute("title");
    expect([within(header()).queryByText("實作") !== null, hint()]).toEqual([true, "實作 · 工作中"]);
    await app.send(listed([row({ address: "t18k", ...doing("bulk-export"), step: { kind: "skill", skill: "speclink-quality" } })]));
    expect(within(header()).getByText("品質關卡")).toBeTruthy();
    expect(within(header()).queryByText("實作")).toBeNull();
    expect(hint()).toBe("品質關卡 · 工作中");
  });

  it("名稱、正在做的事與資料夾可以截短，滑鼠停在上面有全文；編號與狀態文字不會截短", async () => {
    const [name, message, folder] = ["把匯出改成背景執行".repeat(9), "正在讀程式".repeat(20), `/work/${"很深/".repeat(30)}`];
    await openCard([row({ name: { kind: "text", text: name }, step: { kind: "text", text: message }, folder })]);
    for (const text of [name, message, folder]) {
      const shown = within(header()).getByText(text);
      expect(shown.classList).toContain("truncate");
      expect(shown.title).toBe(text);
    }
    for (const text of ["t17p", "工作中"]) {
      expect(within(header()).getByText(text).classList).toContain("shrink-0");
      expect(within(header()).getByText(text).classList).not.toContain("truncate");
    }
    expect(button("打開資料夾").classList).toContain("shrink-0");
  });

  it("還不知道叫什麼：名稱寫種類，和左欄相同", async () => {
    await openCard([row({ agent: "terminal", state: null, name: { kind: "text", text: "" }, step: null })]);
    const [name] = within(header()).getAllByText("終端機");
    expect(name.title).toBe("終端機");
    expect(name.classList).toContain("font-semibold");
  });

  it("一般的終端機：沒有狀態圓點與文字", async () => {
    const shell: Partial<Row> = { agent: "terminal", state: null, name: { kind: "text", text: "dev-server" } };
    await openCard([row({ ...shell, step: { kind: "text", text: "zsh" } })]);
    expect(header().textContent).toMatch(/^看板\s*dev-server\s*t17p\s*zsh\s*\/work\/acme-web\s*中斷\s*$/);
    expect(header().querySelector(".rounded-full")).toBeNull();
  });
});

describe("回到專案", () => {
  const doingExport = row({ work: work({ change: "bulk-export", skill: "speclink-apply" }) });
  const tab = (name: string) => main().getByRole("tab", { name: new RegExp(`^${name}`) });
  /** 從左欄進入終端機。 */
  const enter = async (terminals: ReturnType<typeof fakeTerminals>, address: string) => {
    await select(address);
    await terminals.ready(address);
  };

  it("從看板進去再按「看板」：回到同一個看板，捲動位置與搜尋文字不變，終端機沒有中斷，焦點在「變更」", async () => {
    const { app, terminals } = await openBoard(board([change("bulk-export"), change("add-team-invites")]), [doingExport]);
    await userEvent.type(main().getByRole("textbox"), "export");
    const list = column("proposed").querySelector<HTMLElement>(".overflow-y-auto")!;
    list.scrollTop = 120;
    await userEvent.click(agentOn("bulk-export", "t17p").getByRole("button", { name: /t17p.*工作中/ }));
    await terminals.ready("t17p");
    expect(button("返回看板").textContent).toBe("看板");
    expect(main().queryByRole("tab", { name: "變更" })).toBeNull();
    await app.expectAccessible();

    await userEvent.click(button("返回看板"));
    expect(column("proposed").querySelector(".overflow-y-auto")).toBe(list);
    expect(list.scrollTop).toBe(120);
    expect(list.closest("[hidden]")).toBeNull();
    expect(cardsIn("proposed")).toEqual(["bulk-export"]);
    expect(document.activeElement).toBe(tab("變更"));
    expect(app.calls("terminal_close")).toEqual([]);
    expect(document.querySelector("aside [aria-current]")!.textContent).toContain("acme-web");
  });

  it("在終端機的時候，看板不重讀也不收快捷鍵；回來才補讀", async () => {
    onMac();
    const { app, terminals } = await openBoard(board([change("bulk-export")]), [doingExport]);
    await userEvent.click(tab("路線圖"));
    await enter(terminals, "t17p");
    await act(async () => {});
    const reads = () => app.calls("read_board").length;
    const before = reads();
    await app.sendChanged("acme-web");
    expect(reads()).toBe(before);
    await userEvent.keyboard("{Meta>}f{/Meta}");
    expect(button("返回路線圖").textContent).toBe("路線圖");
    await userEvent.click(button("返回路線圖"));
    await waitFor(() => expect(reads()).toBeGreaterThan(before));
    expect(tab("路線圖").getAttribute("aria-selected")).toBe("true");
  });

  it.each([
    // 那一列，與列上的 agent，點哪一個都進入它的終端機。
    ["路線圖", () => userEvent.click(main().getAllByRole("button", { name: /t17p/ })[0])],
    ["手動驗收", () => select("t17p")],
  ])("從%s進去：按鈕寫它的名稱，按下後回到那裡", async (view, go) => {
    const { terminals } = await openBoard(board([change("bulk-export")]), [doingExport]);
    await userEvent.click(tab(view));
    await go();
    await terminals.ready("t17p");
    expect(button(`返回${view}`).textContent).toBe(view);
    await userEvent.click(button(`返回${view}`));
    expect(tab(view).getAttribute("aria-selected")).toBe("true");
    expect(document.activeElement).toBe(tab("變更"));
  });

  it("沒打開過專案的頁面就從左欄進去：回到「變更」頁，畫出來之後焦點在它的頁籤", async () => {
    await openCard();
    await userEvent.click(await main().findByRole("button", { name: "返回看板" }));
    await waitFor(() => expect(document.activeElement).toBe(tab("變更")));
  });

  it("和整頁詳情的返回是同一種按鈕；文字截短時箭頭不縮小", async () => {
    const { terminals } = await openBoard(board([change("bulk-export")]), [doingExport]);
    await enter(terminals, "t17p");
    const [look, icon] = [button("返回看板").className, button("返回看板").querySelector("svg")!];
    expect(icon.classList).toContain("shrink-0");
    await userEvent.click(button("返回看板"));
    await userEvent.click((await openCardMenu("bulk-export", "t17p")).getByRole("menuitem", { name: "看整頁詳情" }));
    const back = await main().findByRole("button", { name: "返回看板" });
    expect(back.className).toBe(look);
    expect(back.querySelector("svg")!.getAttribute("class")).toBe(icon.getAttribute("class"));
  });

  it.each(["選單", "對話框"])("看板的%s開著時，剛開的 agent 出現了：它跟著關掉，鍵盤焦點在終端機", async (kind) => {
    const { terminals, setRows } = await openBoard(board([started("bulk-export", 0)]), [], { start_agent: () => "t18k" });
    await userEvent.click(screen.getByRole("button", { name: "在 acme-web 開新的 agent" }));
    const menu = await openCardMenu("bulk-export");
    if (kind === "對話框") {
      await userEvent.click(menu.getByRole("menuitem", { name: "退回提案中" }));
      await screen.findByRole("alertdialog");
    }
    await setRows([row({ address: "t18k" })]);
    await terminals.ready("t18k");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(screen.queryByRole("alertdialog")).toBeNull();
    const typing = terminals.region("t18k").querySelector("textarea");
    await waitFor(() => expect(document.activeElement).toBe(typing));
    await userEvent.click(button("返回看板"));
    await waitFor(() => expect(cardsIn("in-progress")).toEqual(["bulk-export"]));
  });

  it("設定開著時點同專案 agent 的系統通知：終端機後面沒有看板", async () => {
    const { app, terminals } = await openBoard(board([change("bulk-export")]), [doingExport]);
    await userEvent.click(screen.getByRole("button", { name: /^設定/ }));
    await app.openAgent("t17p");
    await terminals.ready("t17p");
    expect(column("proposed")).toBeNull();
    await userEvent.click(button("返回看板"));
    await waitFor(() => expect(cardsIn("proposed")).toEqual(["bulk-export"]));
  });

  it("停在手冊時從左欄進去：回到「變更」頁", async () => {
    const { terminals } = await openBoard(board(), [row()]);
    await userEvent.click(tab("手冊"));
    await enter(terminals, "t17p");
    await userEvent.click(button("返回看板"));
    expect(tab("變更").getAttribute("aria-selected")).toBe("true");
    expect(document.activeElement).toBe(tab("變更"));
  });

  it("畫出來之前使用者已經點了別的地方：不搶走焦點", async () => {
    let answer = () => {};
    const status = () => new Promise((done) => (answer = () => done(speclinkStatus())));
    const { app } = await openCard();
    await main().findByRole("button", { name: "返回看板" });
    app.answer("project_speclink", status);
    await userEvent.click(button("返回看板"));
    const elsewhere = screen.getByRole("button", { name: /^設定/ });
    act(() => elsewhere.focus());
    await act(async () => answer());
    await waitFor(() => expect(tab("變更")).toBeTruthy());
    expect(document.activeElement).toBe(elsewhere);
  });

  it.each([true, false])("專案沒有 Speclink：寫「Agent」，按下後是它的 agent 清單；選過「先不用」：%s", async (later) => {
    const t1b8 = row({ address: "t1b8", folder: "/work/docs-site" });
    const terminals = fakeTerminals();
    const app = openApp(herdState({ projects: [project("docs-site", [t1b8])] }), {
      ...terminals.commands,
      project_speclink: () => speclinkStatus({ state: "none", later }),
    });
    await enter(terminals, "t1b8");
    expect(button("返回 Agent").textContent).toBe("Agent");
    await userEvent.click(button("返回 Agent"));
    await waitFor(() => expect(document.activeElement).toBe(tab("Agent")));
    expect(main().getByRole("button", { name: "關閉 t1b8" })).toBeTruthy();
    expect(app.calls("terminal_close")).toEqual([]);
  });

  it("連線中斷：停用並說明原因，主區仍是終端機", async () => {
    const { app } = await openCard();
    await main().findByRole("button", { name: "返回看板" });
    await app.send(herdState({ connection: { state: "notRunning", version: null } }));
    expect(button("返回看板").disabled).toBe(true);
    expect(button("返回看板").closest<HTMLElement>("[title]")!.title).toBe("現在沒有連線");
    expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
    await app.expectAccessible();
  });
});

describe("複製編號", () => {
  it("按編號旁的按鈕：剪貼簿是編號，按鈕短暫顯示已複製", async () => {
    const user = userEvent.setup();
    const { app } = await openCard([row({ address: "t18k" })]);
    const copy = button("複製編號");
    expect(main().getByText("t18k").nextElementSibling).toBe(copy);
    expect(copy.hasAttribute("data-copied")).toBe(false);
    await user.click(copy);
    expect(await navigator.clipboard.readText()).toBe("t18k");
    expect(copy.hasAttribute("data-copied")).toBe(true);
    expect(announced()).toContain("已複製");
    await app.expectAccessible();
  });

  it("換到別的終端機：那邊的按鈕不會顯示已複製", async () => {
    const user = userEvent.setup();
    await openCard([row({ address: "t17p" }), row({ address: "t18k" })]);
    await user.click(button("複製編號"));
    expect(button("複製編號").hasAttribute("data-copied")).toBe(true);
    await select("t18k");
    expect(button("複製編號").previousElementSibling!.textContent).toBe("t18k");
    expect(button("複製編號").hasAttribute("data-copied")).toBe(false);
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
    expect(announced()).toContain("正在重新連線");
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

describe("終端機換了資料夾：主區跟著它", () => {
  const selected = () => document.querySelector("[aria-current=page]")?.textContent;
  /** 清單上有這些專案，`t17p` 在 `acme-web` 裡，主區正在看它。 */
  async function watching(...others: string[]) {
    const terminals = fakeTerminals();
    const at = (home: string, moved: Partial<Row>, ...names: string[]) =>
      herdState({ projects: ["acme-web", ...names].map((name) => project(name, name === home ? [row(moved)] : [])) });
    const app = openApp(at("acme-web", {}, ...others), terminals.commands);
    await select("t17p");
    await terminals.ready("t17p");
    await terminals.print("t17p", "打到一半的字");
    return {
      app,
      terminals,
      /** 後端說它現在在 `home` 底下。 */
      moves: (home: string, moved: Partial<Row>, ...names: string[]) => app.send(at(home, moved, ...names)),
      /** 同一個畫面，沒有重新打開，還收得到輸入。 */
      isUntouched: async () => {
        expect(main().getByRole("region", { name: "t17p 的畫面" })).toBeTruthy();
        expect(terminals.text("t17p")).toBe("打到一半的字");
        expect([app.calls("terminal_open").length, terminals.latest("t17p").closed]).toEqual([1, false]);
        const before = received(app);
        await act(async () => terminals.termOf("t17p").input("1"));
        await waitFor(() => expect(received(app)).toBe(`${before}1`));
      },
    };
  }

  it("換到清單上的另一個專案：在新的專案底下選取它，畫面與輸入沒有中斷", async () => {
    const { moves, isUntouched } = await watching("docs-site");
    await moves("docs-site", { folder: "/work/docs-site" }, "docs-site");
    expect(rowsIn(await group("docs-site"))[0].getAttribute("aria-current")).toBe("page");
    await isUntouched();
  });

  it("離開清單上的專案，執行的 agent 在問要不要信任資料夾：仍選著它，寫出在等使用者，可以直接回答", async () => {
    const { app, moves, isUntouched } = await watching();
    await moves("acme-web", { folder: "/work/playground", away: true, state: "blocked", waiting: "permission" });
    expect(rowsIn(await group("acme-web"))[0].getAttribute("aria-current")).toBe("page");
    expect(selected()).toContain("等你允許");
    await isUntouched();
    await app.expectAccessible();
  });

  it("離開的時候沒有換變更的選單，名稱、編號與狀態照舊；回來就有", async () => {
    const marked = { ...doing("bulk-export"), work: work({ change: "bulk-export" }) };
    const { app } = await openCard([row(marked)], { read_board: () => board([change("bulk-export")]) });
    const menu = () => main().queryByRole("button", { name: /^標記的變更：/ });
    await waitFor(() => expect(menu()).toBeTruthy());
    await app.send(listed([row({ ...marked, away: true, folder: "/work/playground", work: work() })]));
    expect(menu()).toBeNull();
    for (const text of ["bulk-export", "t17p", "工作中"]) expect(main().getByText(text)).toBeTruthy();
    await app.send(listed([row(marked)]));
    expect(menu()).toBeTruthy();
  });

  it("之後把那個資料夾加入清單：移到新的專案底下，主區沒有改變", async () => {
    const { moves, isUntouched } = await watching();
    await moves("acme-web", { folder: "/work/playground", away: true });
    await moves("playground", { folder: "/work/playground" }, "playground");
    expect(rowsIn(await group("playground"))[0].getAttribute("aria-current")).toBe("page");
    await isUntouched();
  });
});
