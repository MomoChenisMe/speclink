// 跨專案的搜尋：打開與關閉、分批讀進來的名單、用鍵盤選，以及打開選到的那一項。
// 比對什麼、怎麼排列見 search.test.ts。
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Board } from "../board";
import type { Project } from "../herdState";
import type { ListedEntry, Listing } from "../search";
import { ENTER } from "../shortcuts";
import { fakeTerminals, main, openCard } from "./fakeTerminals";
import { API, item, listing, WEB } from "./listings";
import { onMac, press } from "./onMac";
import { board, group, herdState, openApp, openMenu, project, row, speclinkStatus, work } from "./openApp";
import { change, COPY, openProject, talk } from "./openBoard";
import { acme, archivedItem, reads } from "./openLibrary";

/** 由測試決定什麼時候讀完一個專案；每次呼叫是 `runs` 的一項。 */
function fakeListings() {
  const runs: { onmessage: (listing: Listing) => void; finish: () => void; fail: (reason: string) => void }[] = [];
  const last = () => runs[runs.length - 1];
  return {
    runs,
    search_entries: ({ listings }: Record<string, unknown>) =>
      new Promise<void>((finish, fail) => {
        runs.push({ onmessage: (listing) => (listings as { onmessage: (listing: Listing) => void }).onmessage(listing), finish, fail });
      }),
    /** 讀完這幾個專案。 */
    send: (...listings: Listing[]) => act(async () => listings.forEach((one) => last().onmessage(one))),
    finish: () => act(async () => last().finish()),
    fail: (reason: string) => act(async () => last().fail(reason)),
  };
}

const dialog = () => screen.queryByRole("alertdialog", { name: "搜尋" });
const inDialog = () => within(dialog()!);
const input = () => screen.getByRole<HTMLInputElement>("combobox", { name: "搜尋" });
const toggle = () => act(async () => void press("k"));
/** 按視窗外面的暗處。對話框開著時 body 不收點擊，暗處自己收；jsdom 看不出來。 */
const outside = () => userEvent.click(dialog()!.previousElementSibling!, { pointerEventsCheck: 0 });
/** 有底色的字。 */
const marked = (within_: Element) => [...within_.querySelectorAll("mark")].map((one) => one.textContent);
const isClosed = () => waitFor(() => expect(dialog()).toBeNull());
const type = (text: string) => userEvent.type(input(), text);
const key = (key: string, extra: KeyboardEventInit = {}) => act(async () => void fireEvent.keyDown(input(), { key, ...extra }));
/** 結果的標題與名稱，由上到下。 */
const options = () => inDialog().queryAllByRole("option").map((one) => one.querySelector("[data-title]")?.textContent ?? one.textContent);
const groups = () => inDialog().queryAllByRole("group").map((one) => one.getAttribute("aria-label"));
/** 選到的那一項；輸入框指的和畫面標的要是同一個。 */
const chosen = () => {
  const [one, ...rest] = inDialog().getAllByRole("option", { selected: true });
  expect(rest).toEqual([]);
  expect(input().getAttribute("aria-activedescendant")).toBe(one.id);
  return one.querySelector("[data-title]")?.textContent ?? one.textContent;
};
const option = (name: string) => inDialog().getAllByRole("option").find((one) => one.querySelector("[data-title]")?.textContent === name)!;

/** 打開清單上有 `projects` 的 app，等到左欄畫出來。 */
async function openWith(projects: Project[], commands: Parameters<typeof openApp>[1] = {}) {
  const terminals = fakeTerminals();
  const names = fakeListings();
  const app = openApp(herdState({ projects }), { ...terminals.commands, search_entries: names.search_entries, ...commands });
  await group(projects[0]?.name ?? "acme-web");
  return { app, names, terminals };
}

/** 打開搜尋，兩個專案的名單都讀完了。 */
async function openSearch(entries: { web?: ListedEntry[]; api?: ListedEntry[] }, commands: Parameters<typeof openApp>[1] = {}, rows: { web?: Project["rows"]; api?: Project["rows"] } = {}) {
  const opened = await openWith([project("acme-web", rows.web), project("acme-api", rows.api)], commands);
  await toggle();
  await opened.names.send(listing(WEB, ...(entries.web ?? [])), listing(API, ...(entries.api ?? [])));
  await opened.names.finish();
  return opened;
}

