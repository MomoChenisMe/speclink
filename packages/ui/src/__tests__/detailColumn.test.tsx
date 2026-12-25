// 一欄版面（add-herd-side-detail design D1；spec herd-side-detail「一欄的排法」）：內容與整頁相同，只換排法。
import { describe, it, expect, vi } from "vitest";
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState, type ReactNode } from "react";

import type { ChangeItem, DiscussionItem } from "../adapter";
import { ChangeDetailPage, type ChangeDetailPageProps } from "../components/ChangeDetailPage";
import { DiscussionDetailPage, type DiscussionDetailPageProps } from "../components/DiscussionDetailPage";
import { I18nProvider } from "../i18n";

const wrapper = ({ children }: { children: ReactNode }) => <I18nProvider locale="zh-TW">{children}</I18nProvider>;

const DOCS: Record<string, string> = {
  "proposal.md": "## Why\n\n每次只能匯出一筆\n\n## What Changes\n\n- 可以一次匯出多筆\n",
  "design.md": "## Context\n\n匯出的背景\n\n## Decisions\n\n### D1：分批\n\n一批五十筆\n",
  "tasks.md":
    "## 1. 資料\n\n- [x] 1.1 建立資料表\n\n## 2. 匯出\n\n- [ ] 2.1 分批匯出。驗證：測試通過\n- [ ] [M] 2.2 實際匯出一次\n",
  "specs/export/spec.md": "## ADDED Requirements\n\n### Requirement: 批次匯出\n系統 SHALL 一次匯出多筆。\n",
};

const change: ChangeItem = { name: "bulk-export", status: "in-progress", totalTasks: 3, completedTasks: 1 };

function changePage(over: Partial<ChangeDetailPageProps> = {}) {
  return (
    <ChangeDetailPage
      change={change}
      loadDocument={async (_change, artifact) => DOCS[artifact] ?? null}
      loadCapabilities={async () => ["export"]}
      loadMeta={async () => ({ created: "2026-12-01", createdBy: "Mia <mia@example.com>" })}
      onRunVerb={vi.fn()}
      onDelete={vi.fn()}
      onRevert={vi.fn()}
      onToggleTask={async () => {}}
      onMoveTask={async () => {}}
      onSetAllTasks={async () => {}}
      {...over}
    />
  );
}

/** 畫出來，並等文件都讀完。 */
async function open(ui: ReactNode) {
  const view = render(<>{ui}</>, { wrapper });
  await act(async () => {});
  return view;
}

const tab = (name: RegExp) => screen.getByRole("tab", { name });
const pick = async (name: RegExp) => {
  fireEvent.mouseDown(tab(name), { button: 0 });
  await act(async () => {});
};
const body = (root: HTMLElement) => root.querySelector("[data-doc-body]") as HTMLElement;
/** 比對前拿掉每次畫都不同的：Radix 換一組 id，剛掛載的內容停用動畫，下一個影格才恢復。 */
const comparable = (html: string) =>
  html.replace(/ (id|for|aria-controls|aria-labelledby|aria-describedby)="[^"]*"/g, "").replace(/ style="(animation-duration: 0s;)?"/g, "");
/** 目前顯示的那一份內容。 */
const shown = (root: HTMLElement) =>
  comparable(body(root).querySelector('[role="tabpanel"][data-state="active"]')!.innerHTML);

async function moreMenu() {
  await userEvent.setup({ pointerEventsCheck: 0 }).click(screen.getByRole("button", { name: "更多動作" }));
  return screen.findByRole("menu");
}

