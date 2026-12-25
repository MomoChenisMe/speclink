// 終端機旁邊的「查規格和手冊」：搜尋、在右欄讀一份、一步一步回去，以及每個 agent 各記一份。
// 規格與手冊一欄版面自己的內容見 packages/ui 的 specDetailPage 與 manualPage 測試。
import { act, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { KNOWS_PASTE, main, pasted, received } from "./fakeTerminals";
import { board, row, select, work } from "./openApp";
import { beside, goTo, inSide, isOn, layOutSelection, NARROW, openBeside, showing, side, WIDE } from "./openBeside";
import { started } from "./openBoard";
import { acme, archivedItem, manualIndex, reads, specItem, type Library } from "./openLibrary";

const LOOKUP = "查規格和手冊";
const FILES = {
  "bulk-export/proposal.md": "## Why\n\n大量匯出會逾時。\n",
  "bulk-export/tasks.md": "## 1. 佇列\n\n- [ ] 1.1 建立佇列\n",
  "add-team-invites/tasks.md": "## 1. 邀請\n\n- [ ] 1.1 寄出邀請信\n",
};
const applying = (address: string, change: string, extra: Partial<Row> = {}) =>
  row({ address, work: work({ change, skill: "speclink-apply" }), ...extra });
const t17p = applying("t17p", "bulk-export", { state: "blocked", waiting: "question" });
const BOARD = board([started("bulk-export"), started("add-team-invites")], { archivedChanges: [archivedItem("add-rate-limit")] });

const open = async (library: Library = acme(), rows: Row[] = [t17p], commands = {}) => {
  const opened = await openBeside(rows, BOARD, FILES, { ...reads(library), ...commands });
  await showing("bulk-export");
  return { ...opened, library };
};
const button = () => inSide().getByRole("button", { name: LOOKUP });
const press = () => userEvent.click(button());
/** 打開「查規格和手冊」，等到兩份清單都讀到。 */
const lookUp = async () => {
  await press();
  expect(beside()).toBe(LOOKUP);
  await waitFor(() => expect(inSide().queryAllByText("讀取中…")).toEqual([]));
};
const search = () => inSide().getByRole<HTMLInputElement>("textbox", { name: "搜尋規格和手冊" });
const group = (name: string) => within(inSide().getByRole("region", { name }));
/** 一組裡的每一列；沒有這一組時是空的。 */
const listed = (name: string) => {
  const found = inSide().queryByRole("region", { name });
  return found ? within(found).queryAllByRole("button").map((one) => one.querySelector("[data-title-group]")?.textContent) : [];
};
const look = (name: string) => userEvent.click(inSide().getByRole("button", { name }));
const back = (to: string) => userEvent.click(inSide().getByRole("button", { name: `返回${to}` }));

afterEach(() => vi.unstubAllGlobals());

describe("在右欄查規格和手冊", () => {
  it("回答問題前查規格：終端機的內容與輸入到一半的文字不變，再按一次回到原本的文件", async () => {
    const { app, terminals } = await open();
    await terminals.print("t17p", "一分鐘最多幾次？\r\n> 每分鐘六");
    await goTo("提案");
    const [screen, proposal] = [terminals.region("t17p"), side()!];
    expect(button().getAttribute("aria-pressed")).toBe("false");

    await lookUp();
    expect(button().getAttribute("aria-pressed")).toBe("true");
    expect(document.activeElement).toBe(search());
    expect(listed("規格")).toEqual(["api-rate-limit", "export-csv"]);
    expect(listed("手冊")).toEqual(["手冊首頁", "匯出"]);
    expect(inSide().getByText("export-csv 的說明")).toBeTruthy();
    // 同樣是貼齊的面板；下面不是文件清單，標題列有底線。
    expect(side()!.className).not.toMatch(/rounded|shadow/);
    expect(side()!.firstElementChild!.classList).toContain("border-b");
    await app.expectAccessible();

    await userEvent.type(search(), "rate");
    expect([listed("規格"), listed("手冊")]).toEqual([["api-rate-limit"], []]);
    await look("api-rate-limit");
    expect(await inSide().findByText("第 61 次")).toBeTruthy();
    expect(inSide().getByRole("heading", { name: "api-rate-limit" })).toBeTruthy();
    await app.expectAccessible();

    await press();
    expect(side()).toBe(proposal);
    expect(isOn("提案")).toBe(true);
    expect(document.activeElement).toBe(button());
    expect(terminals.region("t17p")).toBe(screen);
    expect(terminals.text("t17p")).toBe("一分鐘最多幾次？\n> 每分鐘六");
    expect([terminals.opened.length, app.calls("terminal_close").length]).toEqual([1, 0]);
  });

  it("旁邊是看板清單：再按一次回到清單，停在原本的捲動位置", async () => {
    await openBeside([row({ address: "t21c", state: "idle" })], BOARD, FILES, reads(acme()));
    await showing("看板");
    const list = side()!.querySelector<HTMLElement>("[data-side-board]")!;
    list.scrollTop = 80;
    await lookUp();
    await look("api-rate-limit");
    await press();
    expect([beside(), side()!.contains(list), list.scrollTop]).toEqual(["看板", true, 80]);
  });

  it("沒有打開時不讀規格與手冊", async () => {
    const { app } = await open();
    expect([app.calls("list_specs"), app.calls("list_manual_pages")]).toEqual([[], []]);
  });

  it.each([
    ["手冊的標題", "首頁", [[], ["手冊首頁"]]],
    ["手冊的關鍵字", "CSV", [["export-csv"], ["匯出"]]],
    ["手冊的分區", "日常操作", [[], ["手冊首頁", "匯出"]]],
    ["規格的說明", "limit 的說明", [["api-rate-limit"], []]],
  ])("也找得到%s", async (_, text, expected) => {
    await open();
    await lookUp();
    await userEvent.type(search(), text);
    expect([listed("規格"), listed("手冊")]).toEqual(expected);
  });

  it("還沒寫說明的規格：和規格頁一樣寫「Purpose 待補」，不露出佔位的文字", async () => {
    const library = acme();
    library.specs[1] = specItem("export-csv", { purposeTbd: true, purposeExcerpt: "TBD - created by archiving change add-export" });
    await open(library);
    await lookUp();
    expect(inSide().getByText("Purpose 待補")).toBeTruthy();
    expect(inSide().queryByText(/^TBD/)).toBeNull();
    await userEvent.type(search(), "archiving");
    expect(listed("規格")).toEqual([]);
    await userEvent.clear(search());
    await userEvent.type(search(), "待補");
    expect(listed("規格")).toEqual(["export-csv"]);
  });

  it("右欄收掉再出現時，不搶走終端機的焦點", async () => {
    const { terminals, resize } = await open();
    await lookUp();
    await act(async () => terminals.termOf("t17p").focus());
    const typing = document.activeElement;
    expect(terminals.region("t17p").contains(typing)).toBe(true);
    await resize(NARROW);
    expect(side()).toBeNull();
    await resize(WIDE);
    await showing(LOOKUP);
    expect(document.activeElement).toBe(typing);
  });

  it("找不到：說明沒有符合的，可以清掉文字", async () => {
    const { app } = await open();
    await lookUp();
    await userEvent.type(search(), "付款");
    expect(inSide().getByText("沒有符合「付款」的規格或手冊")).toBeTruthy();
    await app.expectAccessible();
    await userEvent.click(inSide().getByRole("button", { name: "清掉文字" }));
    expect(search().value).toBe("");
    expect(document.activeElement).toBe(search());
    expect(listed("規格")).toHaveLength(2);
  });

  it("從手冊的出處看規格，一次回一步；清單的搜尋與捲動位置都還在", async () => {
    await open();
    await lookUp();
    await userEvent.type(search(), "匯出");
    const list = search().closest<HTMLElement>("[data-lookup-list]")!;
    list.scrollTop = 30;
    await look("匯出");
    expect(await inSide().findByText("按「匯出」下載。")).toBeTruthy();
    await look("api-rate-limit");
    expect(await inSide().findByText("第 61 次")).toBeTruthy();
    await back(" 匯出");
    expect(await inSide().findByText("按「匯出」下載。")).toBeTruthy();
    await back("清單");
    expect(search().closest("[data-lookup-list]")).toBe(list);
    expect([search().value, list.scrollTop]).toEqual(["匯出", 30]);
  });

  it("手冊裡的跨頁連結在右欄換過去，也回得來", async () => {
    await open();
    await lookUp();
    await look("手冊首頁");
    await userEvent.click(await inSide().findByText("匯出", { selector: "a" }));
    expect(await inSide().findByText("按「匯出」下載。")).toBeTruthy();
    await back(" 手冊首頁");
    expect(await inSide().findByText(/從這裡開始/)).toBeTruthy();
  });

  it("改過規格的已封存變更以整頁打開，回到終端機時右欄仍是那份規格", async () => {
    await open();
    await lookUp();
    await look("api-rate-limit");
    await userEvent.click(await inSide().findByRole("tab", { name: /^溯源/ }));
    await look("add-rate-limit");
    expect(await main().findByText("有人一直重試。")).toBeTruthy();
    expect(side()).toBeNull();
    await userEvent.click(main().getByRole("button", { name: "終端機" }));
    await showing(LOOKUP);
    expect(await inSide().findByText("第 61 次")).toBeTruthy();
  });

  it("每個 agent 各記自己查到哪裡", async () => {
    const { terminals } = await open(undefined, [t17p, applying("t18k", "add-team-invites", { created: 2 })]);
    await lookUp();
    await userEvent.type(search(), "rate");
    await look("api-rate-limit");
    await inSide().findByText("第 61 次");
    await select("t18k");
    await terminals.ready("t18k");
    await showing("add-team-invites");
    await lookUp();
    expect(search().value).toBe("");
    await userEvent.type(search(), "csv");

    await select("t17p");
    expect(await inSide().findByText("第 61 次")).toBeTruthy();
    await back("清單");
    expect(search().value).toBe("rate");
    await select("t18k");
    await waitFor(() => expect(search().value).toBe("csv"));
  });

  it("檔案改變時，清單與正在看的那一份都換成新的", async () => {
    const { library, change } = await open();
    await lookUp();
    await look("匯出");
    await inSide().findByText("按「匯出」下載。");
    library.files["manual/export"] = "# 匯出\n\n改按「下載」。\n";
    library.specs = library.specs.slice(1);
    await change({});
    expect(await inSide().findByText("改按「下載」。")).toBeTruthy();
    await back("清單");
    await waitFor(() => expect(listed("規格")).toEqual(["export-csv"]));
  });

  it("正在看的那一頁手冊不在了：說明找不到，不換成別的頁；可以回到清單", async () => {
    const { app, library, change } = await open();
    await lookUp();
    await look("匯出");
    await inSide().findByText("按「匯出」下載。");
    library.manual = manualIndex(library.manual.pages[0]);
    await change({});
    expect(await inSide().findByText("找不到這一頁手冊")).toBeTruthy();
    expect(inSide().queryByText(/從這裡開始/)).toBeNull();
    await app.expectAccessible();
    await back("清單");
    expect(listed("手冊")).toEqual(["手冊首頁"]);
  });

  it("規格的清單讀不到：說明原因，可以再試一次；手冊照常", async () => {
    const library = acme();
    library.problems.specs = "Permission denied (os error 13)";
    const { app } = await open(library);
    await lookUp();
    const problem = within(await inSide().findByRole("alert"));
    expect(problem.getByText("Permission denied (os error 13)")).toBeTruthy();
    expect(listed("手冊")).toHaveLength(2);
    await app.expectAccessible();
    library.problems = {};
    await userEvent.click(problem.getByRole("button", { name: "再試一次" }));
    await waitFor(() => expect(listed("規格")).toHaveLength(2));
    expect(inSide().queryByRole("alert")).toBeNull();
  });
});

describe("請 agent 寫手冊", () => {
  it("過期的一頁在右欄也可以重生，終端機仍然是原本的", async () => {
    const library = acme();
    library.manual.pages[1].stale = true;
    const { app, terminals } = await open(library, undefined, { start_agent: () => "t30" });
    await lookUp();
    await look("匯出");
    await userEvent.click(await inSide().findByRole("button", { name: /請 agent 重生這一頁$/ }));
    expect(await inSide().findByText("t30 正在重生這一頁")).toBeTruthy();
    expect(app.calls("start_agent")).toEqual([{ start: expect.objectContaining({ prompt: "/speclink-manual 只重生 export.md 這一頁，其他頁都不要改，包括 index.md 與 about.md" }) }]);
    expect(terminals.opened).toHaveLength(1);
  });

  it("沒有手冊：規格照常可查，並可以請 agent 產生", async () => {
    const library = acme();
    library.manual = manualIndex();
    const { app } = await open(library);
    await lookUp();
    expect(listed("規格")).toHaveLength(2);
    expect(group("手冊").getByText("尚無手冊")).toBeTruthy();
    expect(group("手冊").getByRole("button", { name: /請 agent 產生手冊$/ })).toBeTruthy();
    await app.expectAccessible();
  });
});

describe("把其中一段交給 agent", () => {
  const document_location = ({ document }: Record<string, unknown>) => {
    const { kind, name } = document as { kind: string; name: string };
    const relative = kind === "spec" ? `speclink/specs/${name}/spec.md` : `speclink/manual/${name}.md`;
    return { path: `/work/acme-web/${relative}`, relative };
  };
  /** 選取寫著 `text` 的那一段，按「交給 agent」；回傳終端機收到的。 */
  const give = async ({ app }: Awaited<ReturnType<typeof open>>, text: string) => {
    const found = await inSide().findByText(text);
    document.getSelection()!.selectAllChildren(found);
    await userEvent.click(await inSide().findByRole("button", { name: "交給 agent" }));
    await waitFor(() => expect(received(app)).not.toBe(""));
    return received(app);
  };
  let layout: ReturnType<typeof layOutSelection> | null = null;
  const ready = async () => {
    layout = layOutSelection();
    const opened = await open(undefined, [{ ...t17p, state: "idle", waiting: null }], { document_location });
    await opened.terminals.print("t17p", KNOWS_PASTE);
    await lookUp();
    return opened;
  };
  afterEach(() => layout?.restore());

  it("規格：出處是那份規格的檔案", async () => {
    const opened = await ready();
    await look("api-rate-limit");
    expect(await give(opened, "api-rate-limit 的內文")).toBe(
      pasted("speclink/specs/api-rate-limit/spec.md「Purpose」\n> api-rate-limit 的內文\n\n"),
    );
    expect(opened.app.calls("send_work")).toEqual([]);
  });

  it("手冊：出處是那一頁的檔案", async () => {
    const opened = await ready();
    await look("匯出");
    expect(await give(opened, "按「匯出」下載。")).toBe(pasted("speclink/manual/export.md「匯出」\n> 按「匯出」下載。\n\n"));
  });

  it("規格的溯源不在任何檔案裡：出處只寫規格的名稱", async () => {
    const opened = await ready();
    await look("api-rate-limit");
    await userEvent.click(await inSide().findByRole("tab", { name: /^溯源/ }));
    expect(await give(opened, "2026-12-20")).toBe(pasted("api-rate-limit「溯源」\n> 2026-12-20\n\n"));
  });
});