beforeEach(onMac);
afterEach(() => vi.unstubAllGlobals());

describe("打開搜尋", () => {
  it("在終端機打字到一半按 ⌘K 再按 Esc：焦點回到終端機，按鍵沒有送進去", async () => {
    const { app, terminals, input: typed } = await openCard();
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    await userEvent.keyboard("abc");
    await waitFor(() => expect(typed()).toBe("abc"));
    let handled = false;
    await act(async () => void (handled = press("k")));
    expect(handled).toBe(true);
    expect(document.activeElement).toBe(input());
    await app.expectAccessible();
    await userEvent.keyboard("{Escape}");
    await isClosed();
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    await userEvent.keyboard("d");
    await waitFor(() => expect(typed()).toBe("abcd"));
  });

  it("左欄標題列的放大鏡：提示寫出 ⌘K；用滑鼠按時，關閉後焦點也回到終端機", async () => {
    const { terminals } = await openCard();
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    const button = within(screen.getByRole("complementary")).getAllByRole("button")[0];
    expect(button).toBe(screen.getByRole("button", { name: "搜尋" }));
    expect([button.textContent, button.title]).toEqual(["", "搜尋所有專案 ⌘K"]);
    await userEvent.click(button);
    expect(document.activeElement).toBe(input());
    await userEvent.keyboard("{Escape}");
    await isClosed();
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    await userEvent.click(button);
    await outside();
    await isClosed();
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
  });

  it("再按一次 ⌘K 關閉；按住不放只算第一下", async () => {
    await openWith([project("acme-web")]);
    await toggle();
    expect(dialog()).toBeTruthy();
    await act(async () => void press("k", { repeat: true }));
    expect(dialog()).toBeTruthy();
    await toggle();
    await isClosed();
  });

  it("搜尋開著時，其他快捷鍵沒有作用", async () => {
    const { app } = await openWith([project("acme-web", [row()])]);
    await toggle();
    expect(press("t")).toBe(true);
    expect(app.calls("start_agent")).toEqual([]);
    expect(dialog()).toBeTruthy();
  });

  it.each([
    ["還在讀的說明", () => inDialog().getByRole("status")],
    ["對話框的空白處", () => dialog()!],
  ])("按到%s，焦點仍然在輸入框", async (_, place) => {
    await openWith([project("acme-web")]);
    await toggle();
    await userEvent.keyboard("exp");
    await userEvent.click(place());
    await userEvent.keyboard("ort");
    expect(input().value).toBe("export");
  });

  it("其他對話框或選單開著時沒有作用", async () => {
    await openWith([project("acme-web")]);
    await openMenu("acme-web");
    await toggle();
    expect(dialog()).toBeNull();
    await userEvent.keyboard("{Escape}");
    await userEvent.click(screen.getByRole("button", { name: "加入專案" }));
    await toggle();
    expect(dialog()).toBeNull();
    expect(screen.getByRole("alertdialog", { name: "加入專案" })).toBeTruthy();
  });

  it("macOS 以外只有按鈕，沒有快捷鍵", async () => {
    vi.restoreAllMocks();
    await openWith([project("acme-web")]);
    await toggle();
    expect(dialog()).toBeNull();
    const button = screen.getByRole("button", { name: "搜尋" });
    expect(button.title).toBe("搜尋所有專案");
    await userEvent.click(button);
    expect(dialog()).toBeTruthy();
  });

  it("搜尋開著打字時，剛開的 agent 出現了：接著打的字還在同一行，關閉後焦點在它的終端機", async () => {
    const { app, terminals } = await openWith([project("acme-web")], { start_agent: () => "t18k" });
    await act(async () => void press("t"));
    await toggle();
    await userEvent.keyboard("exp");
    await app.send(herdState({ projects: [project("acme-web", [row({ address: "t18k" })])] }));
    await terminals.ready("t18k");
    expect(document.activeElement).toBe(input());
    await userEvent.keyboard("ort");
    expect(input().value).toBe("export");
    await userEvent.keyboard("{Escape}");
    await isClosed();
    await waitFor(() => expect(terminals.region("t18k").contains(document.activeElement)).toBe(true));
  });

  it("還沒輸入時列出所有 agent，在等使用者的在最前面，不受 5 項的限制", async () => {
    const rows = ["t1", "t2", "t3", "t4", "t5", "t6"].map((address) => row({ address, name: { kind: "text", text: `工作 ${address}` } }));
    rows[4].state = "blocked";
    const { app } = await openSearch({ web: [item("change", "bulk-export")] }, {}, { web: rows });
    expect(options()).toEqual(["工作 t5", "工作 t1", "工作 t2", "工作 t3", "工作 t4", "工作 t6"]);
    expect(option("工作 t5").textContent).toContain("在等你");
    expect(option("工作 t5").textContent).toContain("acme-web");
    // 工作中的轉圈，等使用者的是圓點。
    expect(["工作 t1", "工作 t5"].map((name) => option(name).querySelector(".animate-spin") !== null)).toEqual([true, false]);
    await app.expectAccessible();
  });

  it("還沒輸入時照左欄由上到下：子終端機接在開它的那個後面，不依開啟的先後", async () => {
    const at = (address: string, created: number, extra = {}) =>
      row({ address, created, name: { kind: "text", text: `工作 ${address}` }, ...extra });
    await openSearch({}, {}, { web: [at("t1", 1), at("t3", 3, { parent: "t1", depth: 1 }), at("t2", 2)] });
    expect(options()).toEqual(["工作 t1", "工作 t3", "工作 t2"]);
  });

  it("還沒輸入，也沒有 agent：說明可以找什麼", async () => {
    const { app } = await openSearch({});
    expect(options()).toEqual([]);
    expect(inDialog().getByText(/輸入幾個字/)).toBeTruthy();
    await app.expectAccessible();
  });
});