describe("變更的一欄版面", () => {
  it("文件清單橫排在最上面，沒有排程；身分區、狀態、本頁目錄、出處與外框都不畫", async () => {
    const { container } = await open(changePage({ layout: "column" }));
    const list = screen.getByRole("tablist", { name: "文件" });
    expect(list.getAttribute("aria-orientation")).toBe("horizontal");
    expect(within(list).getAllByRole("tab").map((one) => one.textContent!.trim())).toEqual(["提案", "設計", "任務1/3", "規格+1"]);
    const reading = container.querySelector("[data-detail-reading]")!;
    expect(list.compareDocumentPosition(reading) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    for (const mark of ["detail-tree", "detail-identity", "status-card", "detail-toc", "doc-provenance"]) {
      expect(container.querySelector(`[data-${mark}]`), mark).toBeNull();
    }
    expect(screen.queryByText("Mia")).toBeNull();
    expect(body(container).closest(".border.rounded-2xl")).toBeNull();
  });

  it("清單放不下時可以橫向捲動，每一份不縮小", async () => {
    await open(changePage({ layout: "column" }));
    const list = screen.getByRole("tablist", { name: "文件" });
    expect(list.parentElement!.className).toContain("overflow-x-auto");
    expect(tab(/提案/).className).toContain("shrink-0");
  });

  it("數字磚只有任務有", async () => {
    const { container } = await open(changePage({ layout: "column" }));
    const tiles = () => container.querySelector("[data-doc-tiles]");
    expect(tiles()).toBeNull();
    await pick(/設計/);
    expect(tiles()).toBeNull();
    await pick(/規格/);
    expect(tiles()).toBeNull();
    await pick(/任務/);
    expect(tiles()!.textContent).toContain("已完成");
  });

  it("「全部已完成」與「重置任務」在「⋯」，不在清單上面；分析、退回與刪除也在裡面", async () => {
    const onSetAllTasks = vi.fn(async () => {});
    const onRunVerb = vi.fn();
    const { container } = await open(changePage({ layout: "column", onSetAllTasks, onRunVerb }));
    await pick(/任務/);
    expect(within(body(container)).queryByRole("button", { name: /全部已完成|重置任務/ })).toBeNull();
    expect(screen.getAllByRole("button", { name: "更多動作" })).toHaveLength(1);
    expect(screen.queryByRole("button", { name: /分析|退回提案中/ })).toBeNull();
    let menu = await moreMenu();
    expect(within(menu).getAllByRole("menuitem").map((one) => one.querySelector("[data-menu-label]")!.textContent)).toEqual([
      "分析",
      "退回提案中",
      "全部已完成",
      "重置任務",
      "封存",
      "刪除",
    ]);
    fireEvent.click(within(menu).getByRole("menuitem", { name: "全部已完成" }));
    await waitFor(() => expect(onSetAllTasks).toHaveBeenCalledWith("bulk-export", true));
    menu = await moreMenu();
    fireEvent.click(within(menu).getByRole("menuitem", { name: "重置任務" }));
    await waitFor(() => expect(onSetAllTasks).toHaveBeenLastCalledWith("bulk-export", false));
    menu = await moreMenu();
    fireEvent.click(within(menu).getByRole("menuitem", { name: "分析" }));
    expect(onRunVerb).toHaveBeenCalledWith("analyze", "bulk-export");
  });

  it("認領只有整頁有", async () => {
    await open(changePage({ layout: "column", onClaim: vi.fn() }));
    expect(within(await moreMenu()).queryByRole("menuitem", { name: "認領" })).toBeNull();
  });

  it("文件清單的寬度改變時，正在看的那一份仍然看得到", async () => {
    // 勾選框也會量自己的大小，所以記下每個在看哪一個元素。
    const watching = new Map<Element, () => void>();
    vi.stubGlobal(
      "ResizeObserver",
      class {
        constructor(private done: () => void) {}
        observe(one: Element) {
          watching.set(one, this.done);
        }
        unobserve() {}
        disconnect() {}
      },
    );
    await open(changePage({ layout: "column", tab: "specs" }));
    const seen = vi.spyOn(Element.prototype, "scrollIntoView");
    const list = screen.getByRole("tablist", { name: "文件" });
    // 清單不能被壓窄：放不下之後，再多出來的寬度才看得出來。
    expect(list.classList).toContain("shrink-0");
    watching.get(list)!();
    expect(seen.mock.contexts).toEqual([tab(/規格/)]);
    seen.mockRestore();
    vi.unstubAllGlobals();
  });

  it("提案、設計與規格的內容和整頁一樣，標題也一樣大", async () => {
    const seen: Record<string, string[]> = {};
    for (const layout of ["page", "column"] as const) {
      const view = await open(changePage({ layout }));
      seen[layout] = [];
      for (const name of [/提案/, /設計/, /規格/]) {
        await pick(name);
        const title = view.container.querySelector("[data-doc-header] h2")!;
        seen[layout].push(shown(view.container), title.className, title.textContent!);
      }
      view.unmount();
    }
    expect(seen.column).toEqual(seen.page);
  });

  it("手動任務的提示等程式任務都完成才出現，「手動」的標籤一直在", async () => {
    const { container, unmount } = await open(changePage({ layout: "column", tab: "tasks" }));
    expect(container.querySelector("[data-doc-callout]")).toBeNull();
    expect(within(body(container)).getByLabelText("手動")).toBeTruthy();
    unmount();
    const finished = async (_change: string, artifact: string) => DOCS[artifact].replace("[ ] 2.1", "[x] 2.1");
    const after = await open(changePage({ layout: "column", tab: "tasks", loadDocument: finished }));
    expect(after.container.querySelector("[data-doc-callout]")!.textContent).toContain("1 個手動任務");
  });

  it("沒有給 layout 時和整頁相同，手動任務的提示照舊", async () => {
    const pages: string[] = [];
    for (const over of [{}, { layout: "page" as const }]) {
      const view = await open(changePage(over));
      await pick(/任務/);
      expect(screen.getByRole("tablist", { name: "文件" }).getAttribute("aria-orientation")).toBe("vertical");
      expect(view.container.querySelector("[data-doc-callout]")!.textContent).toContain("1 個手動任務");
      pages.push(comparable(view.container.innerHTML));
      view.unmount();
    }
    expect(pages[1]).toBe(pages[0]);
  });
});

describe("變更目前的文件由外面指定", () => {
  it("顯示指定的那一份；使用者換文件時通知外面，外面沒有換就不動", async () => {
    const onTabChange = vi.fn();
    await open(changePage({ layout: "column", tab: "specs", onTabChange }));
    expect(tab(/規格/).getAttribute("aria-selected")).toBe("true");
    await pick(/設計/);
    expect(onTabChange).toHaveBeenCalledWith("design");
    expect(tab(/規格/).getAttribute("aria-selected")).toBe("true");
  });

  it("換到別的變更時維持外面指定的那一份，不通知外面", async () => {
    const onTabChange = vi.fn();
    const props = { layout: "column", tab: "design", onTabChange } as const;
    const view = await open(changePage(props));
    view.rerender(changePage({ ...props, change: { ...change, name: "add-team-invites" } }));
    await act(async () => {});
    expect(tab(/設計/).getAttribute("aria-selected")).toBe("true");
    expect(onTabChange).not.toHaveBeenCalled();
  });

  it("整頁也可以指定，並和右欄用同一個值", async () => {
    function Both() {
      const [doc, setDoc] = useState("specs");
      const [layout, setLayout] = useState<"page" | "column">("column");
      return (
        <>
          <button onClick={() => setLayout("page")}>放大</button>
          <button onClick={() => setLayout("column")}>縮回</button>
          {changePage({ layout, tab: doc, onTabChange: setDoc })}
        </>
      );
    }
    await open(<Both />);
    fireEvent.click(screen.getByText("放大"));
    await act(async () => {});
    expect(tab(/規格/).getAttribute("aria-selected")).toBe("true");
    // 排程只有整頁才有：縮回右欄時改看任務。
    await pick(/排程/);
    fireEvent.click(screen.getByText("縮回"));
    await act(async () => {});
    expect(tab(/任務/).getAttribute("aria-selected")).toBe("true");
  });

  it("都讀完時通知外面一次，讀不到也算", async () => {
    const onLoaded = vi.fn();
    const loadDocument = async (_change: string, artifact: string) => {
      if (artifact === "design.md") throw new Error("讀不到");
      return DOCS[artifact];
    };
    await open(changePage({ layout: "column", loadDocument, onLoaded }));
    expect(onLoaded).toHaveBeenCalledTimes(1);
  });
});

const RECORD = [
  "# 批次匯出",
  "",
  "## Context",
  "",
  "使用者一次只能匯出一筆",
  "",
  "## Rounds",
  "",
  "### Round 1 — interview (2026-12-01)",
  "",
  "- **Focus**: 一批多少",
  "",
  "### Round 2 — interview (2026-12-02)",
  "",
  "- **Focus**: 失敗怎麼辦",
  "",
  "## Conclusion",
  "",
].join("\n");
const CONCLUDED = `${RECORD}\n- **Decision**: 一批五十筆\n`;

const talk: DiscussionItem = {
  slug: "bulk-export-plan",
  topic: "批次匯出要怎麼做",
  status: "open",
  rounds: 2,
  created: "2026-12-01",
  promotedTo: [],
};

const talkPage = (record: string | null, over: Partial<DiscussionDetailPageProps> = {}) => (
  <DiscussionDetailPage
    discussion={talk}
    loadDocument={async () => (record === null ? null : { content: record, cuts: [] })}
    changes={[]}
    archivedChanges={[]}
    {...over}
  />
);

describe("討論的一欄版面", () => {
  it("四份文件橫排；過程最新的一輪在前面", async () => {
    const { container } = await open(talkPage(RECORD, { layout: "column", tab: "rounds" }));
    const list = screen.getByRole("tablist", { name: "文件" });
    expect(list.getAttribute("aria-orientation")).toBe("horizontal");
    expect(within(list).getAllByRole("tab").map((one) => one.textContent!.trim())).toEqual(["結論", "過程2", "背景", "變更0"]);
    expect(tab(/過程/).getAttribute("aria-selected")).toBe("true");
    expect([...container.querySelectorAll("[data-round]")].map((one) => one.getAttribute("data-round"))).toEqual(["2", "1"]);
    for (const mark of ["detail-tree", "detail-identity", "status-card", "detail-toc", "doc-provenance", "doc-tiles"]) {
      expect(container.querySelector(`[data-${mark}]`), mark).toBeNull();
    }
  });

  it("各份內容和整頁一樣", async () => {
    const seen: Record<string, string[]> = {};
    for (const layout of ["page", "column"] as const) {
      const view = await open(talkPage(CONCLUDED, { layout }));
      seen[layout] = [];
      for (const name of [/結論/, /過程/, /背景/, /變更/]) {
        await pick(name);
        // 過程的卡頭在一欄時多換一行，只比文字。
        const isRounds = view.container.querySelector("[data-round]") !== null;
        seen[layout].push(isRounds ? body(view.container).textContent! : shown(view.container));
      }
      view.unmount();
    }
    expect(seen.column).toEqual(seen.page);
  });

  it("過程每一輪的焦點自己一行；整頁和以前一樣在同一行", async () => {
    for (const [layout, wraps] of [["column", true], ["page", false]] as const) {
      const { container, unmount } = await open(talkPage(RECORD, { layout, tab: "rounds" }));
      const focus = container.querySelector("[data-round-focus]")!;
      expect(focus.className.includes("basis-full"), layout).toBe(wraps);
      expect(focus.closest("button")!.className.includes("flex-wrap"), layout).toBe(wraps);
      unmount();
    }
  });

  it("第一次讀完時通知外面，讀不到也算；重讀後不再通知", async () => {
    const onLoaded = vi.fn();
    const view = await open(talkPage(RECORD, { layout: "column", onLoaded, refreshGen: 0 }));
    expect(onLoaded).toHaveBeenCalledTimes(1);
    view.rerender(talkPage(CONCLUDED, { layout: "column", onLoaded, refreshGen: 1 }));
    await act(async () => {});
    expect(tab(/結論/).getAttribute("aria-selected")).toBe("true");
    expect(onLoaded).toHaveBeenCalledTimes(1);
    view.unmount();
    await open(talkPage(RECORD, { onLoaded, loadDocument: () => Promise.reject(new Error("讀不到")) }));
    expect(onLoaded).toHaveBeenCalledTimes(2);
  });

  it("還沒讀完就離開：不再通知外面", async () => {
    let answer = (_: null) => {};
    const onLoaded = vi.fn();
    const view = await open(talkPage(RECORD, { layout: "column", onLoaded, loadDocument: () => new Promise((done) => (answer = done)) }));
    view.unmount();
    await act(async () => answer(null));
    expect(onLoaded).not.toHaveBeenCalled();
  });

  it("目前的文件可以由外面指定；換文件時通知外面", async () => {
    const onTabChange = vi.fn();
    await open(talkPage(CONCLUDED, { layout: "column", tab: "context", onTabChange }));
    expect(tab(/背景/).getAttribute("aria-selected")).toBe("true");
    await pick(/結論/);
    expect(onTabChange).toHaveBeenCalledWith("conclusion");
    expect(tab(/背景/).getAttribute("aria-selected")).toBe("true");
  });

});

describe("一欄的任務", () => {
  const working = "## 1. 資料\n\n- [x] 1.1 建立資料表\n\n## 2. 匯出\n\n- [ ] [M] 2.1 先建帳號\n- [ ] 2.2 分批匯出\n- [ ] 2.3 下載\n";
  const read = (tasks: string) => async (_change: string, artifact: string) => (artifact === "tasks.md" ? tasks : DOCS[artifact]);
  const props = { layout: "column", tab: "tasks", loadDocument: read(working) } as const;

  it("做完的群組收成一行；打開後看別份再回來仍開著", async () => {
    function Column() {
      const [doc, setDoc] = useState("tasks");
      return changePage({ ...props, tab: doc, onTabChange: setDoc });
    }
    await open(<Column />);
    fireEvent.click(screen.getByRole("button", { name: /資料/ }));
    await pick(/設計/);
    expect(screen.queryByRole("checkbox")).toBeNull();
    await pick(/任務/);
    expect(screen.getByRole("checkbox", { name: "任務 1" })).toBeTruthy();
  });

  it("標出正在做的那一項：第一個還沒完成的程式任務", async () => {
    const { container, rerender } = await open(changePage({ ...props, working: "t17p 正在做" }));
    const marked = container.querySelectorAll("[data-task-working]");
    expect(marked).toHaveLength(1);
    expect(marked[0].closest("label")!.textContent).toContain("分批匯出");
    rerender(changePage({ ...props, working: undefined }));
    expect(container.querySelector("[data-task-working]")).toBeNull();
  });

  it("程式任務都做完時沒有標記", async () => {
    const finished = working.replace(/\[ \] 2\./g, "[x] 2.");
    const { container } = await open(changePage({ ...props, loadDocument: read(finished), working: "t17p 正在做" }));
    expect(container.querySelector("[data-task-working]")).toBeNull();
  });

  it("整頁的任務照舊展開", async () => {
    await open(changePage({ ...props, layout: "page" }));
    expect(screen.getByText("建立資料表")).toBeTruthy();
  });
});