describe("最下面的按鍵說明", () => {
  it("固定寫出三個按鍵與用途，沒有關閉的按鈕", async () => {
    const { app } = await openSearch({});
    const hints = () => inDialog().getByText("關閉").parentElement!.textContent;
    expect(hints()).toBe(`↑ ↓ 選擇${ENTER} 打開esc 關閉`);
    expect(inDialog().queryByRole("button")).toBeNull();
    await app.expectAccessible();
    await type("沒有這個");
    expect(hints()).toContain("關閉");
  });

  it("用滑鼠按視窗外面：關閉，焦點回到原本的終端機，主區沒有改變", async () => {
    const { terminals } = await openCard();
    await toggle();
    await type("exp");
    await outside();
    await isClosed();
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    expect(terminals.opened).toHaveLength(1);
  });

  it("結果很多時只捲動清單：說明在清單外面，還在讀的專案寫在它上面", async () => {
    const { names } = await openWith([project("acme-web"), project("acme-api")]);
    await toggle();
    await names.send(listing(WEB, ...Array.from({ length: 30 }, (_, at) => item("change", `export-${at}`))));
    await type("export");
    const hints = inDialog().getByText("關閉").parentElement!;
    expect(inDialog().getByRole("listbox").contains(hints)).toBe(false);
    const reading = inDialog().getByText("還在讀 acme-api…");
    expect(reading.compareDocumentPosition(hints) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });
});

describe("標示符合的字", () => {
  const queue = item("change", "add-export-queue", "建立匯出佇列");

  it("說明裡有底色，名稱沒有", async () => {
    await openSearch({ web: [queue] });
    await type("匯出");
    expect(marked(option("add-export-queue"))).toEqual(["匯出"]);
    expect(marked(option("add-export-queue").querySelector("[data-title]")!)).toEqual([]);
  });

  it("好幾個詞分別標示，不分大小寫；agent 的名稱也標", async () => {
    await openSearch({ web: [queue] }, {}, { web: [row({ address: "t1", name: { kind: "text", text: "Export 匯出頁" } })] });
    await type("EXPORT 匯出");
    expect(marked(option("add-export-queue"))).toEqual(["export", "匯出"]);
    expect(marked(option("Export 匯出頁"))).toEqual(["Export", "匯出"]);
  });
});

describe("找到的結果", () => {
  const LIMIT = item("spec", "api-rate-limit", "每個帳號每分鐘的請求上限。", { headings: ["超過上限時回傳 429"] });

  it("依種類分組，寫出名稱、專案與符合的那一條需求", async () => {
    const { app } = await openSearch({ web: [item("change", "raise-limits", "超過上限的客戶變多了")], api: [LIMIT] });
    await type("超過上限");
    expect(groups()).toEqual(["變更", "規格"]);
    expect(options()).toEqual(["raise-limits", "api-rate-limit"]);
    // 技能跳窗的分組有色點；這裡沒有給，間距照舊。
    const title = inDialog().getByRole("group", { name: "變更" }).querySelector("[aria-hidden]")!.firstElementChild!;
    expect(title.childElementCount).toBe(0);
    expect([...title.classList]).toEqual(expect.arrayContaining(["px-2", "py-1"]));
    const found = option("api-rate-limit");
    expect(found.textContent).toContain("超過上限時回傳 429");
    expect(found.textContent).toContain("acme-api");
    expect(found.textContent).not.toContain("每個帳號");
    await app.expectAccessible();
  });

  it("目前的專案在前：主區換到 acme-api 之後，它的排在前面", async () => {
    const { names } = await openWith([project("acme-web"), project("acme-api")]);
    await openProject("acme-api");
    await toggle();
    await names.send(listing(WEB, item("spec", "login-web")), listing(API, item("spec", "login-api")));
    await type("login");
    expect(options()).toEqual(["login-api", "login-web"]);
  });

  it("沒有符合的：說明沒有找到，並寫出找的是哪些內容", async () => {
    const { app } = await openSearch({ web: [item("change", "bulk-export", "客戶要整批匯出。")] });
    await type("逾時");
    expect(options()).toEqual([]);
    expect(inDialog().getByText("沒有找到「逾時」")).toBeTruthy();
    expect(inDialog().getByText(/只找名稱、一行說明與規格的需求標題/)).toBeTruthy();
    await app.expectAccessible();
  });

  it("每組先列 5 項，用滑鼠或鍵盤都能展開其餘的；改了文字就收起來", async () => {
    const specs = Array.from({ length: 8 }, (_, n) => item("spec", `export-${n}`));
    const { app } = await openSearch({ web: [item("change", "bulk-export"), ...specs] });
    await type("export");
    expect(options()).toEqual(["bulk-export", "export-0", "export-1", "export-2", "export-3", "export-4", "再顯示 3 項"]);
    await userEvent.keyboard("{ArrowDown>6/}{Enter}");
    expect(options()).toEqual(["bulk-export", ...specs.map(({ name }) => name)]);
    // 停在剛出現的第一項，可以接著往下選。
    expect(chosen()).toBe("export-5");
    expect(dialog()).toBeTruthy();
    await app.expectAccessible();
    await type("-");
    expect(options()).toHaveLength(6);
    await userEvent.click(inDialog().getByText("再顯示 3 項"));
    expect(options()).toHaveLength(8);
    expect(document.activeElement).toBe(input());
  });

  it("方向鍵在所有組之間移動，到頭到尾就停住", async () => {
    await openSearch({ web: [item("change", "bulk-export"), item("spec", "export-csv"), item("manual", "export", "匯出 export")] });
    await type("export");
    const seen = [chosen()];
    for (const press of ["ArrowDown", "ArrowDown", "ArrowDown", "ArrowUp", "ArrowUp", "ArrowUp"]) {
      await key(press);
      seen.push(chosen());
    }
    expect(seen).toEqual(["bulk-export", "export-csv", "匯出 export", "匯出 export", "export-csv", "bulk-export", "bulk-export"]);
  });

  it("輸入法選字時的方向鍵、Enter 與 Esc 都是輸入法的", async () => {
    await openSearch({ web: [item("change", "bulk-export"), item("spec", "export-csv")] });
    await type("export");
    fireEvent.compositionStart(input());
    // 選字的按鍵有兩種樣子：Safari 在選完字之後才送出 Enter。
    for (const composing of [{ isComposing: true }, { keyCode: 229 }]) {
      for (const pressed of ["ArrowDown", "Enter", "Escape"]) await key(pressed, composing);
    }
    fireEvent.compositionEnd(input());
    expect(chosen()).toBe("bulk-export");
    expect(dialog()).toBeTruthy();
  });

  it("打開搜尋的那一下 Enter 還按著：不會打開第一項", async () => {
    await openWith([project("acme-web", [row()])]);
    await toggle();
    await key("Enter", { repeat: true });
    expect(dialog()).toBeTruthy();
  });
});

describe("名單分批讀進來", () => {
  it("agent 立刻出現；其他的讀完一個專案加一個，並說明還在讀哪些", async () => {
    const { app, names } = await openWith([project("acme-web", [row({ name: { kind: "text", text: "整批 export" } })]), project("acme-api")]);
    expect(names.runs).toEqual([]);
    await toggle();
    await type("export");
    expect(options()).toEqual(["整批 export"]);
    expect(inDialog().getByRole("status").textContent).toBe("還在讀 acme-web、acme-api…");
    await names.send(listing(API, item("spec", "export-api")));
    expect(options()).toEqual(["整批 export", "export-api"]);
    expect(inDialog().getByRole("status").textContent).toBe("還在讀 acme-web…");
    await app.expectAccessible();
    await names.send(listing(WEB, item("change", "bulk-export")));
    expect(options()).toEqual(["整批 export", "bulk-export", "export-api"]);
    expect(inDialog().getByRole("status").textContent).toBe("");
  });

  it("選到的那一項不會跳走，前面多了再多項也一樣", async () => {
    const { names } = await openWith([project("acme-web"), project("acme-api")]);
    await toggle();
    await type("export");
    await names.send(listing(API, item("spec", "export-api")));
    expect(chosen()).toBe("export-api");
    const specs = Array.from({ length: 7 }, (_, n) => item("spec", `export-${n}`));
    await names.send(listing(WEB, item("change", "bulk-export"), ...specs));
    expect(chosen()).toBe("export-api");
    await type("-api");
    expect(options()).toEqual(["export-api"]);
  });

  it("選到的那一項不見了：不改選別的，按 Enter 沒有作用；再按方向鍵時從原本的位置接著選", async () => {
    const all = ["t1", "t2", "t3", "t4"].map((address) => row({ address, name: { kind: "text", text: `工作 ${address}` } }));
    const { app } = await openWith([project("acme-web", all)]);
    await toggle();
    await userEvent.keyboard("{ArrowDown>2/}");
    expect(chosen()).toBe("工作 t3");
    const without = herdState({ projects: [project("acme-web", all.filter(({ address }) => address !== "t3"))] });
    for (const [arrow, next] of [["ArrowDown", "工作 t4"], ["ArrowUp", "工作 t2"]]) {
      await app.send(without);
      expect(options()).toEqual(["工作 t1", "工作 t2", "工作 t4"]);
      expect(inDialog().queryByRole("option", { selected: true })).toBeNull();
      expect(input().getAttribute("aria-activedescendant")).toBeNull();
      await app.expectAccessible();
      await key("Enter");
      expect(dialog()).toBeTruthy();
      await key(arrow);
      expect(chosen()).toBe(next);
      await app.send(herdState({ projects: [project("acme-web", all)] }));
      await key(arrow === "ArrowDown" ? "ArrowUp" : "ArrowDown");
      expect(chosen()).toBe("工作 t3");
    }
  });

  it("選到的是最後一項、它不見了：往下選到現在的最後一項；改了文字就重新選第一項", async () => {
    const { names } = await openSearch({ web: [item("change", "export-a"), item("change", "export-b"), item("change", "export-c")] });
    await type("export");
    await userEvent.keyboard("{ArrowDown>2/}");
    expect(chosen()).toBe("export-c");
    await names.send(listing(WEB, item("change", "export-a"), item("change", "export-b")));
    await key("ArrowDown");
    expect(chosen()).toBe("export-b");
    await names.send(listing(WEB, item("change", "export-a")));
    await type("-");
    expect(chosen()).toBe("export-a");
  });

  it("還在讀、已經讀到的裡面沒有符合的：不說沒有找到", async () => {
    const { names } = await openWith([project("acme-web"), project("acme-api")]);
    await toggle();
    await type("rate");
    await names.send(listing(WEB, item("change", "bulk-export")));
    expect(inDialog().queryByText("沒有找到「rate」")).toBeNull();
    await names.send(listing(API));
    expect(inDialog().getByText("沒有找到「rate」")).toBeTruthy();
  });

  it("讀不到的專案說明原因，其他的照常可以找", async () => {
    const { app, names } = await openWith([project("docs-site", [], { missing: true }), project("acme-web")]);
    await toggle();
    await names.send({ project: "/work/docs-site", entries: [], failed: "error.notFolder" }, listing(WEB, item("change", "bulk-export")));
    await type("bulk");
    expect(options()).toEqual(["bulk-export"]);
    expect(inDialog().getByRole("status").textContent).toBe("docs-site 讀不到：找不到這個資料夾");
    await app.expectAccessible();
  });

  it("整個讀不起來：說明沒讀到的專案與原因，再打開時重讀", async () => {
    const { names } = await openWith([project("acme-web"), project("acme-api")]);
    await toggle();
    await names.send(listing(WEB));
    await names.fail("engine stopped");
    expect(inDialog().getByRole("status").textContent).toBe("acme-api 讀不到：engine stopped");
    await toggle();
    await isClosed();
    await toggle();
    expect(names.runs).toHaveLength(2);
    expect(inDialog().getByRole("status").textContent).toBe("還在讀 acme-api…");
  });

  it("再打開時先用記住的，同時重讀；改了的跟著更新", async () => {
    const { names } = await openSearch({ web: [item("change", "bulk-export")] });
    await toggle();
    await isClosed();
    await toggle();
    expect(names.runs).toHaveLength(2);
    expect(input().value).toBe("");
    await type("export");
    expect(options()).toEqual(["bulk-export"]);
    expect(inDialog().getByRole("status").textContent).toBe("");
    await names.send(listing(WEB, item("change", "export-queue")));
    expect(options()).toEqual(["export-queue"]);
  });

  it("上一次還沒讀完又開關了好幾次：讀完之後只再讀一次", async () => {
    const { names } = await openWith([project("acme-web")]);
    for (let times = 0; times < 5; times++) await toggle();
    expect(names.runs).toHaveLength(1);
    await names.finish();
    expect(names.runs).toHaveLength(2);
  });

  it("開著時多了一個專案：把它也讀進來", async () => {
    const { app, names } = await openWith([project("acme-web")]);
    await toggle();
    await names.send(listing(WEB));
    await names.finish();
    await app.send(herdState({ projects: [project("acme-web"), project("acme-api")] }));
    expect(inDialog().getByRole("status").textContent).toBe("還在讀 acme-api…");
    expect(names.runs).toHaveLength(2);
  });
});

describe("打開選到的那一項", () => {
  const boards = (web: Board, api: Board = board()) => ({
    read_board: ({ project }: Record<string, unknown>) => (project === API ? api : web),
    ...reads(acme()),
  });
  const heading = (name: string) => main().findByRole("heading", { level: 1, name });
  const back = (to: string) => main().getByRole("button", { name: `返回${to}` });
  const page = () => within(main().getByRole("tablist", { name: "專案的頁面" })).getByRole("tab", { selected: true }).textContent;
  const current = () => document.querySelector("aside [aria-current]")?.textContent;
  /** 輸入 `text`，打開第一個結果。 */
  const openFirst = async (text: string) => {
    await type(text);
    await userEvent.keyboard("{Enter}");
    await isClosed();
  };

  it("agent：進入它的終端機，焦點在那裡", async () => {
    const { terminals } = await openSearch({}, {}, { api: [row({ address: "t19a" })] });
    await openFirst("t19a");
    await terminals.ready("t19a");
    await waitFor(() => expect(terminals.region("t19a").contains(document.activeElement)).toBe(true));
    expect(current()).toContain("t19a");
  });

  it("收起來的 agent 也找得到：選它就展開它上面的每一層", async () => {
    const web = [
      row({ address: "t1" }),
      row({ address: "t218", parent: "t1", depth: 1 }),
      row({ address: "t219", parent: "t218", depth: 2 }),
    ];
    const { names, terminals } = await openWith([project("acme-web", web)]);
    for (const address of ["t218", "t1"]) await userEvent.click(screen.getByRole("button", { name: `收起 ${address} 開的終端機` }));
    await toggle();
    await names.send(listing(WEB));
    await names.finish();
    await openFirst("t219");
    await terminals.ready("t219");
    expect(current()).toContain("t219");
    for (const address of ["t1", "t218"]) expect(screen.getByRole("button", { name: `收起 ${address} 開的終端機` })).toBeTruthy();
  });

  it("已經在看的那個 agent：關閉搜尋，焦點回到它的終端機", async () => {
    const { terminals } = await openCard();
    await toggle();
    await openFirst("t17p");
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
  });

  it("有 agent 在做的變更：進入在等使用者的那一個，看標籤也看 worktree", async () => {
    const rows = [
      row({ address: "t1", work: work({ change: "bulk-export" }) }),
      row({ address: "t2", state: "blocked", folder: COPY.path }),
    ];
    const { terminals } = await openSearch({ web: [item("change", "bulk-export", null, { worktree: COPY.path })] }, {}, { web: rows });
    await type("bulk");
    await userEvent.click(option("bulk-export"));
    await isClosed();
    await terminals.ready("t2");
    expect(current()).toContain("t2");
  });

  it("沒有 agent 在做的變更：整頁詳情，回去是那個專案的看板", async () => {
    const api = board([change("add-api-tokens")]);
    await openSearch({ api: [item("change", "add-api-tokens")] }, boards(board(), api));
    await openFirst("tokens");
    expect(await heading("add-api-tokens")).toBeTruthy();
    await userEvent.click(back("看板"));
    expect(page()).toBe("變更");
    expect(current()).toContain("acme-api");
  });

  it("討論：有 agent 在談時進入終端機，沒有時是整頁詳情", async () => {
    const web = board([], { discussions: { active: [talk("export-format")], archived: [] } });
    const entries = { web: [item("discussion", "export-format", "匯出的格式")] };
    const { app, terminals } = await openSearch(entries, boards(web));
    await openFirst("格式");
    expect(await heading("export-format")).toBeTruthy();
    expect(back("看板")).toBeTruthy();

    await app.send(herdState({ projects: [project("acme-web", [row({ work: work({ discussion: "export-format" }) })]), project("acme-api")] }));
    await toggle();
    await type("格式");
    await key("Enter");
    await terminals.ready("t17p");
    expect(current()).toContain("t17p");
  });

  it("別的專案的規格：主區換到那個專案，回去是它的規格清單", async () => {
    await openSearch({ api: [item("spec", "api-rate-limit")] }, boards(board()));
    await openFirst("rate");
    expect(await heading("api-rate-limit")).toBeTruthy();
    await userEvent.click(back("規格"));
    expect(page()).toBe("規格");
    expect(current()).toContain("acme-api");
    await waitFor(() => expect(document.querySelectorAll("[data-spec]")).toHaveLength(2));
  });

  it("手冊：打開那一頁；手冊已經開著時換過去", async () => {
    await openSearch({ web: [item("manual", "export", "匯出"), item("manual", "index", "手冊首頁")] }, boards(board()));
    await openFirst("匯出");
    expect(await main().findByText("按「匯出」下載。")).toBeTruthy();
    expect(page()).toBe("手冊");
    await toggle();
    await openFirst("首頁");
    expect(await main().findByText(/從這裡開始/)).toBeTruthy();
    // 之後仍然可以自己換頁。
    await userEvent.click(main().getByRole("button", { name: /^匯出/ }));
    expect(await main().findByText("按「匯出」下載。")).toBeTruthy();
  });

  it("已封存的變更：它的內容，回去是已封存", async () => {
    const archived = board([], { archivedChanges: [archivedItem("add-rate-limit")] });
    await openSearch({ web: [item("archived", "2026-12-20-add-rate-limit")] }, boards(archived));
    await openFirst("rate");
    expect(await main().findByText("有人一直重試。")).toBeTruthy();
    await userEvent.click(back("已封存"));
    expect(page()).toBe("已封存1");
  });

  it("剛被封存的變更：說明已經封存，並打得開封存的那一份", async () => {
    const archived = board([], { archivedChanges: [archivedItem("add-rate-limit")] });
    const { app } = await openSearch({ web: [item("change", "add-rate-limit")] }, boards(archived));
    await openFirst("rate");
    expect(await main().findByText("add-rate-limit 已經封存")).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(main().getByRole("button", { name: "打開已封存的那一份" }));
    expect(await main().findByText("有人一直重試。")).toBeTruthy();
  });

  it("名稱以前也封存過：打開的是最近的那一份", async () => {
    const earlier = archivedItem("add-rate-limit", { datedName: "2026-06-01-add-rate-limit", date: "2026-06-01" });
    const archived = board([], { archivedChanges: [earlier, archivedItem("add-rate-limit")] });
    const { app } = await openSearch({ web: [item("change", "add-rate-limit")] }, boards(archived));
    await openFirst("rate");
    await userEvent.click(await main().findByRole("button", { name: "打開已封存的那一份" }));
    expect(await main().findByText("有人一直重試。")).toBeTruthy();
    expect(app.calls("archived_document").filter(({ change }) => change !== "2026-12-20-add-rate-limit")).toEqual([]);
  });

  it("主區是剛剛還沒有 Speclink 的專案：重新確認之後打開那一份", async () => {
    let state: "none" | "ready" = "none";
    const web = board([change("bulk-export")]);
    const { names } = await openWith([project("acme-web")], { ...boards(web), project_speclink: () => speclinkStatus({ state }) });
    await openProject("acme-web");
    expect(await main().findByRole("tab", { name: /^Speclink/ })).toBeTruthy();
    state = "ready";
    await toggle();
    await names.send(listing(WEB, item("change", "bulk-export")));
    await openFirst("bulk");
    expect(await heading("bulk-export")).toBeTruthy();
  });

  it("hc 沒有連上：主區先說明連線的狀況，接回來之後是選到的那一份", async () => {
    const { app } = await openSearch({ web: [item("spec", "api-rate-limit")] }, boards(board()));
    await app.send(herdState({ connection: { state: "notRunning", version: null }, projects: [project("acme-web")] }));
    await openFirst("rate");
    expect(main().queryByRole("heading", { level: 1, name: "api-rate-limit" })).toBeNull();
    expect(await main().findByText("hc 沒在執行")).toBeTruthy();
    await app.send(herdState({ projects: [project("acme-web")] }));
    expect(await heading("api-rate-limit")).toBeTruthy();
  });

  it("剛被封存的討論也一樣；刪除的沒有那一份可以打開", async () => {
    const gone = board([], { discussions: { active: [], archived: [talk("export-format")] } });
    await openSearch({ web: [item("discussion", "export-format"), item("change", "bulk-export")] }, boards(gone));
    await openFirst("format");
    await userEvent.click(await main().findByRole("button", { name: "打開已封存的那一份" }));
    expect(await heading("export-format")).toBeTruthy();
    await toggle();
    await openFirst("bulk");
    expect(await main().findByText(/^找不到 bulk-export/)).toBeTruthy();
    expect(main().queryByRole("button", { name: "打開已封存的那一份" })).toBeNull();
  });

  it("從設定頁打開：離開設定", async () => {
    await openWith([project("acme-web", [row()])]);
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    await toggle();
    await openFirst("t17p");
    expect(current()).toContain("t17p");
    expect(screen.queryByRole("button", { name: "離開設定" })).toBeNull();
  });
});
