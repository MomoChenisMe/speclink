import { describe, it, expect, vi, afterEach } from "vitest";
import { act, render as rtlRender, screen, fireEvent, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactElement, ReactNode } from "react";

import { I18nProvider, MESSAGES } from "../i18n";

// 既有中文斷言包 I18nProvider locale zh-TW 後照舊斷言（i18n 抽 key 的回歸保護）。
const zhWrapper = ({ children }: { children: ReactNode }) => (
  <I18nProvider locale="zh-TW">{children}</I18nProvider>
);
function render(ui: ReactElement) {
  return rtlRender(ui, { wrapper: zhWrapper });
}

import { KanbanBoard } from "../components/KanbanBoard";
import { DiscussionCard, DiscussionColumn, discussionChipStage } from "../components/DiscussionColumn";
import { DISCUSSION_TONE } from "../stage";
import type { ChangeItem, ArchivedItem, DiscussionItem, DiscussionLists } from "../adapter";

afterEach(() => {
  vi.useRealTimers();
});

// spec 需求「討論於看板第 0 欄兩級呈現」的 jsdom 可驗部分。

const openD: DiscussionItem = {
  slug: "open-topic",
  topic: "Open topic",
  status: "open",
  rounds: 3,
  created: "2026-07-01",
  createdBy: "Momo Chen <momo@example.com>",
  promotedTo: [],
};
const concludedD: DiscussionItem = {
  slug: "settled",
  topic: "Settled topic",
  status: "concluded",
  rounds: 5,
  created: "2026-07-02",
  promotedTo: [],
};
const promotedD: DiscussionItem = {
  slug: "fanout",
  topic: "Fanout topic",
  status: "promoted",
  rounds: 4,
  created: "2026-07-03",
  promotedTo: ["cut-a", "cut-b", "cut-gone"],
};

// spec Example「chip 階段派生矩陣」的 active 清單值。
const chipChanges: ChangeItem[] = [
  { name: "cut-a", status: "in-progress", totalTasks: 24, completedTasks: 0 },
  { name: "cut-b", status: "in-progress", totalTasks: 24, completedTasks: 13, startedAt: "2026-07-05" },
  { name: "cut-ready", status: "done", totalTasks: 24, completedTasks: 24 },
];
const chipArchived: ArchivedItem[] = [
  { datedName: "2026-07-05-cut-arch", date: "2026-07-05", name: "cut-arch" },
];

function column(id: string): HTMLElement | null {
  return document.querySelector(`[data-column="${id}"]`);
}

describe("DiscussionColumn 拖排（design D6）", () => {
  it("sortable 開啟時全卡掛 sortable 與拖曳標籤；promoted 收合列不可拖", () => {
    render(
      <DiscussionColumn
        discussions={[openD, concludedD, promotedD]}
        changes={chipChanges}
        archived={chipArchived}
        sortable
      />,
    );
    const openCard = screen
      .getByText("Open topic")
      .closest('[aria-roledescription="sortable"]') as HTMLElement;
    expect(openCard).toBeTruthy();
    expect(openCard.getAttribute("aria-label")).toContain("Open topic");
    // D3：promoted 收於欄底收合列，展開後衍生樹細列不參與拖排。
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    expect(
      screen.getByText("Fanout topic").closest('[aria-roledescription="sortable"]'),
    ).toBeNull();
  });

  it("未開 sortable 時卡片不掛 sortable（既有獨立渲染不受影響）", () => {
    render(<DiscussionColumn discussions={[openD]} changes={[]} archived={[]} />);
    expect(
      screen.getByText("Open topic").closest('[aria-roledescription="sortable"]'),
    ).toBeNull();
  });
});

describe("DiscussionColumn（兩級呈現）", () => {
  it("open 全卡以 slug 為題、topic 為描述、顯示建立者、帶複製鈕、無動詞按鈕", () => {
    render(
      <DiscussionColumn discussions={[openD]} changes={[]} archived={[]} />,
    );
    const card = screen.getByText("open-topic").closest("[data-discussion]") as HTMLElement;
    expect(card).toBeTruthy();
    // D1：slug 為標題、topic 降為卡身描述。
    expect(within(card).getByText("open-topic")).toBeTruthy();
    expect(within(card).getByText("Open topic")).toBeTruthy();
    // 建立者僅圓點（anatomy：全名進 tooltip、卡面不直出）與輪數。
    expect(within(card).getByLabelText("Momo Chen <momo@example.com>")).toBeTruthy();
    expect(within(card).queryByText("Momo Chen <momo@example.com>")).toBeNull();
    expect(within(card).getByText(/3 輪/)).toBeTruthy();
    // 有複製 slug 鈕，但無動詞（封存／轉為變更）按鈕。
    expect(within(card).getByRole("button", { name: /複製/ })).toBeTruthy();
    expect(within(card).queryByRole("button", { name: /封存/ })).toBeNull();
    expect(within(card).queryByRole("button", { name: /轉為變更/ })).toBeNull();
  });

  it("識別列與 meta 列（看板卡片統一解剖學）：複製鈕行內尾隨、圓點 hover 全名、輪數與建立時間並排", () => {
    render(<DiscussionColumn discussions={[openD]} changes={[]} archived={[]} />);
    const card = screen.getByText("open-topic").closest("[data-discussion]") as HTMLElement;
    // 行內尾隨（釘住 desktop-ux-polish 落地的位置）：複製鈕與 slug 同在名稱列容器內。
    const title = within(card).getByText("open-topic");
    const nameRow = title.parentElement as HTMLElement;
    expect(within(nameRow).getByRole("button", { name: /複製/ })).toBeTruthy();
    // 建立者圓點為靜態 metadata：走中性，不佔用主色（與變更卡同款）。
    const avatar = within(card).getByLabelText("Momo Chen <momo@example.com>");
    expect(avatar.className).toContain("bg-muted");
    expect(avatar.className).not.toContain("bg-primary");
    // 建立者圓點缺席時不渲染（createdBy 為 undefined 的卡）。
    // meta 列：輪數與建立時間並排。
    expect(within(card).getByText(/3 輪/)).toBeTruthy();
    expect(within(card).getByText("2026-07-01")).toBeTruthy();
  });

  // spec desktop-app「看板卡片顯示最後更新」Scenario「今天加過一輪的討論卡顯示今天」與
  // 「沒有修改時間時缺席」（design D3）。
  it("modifiedAt 為今天時 meta 列尾端在輪數之後顯示「今天」，提示含最後更新", () => {
    const created = new Date(Date.now() - 10 * 86_400_000).toISOString().slice(0, 10);
    const authFlow: DiscussionItem = { ...openD, slug: "auth-flow", created, modifiedAt: new Date().toISOString() };
    render(<DiscussionColumn discussions={[openD, authFlow]} changes={[]} archived={[]} />);
    const card = screen.getByText("auth-flow").closest("[data-discussion]") as HTMLElement;
    const segment = card.querySelector("[data-last-updated]") as HTMLElement;
    expect(segment.textContent).toBe("今天");
    expect(segment.getAttribute("aria-label")).toMatch(/^最後更新 /);
    const meta = segment.parentElement as HTMLElement;
    expect(meta.firstElementChild?.textContent).toBe("3 輪");
    expect(meta.lastElementChild).toBe(segment);
    // 卡片在欄內的位置與沒有這一段時相同（順序仍是清單順序）。
    const slugs = [...document.querySelectorAll("[data-discussion]")].map((el) => el.getAttribute("data-discussion"));
    expect(slugs).toEqual(["open-topic", "auth-flow"]);
  });

  it("3 天前顯示「3 天前」；缺席或解析不出來時只有輪數與建立時間", () => {
    const old: DiscussionItem = { ...openD, slug: "old-one", modifiedAt: new Date(Date.now() - 3 * 86_400_000).toISOString() };
    const garbled: DiscussionItem = { ...openD, slug: "garbled", modifiedAt: "not-a-time" };
    render(<DiscussionColumn discussions={[old, openD, garbled]} changes={[]} archived={[]} />);
    const card = (slug: string) => screen.getByText(slug).closest("[data-discussion]") as HTMLElement;
    expect(card("old-one").querySelector("[data-last-updated]")?.textContent).toBe("3 天前");
    for (const slug of ["open-topic", "garbled"]) {
      expect(card(slug).querySelector("[data-last-updated]")).toBeNull();
      expect(within(card(slug)).getByText(/3 輪/)).toBeTruthy();
    }
    expect(within(card("garbled")).queryByText("not-a-time")).toBeNull();
  });

  it("createdBy 缺席時圓點缺席", () => {
    const anonymous = { ...openD, slug: "anon-topic", createdBy: undefined };
    render(<DiscussionColumn discussions={[anonymous]} changes={[]} archived={[]} />);
    const card = screen.getByText("anon-topic").closest("[data-discussion]") as HTMLElement;
    // 圓點以 createdBy 全文為 aria-label（含 @）；缺席時整顆不渲染。
    expect(within(card).queryByLabelText(/@/)).toBeNull();
  });

  it("點複製鈕把討論 slug 寫入剪貼簿且不開討論抽屜", () => {
    const writeText = vi.fn();
    const onOpenDiscussion = vi.fn();
    Object.assign(navigator, { clipboard: { writeText } });
    render(
      <DiscussionColumn
        discussions={[openD]}
        changes={[]}
        archived={[]}
        onOpenDiscussion={onOpenDiscussion}
      />,
    );
    const card = screen.getByText("open-topic").closest("[data-discussion]") as HTMLElement;
    fireEvent.click(within(card).getByRole("button", { name: /複製/ }));
    expect(writeText).toHaveBeenCalledWith("open-topic");
    expect(onOpenDiscussion).not.toHaveBeenCalled();
  });

  it("concluded 討論為全卡帶「封存」按鈕但無「轉為變更」；舊詞「促轉」「歸檔」不出現", () => {
    // D3：promote 已自 GUI 撤除——concluded 卡僅保留封存動詞，轉為變更改由 CLI／agent。
    const onArchiveDiscussion = vi.fn();
    render(
      <DiscussionColumn
        discussions={[concludedD]}
        changes={[]}
        archived={[]}
        onArchiveDiscussion={onArchiveDiscussion}
      />,
    );
    const card = screen.getByText("Settled topic").closest("[data-discussion]") as HTMLElement;
    fireEvent.click(within(card).getByRole("button", { name: /封存/ }));
    expect(onArchiveDiscussion).toHaveBeenCalledWith("settled");
    // 轉為變更（promote）已撤除。
    expect(within(card).queryByRole("button", { name: /轉為變更/ })).toBeNull();
    expect(within(card).queryByRole("button", { name: /促轉/ })).toBeNull();
    expect(within(card).queryByRole("button", { name: /歸檔/ })).toBeNull();
  });

  it("點封存鈕列的空白處開啟討論而非被吞掉", () => {
    const onArchiveDiscussion = vi.fn();
    const onOpenDiscussion = vi.fn();
    render(
      <DiscussionColumn
        discussions={[concludedD]}
        changes={[]}
        archived={[]}
        onArchiveDiscussion={onArchiveDiscussion}
        onOpenDiscussion={onOpenDiscussion}
      />,
    );
    const card = screen.getByText("Settled topic").closest("[data-discussion]") as HTMLElement;
    fireEvent.click(within(card).getByRole("button", { name: /封存/ }).parentElement as HTMLElement);
    expect(onOpenDiscussion).toHaveBeenCalledWith("settled");
    expect(onArchiveDiscussion).not.toHaveBeenCalled();
  });

  it("點全卡開啟討論（動詞按鈕除外）", () => {
    const onOpenDiscussion = vi.fn();
    render(
      <DiscussionColumn
        discussions={[openD]}
        changes={[]}
        archived={[]}
        onOpenDiscussion={onOpenDiscussion}
      />,
    );
    fireEvent.click(screen.getByText("Open topic"));
    expect(onOpenDiscussion).toHaveBeenCalledWith("open-topic");
  });

  it("promoted 細列：slug 首行帶複製鈕、topic 次行、樹狀子項帶階段、點列開啟", () => {
    const onOpenDiscussion = vi.fn();
    render(
      <DiscussionColumn
        discussions={[openD, promotedD]}
        changes={chipChanges}
        archived={chipArchived}
        onOpenDiscussion={onOpenDiscussion}
      />,
    );
    // D3：promoted 收於欄底收合列，展開後 active 全卡仍同屏可見。
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    expect(screen.getByText("Open topic")).toBeTruthy();
    expect(screen.queryByText(/已促轉/)).toBeNull();
    // D4：slug（檔名）為細列首行錨點、topic 降為次行描述、帶複製 slug 鈕。
    const row = screen.getByText("fanout").closest("[data-discussion]") as HTMLElement;
    expect(within(row).getByText("Fanout topic")).toBeTruthy();
    expect(within(row).getByRole("button", { name: /複製/ })).toBeTruthy();
    // 樹狀前綴：末列 └、其餘 ├（三個子變更 → 2 個 ├、1 個 └）。
    expect(within(row).getAllByText("├")).toHaveLength(2);
    expect(within(row).getAllByText("└")).toHaveLength(1);
    expect(within(row).getByText("cut-a")).toBeTruthy();
    expect(within(row).getByText("cut-b")).toBeTruthy();
    expect(within(row).getByText("cut-gone")).toBeTruthy();
    // 子項帶階段標示：cut-a 提案中、cut-b 進行中、cut-gone 已刪除。
    expect(within(row).getByText("提案中")).toBeTruthy();
    expect(within(row).getByText("進行中")).toBeTruthy();
    expect(within(row).getByText("已刪除")).toBeTruthy();
    fireEvent.click(screen.getByText("Fanout topic"));
    expect(onOpenDiscussion).toHaveBeenCalledWith("fanout");
  });

  it("細列複製鈕行內尾隨 slug 文字，非推至列右緣的 flex 兄弟（tasks 4.4）", () => {
    render(
      <DiscussionColumn
        discussions={[promotedD]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    const row = screen.getByText("fanout").closest("[data-discussion]") as HTMLElement;
    const slugSpan = screen.getByText("fanout");
    const copyBtn = within(row).getByRole("button", { name: /複製/ });
    // 行內尾隨（design D4 複製鈕位置規則）：按鈕是 slug 文字容器的子元素，
    // 直接跟在最後一個字元後流動。
    expect(slugSpan.contains(copyBtn)).toBe(true);
  });

  // spec「共用元件唯一來源」：看板卡片的複製鈕與系統匣、已封存清單同一元件——主色勾號 1.5 秒。
  it("細列複製鈕來自共用 CopyButton：主色勾號維持 1.5 秒，並以 status 宣告已複製", async () => {
    vi.useFakeTimers();
    Object.assign(navigator, { clipboard: { writeText: vi.fn().mockResolvedValue(undefined) } });
    render(
      <DiscussionColumn
        discussions={[promotedD]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    const row = screen.getByText("fanout").closest("[data-discussion]") as HTMLElement;
    const copyBtn = within(row).getByRole("button", { name: "複製 slug" });
    fireEvent.click(copyBtn);
    await act(async () => {});
    expect(copyBtn.querySelector("svg.lucide-check")).toBeTruthy();
    expect(within(row).getByRole("status").textContent).toBe("已複製");
    act(() => {
      vi.advanceTimersByTime(1400);
    });
    expect(copyBtn.querySelector("svg.lucide-check")).toBeTruthy();
    act(() => {
      vi.advanceTimersByTime(100);
    });
    expect(copyBtn.querySelector("svg.lucide-check")).toBeNull();
  });

  it("點細列複製鈕把 slug 寫入剪貼簿、不開啟抽屜", () => {
    const writeText = vi.fn();
    Object.assign(navigator, { clipboard: { writeText } });
    const onOpenDiscussion = vi.fn();
    render(
      <DiscussionColumn
        discussions={[promotedD]}
        changes={chipChanges}
        archived={chipArchived}
        onOpenDiscussion={onOpenDiscussion}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    const row = screen.getByText("fanout").closest("[data-discussion]") as HTMLElement;
    fireEvent.click(within(row).getByRole("button", { name: /複製/ }));
    expect(writeText).toHaveBeenCalledWith("fanout");
    expect(onOpenDiscussion).not.toHaveBeenCalled();
  });

  it("空清單顯示欄空狀態", () => {
    render(<DiscussionColumn discussions={[]} changes={[]} archived={[]} />);
    expect(screen.getByText("尚無討論")).toBeTruthy();
  });
});

describe("DiscussionColumn 欄底已轉出收合列（design D3）", () => {
  it("預設收合帶 promoted 計數；點按就地展開且 active 卡維持可見；再點收合", () => {
    render(
      <DiscussionColumn
        discussions={[openD, promotedD]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    const bar = screen.getByRole("button", { name: /已轉出/ });
    expect(bar.textContent).toContain("1");
    expect(bar.getAttribute("aria-expanded")).toBe("false");
    // 預設收合：細列不呈現、active 全卡照常。
    expect(screen.queryByText("Fanout topic")).toBeNull();
    expect(screen.getByText("Open topic")).toBeTruthy();
    // 展開：細列就地出現、active 全卡仍在（同屏、不互斥）。
    fireEvent.click(bar);
    expect(bar.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getByText("Fanout topic")).toBeTruthy();
    expect(screen.getByText("Open topic")).toBeTruthy();
    // 欄標題不切換。
    expect(screen.getByText("討論")).toBeTruthy();
    expect(screen.queryByText("已轉出討論")).toBeNull();
    // 再點收合。
    fireEvent.click(bar);
    expect(screen.queryByText("Fanout topic")).toBeNull();
  });

  it("無 promoted 討論時欄底收合列缺席", () => {
    render(<DiscussionColumn discussions={[openD]} changes={[]} archived={[]} />);
    expect(screen.queryByRole("button", { name: /已轉出/ })).toBeNull();
  });
});

describe("DiscussionColumn 計數只算 active 與空狀態（design D3）", () => {
  it("欄計數徽章恆顯 active 數，展開已轉出收合列不改變", () => {
    render(
      <DiscussionColumn
        discussions={[openD, concludedD, promotedD]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    // active 2（open＋concluded）；promoted 計數呈於收合列、不進欄徽章。
    expect(screen.getByTestId("column-count").textContent).toBe("2");
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    expect(screen.getByTestId("column-count").textContent).toBe("2");
  });

  it("無 active 但有 promoted 時欄體不顯「尚無討論」，計數為 0", () => {
    render(
      <DiscussionColumn
        discussions={[promotedD]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    expect(screen.queryByText("尚無討論")).toBeNull();
    expect(screen.getByTestId("column-count").textContent).toBe("0");
  });

  it("欄頭圖示、頂部色條與計數徽章取討論專屬的桃紫（DISCUSSION_TONE）", () => {
    // spec「生命週期四欄各一色相」：討論欄有自己的色相，與系統匣討論分區同一來源。
    render(<DiscussionColumn discussions={[openD]} changes={[]} archived={[]} />);
    const col = document.querySelector('[data-column="discussions"]') as HTMLElement;
    // 與三個階段欄同一套容器（design D1）：首子節點為 3px 色相條，不再以 border-t 當色條。
    expect(col.firstElementChild!.className).toContain("bg-stage-discussion");
    expect(col.className).not.toContain("border-t-");
    const count = screen.getByTestId("column-count");
    for (const cls of DISCUSSION_TONE.badge.split(" ")) expect(count.className).toContain(cls);
    const heading = screen.getByText("討論");
    const icon = heading.previousElementSibling as HTMLElement;
    expect(icon.getAttribute("class")).toContain(DISCUSSION_TONE.icon);
  });

  it("已轉出收合列維持中性", () => {
    render(<DiscussionColumn discussions={[promotedD]} changes={[]} archived={[]} />);
    const toggle = screen.getByRole("button", { name: /已轉出/ });
    expect(toggle.className).toContain("text-muted-foreground");
    expect(toggle.className).not.toContain("stage-");
  });
});

describe("DiscussionColumn 結論分區三態（conclusion-gated-discussion-archive）", () => {
  const promotedUnconcluded: DiscussionItem = {
    slug: "mid-flight",
    topic: "Mid flight",
    status: "promoted",
    rounds: 2,
    created: "2026-07-04",
    promotedTo: ["cut-a"],
    concluded: false,
  };
  const promotedConcluded: DiscussionItem = { ...promotedD, concluded: true };

  it("concluded === false 的 promoted 留上區全卡：帶「已轉出・尚無結論」標、無動詞按鈕、計入欄徽章", () => {
    render(
      <DiscussionColumn
        discussions={[promotedUnconcluded, promotedConcluded]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    const col = column("discussions")!;
    // 收合列預設收合 → 可見的 mid-flight 即上區全卡。
    const card = col.querySelector('[data-discussion="mid-flight"]') as HTMLElement;
    expect(card).not.toBeNull();
    expect(within(card).getByText("已轉出・尚無結論")).toBeTruthy();
    expect(within(card).queryByRole("button", { name: "封存" })).toBeNull();
    // 欄徽章計上區卡數（含未結論 promoted）；收合列只計已有結論的 promoted。
    expect(screen.getByTestId("column-count").textContent).toBe("1");
    expect(screen.getByText("已轉出 1")).toBeTruthy();
  });

  it("concluded === true 的 promoted 收進欄底收合列，不出上區", () => {
    render(
      <DiscussionColumn discussions={[promotedConcluded]} changes={chipChanges} archived={chipArchived} />,
    );
    const col = column("discussions")!;
    expect(col.querySelector('[data-discussion="fanout"]')).toBeNull();
    expect(screen.getByText("已轉出 1")).toBeTruthy();
    expect(screen.getByTestId("column-count").textContent).toBe("0");
  });

  it("concluded 缺席（舊 server）退回現行：promoted 一律收合、無尚無結論標", () => {
    render(<DiscussionColumn discussions={[promotedD]} changes={chipChanges} archived={chipArchived} />);
    const col = column("discussions")!;
    expect(col.querySelector('[data-discussion="fanout"]')).toBeNull();
    expect(screen.queryByText("已轉出・尚無結論")).toBeNull();
    expect(screen.getByText("已轉出 1")).toBeTruthy();
  });
});

describe("DiscussionColumn hold 分區（discussion-hold-until-release）", () => {
  const heldPromoted: DiscussionItem = { ...promotedD, concluded: true, hold: true };
  const releasedPromoted: DiscussionItem = {
    ...promotedD,
    slug: "released",
    concluded: true,
    hold: false,
  };

  it("hold 為 true 的已結論 promoted 留上區全卡：帶「已轉出・保留中」標、無動詞按鈕、不列衍生變更、計入欄徽章、收合列不列", () => {
    render(
      <DiscussionColumn
        discussions={[heldPromoted, releasedPromoted]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    const col = column("discussions")!;
    const card = col.querySelector('[data-discussion="fanout"]') as HTMLElement;
    expect(card).not.toBeNull();
    expect(within(card).getByText("已轉出・保留中")).toBeTruthy();
    expect(within(card).queryByRole("button", { name: "封存" })).toBeNull();
    expect(within(card).queryByText("cut-a")).toBeNull();
    // 徽章計上區卡數（含保留中）；收合列只計已釋放的 promoted。
    expect(screen.getByTestId("column-count").textContent).toBe("1");
    expect(screen.getByText("已轉出 1")).toBeTruthy();
    expect(col.querySelector('[data-discussion="released"]')).toBeNull();
  });

  it("hold 缺席（舊 server）沿既有收合：已結論 promoted 收進收合列、無保留中標", () => {
    render(
      <DiscussionColumn
        discussions={[{ ...promotedD, concluded: true }]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    const col = column("discussions")!;
    expect(col.querySelector('[data-discussion="fanout"]')).toBeNull();
    expect(screen.queryByText("已轉出・保留中")).toBeNull();
    expect(screen.getByText("已轉出 1")).toBeTruthy();
  });

  it("concluded 為 false 時不論 hold 仍標「已轉出・尚無結論」", () => {
    render(
      <DiscussionColumn
        discussions={[{ ...promotedD, concluded: false, hold: true }]}
        changes={chipChanges}
        archived={chipArchived}
      />,
    );
    const card = column("discussions")!.querySelector('[data-discussion="fanout"]') as HTMLElement;
    expect(within(card).getByText("已轉出・尚無結論")).toBeTruthy();
    expect(within(card).queryByText("已轉出・保留中")).toBeNull();
  });
});

describe("DiscussionColumn promoted chip 階段配色（design D2）", () => {
  it("chip 沿看板 STAGE_BADGE 配色：提案中/進行中/已就緒各階段色相、已封存中性、已刪除 destructive 加刪除線", () => {
    // 五態各一子變更：提案中/進行中/已就緒（active 清單）、已封存、已刪除。
    const d: DiscussionItem = {
      ...promotedD,
      promotedTo: ["cut-a", "cut-b", "cut-ready", "cut-arch", "cut-gone"],
    };
    render(<DiscussionColumn discussions={[d]} changes={chipChanges} archived={chipArchived} />);
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    const chipCls = (label: string) => screen.getByText(label).className;
    // 提案中/進行中沿 STAGE_BADGE 的各階段淡底實色字。
    expect(chipCls("提案中")).toContain("bg-stage-proposed/10");
    expect(chipCls("進行中")).toContain("bg-stage-in-progress/10");
    // 已就緒為實心（以 text-primary-foreground 辨識，與淡底區隔）。
    expect(chipCls("已就緒")).toContain("bg-stage-ready");
    expect(chipCls("已就緒")).toContain("text-primary-foreground");
    // 已封存中性色。
    expect(chipCls("已封存")).toContain("bg-muted");
    // 已刪除 destructive 加刪除線。
    expect(chipCls("已刪除")).toContain("text-destructive");
    expect(chipCls("已刪除")).toContain("line-through");
  });
});

describe("discussionChipStage（spec Example「chip 階段派生矩陣」）", () => {
  // | promoted_to 子 change 的所在 | chip 標示 |
  const rows: Array<[string, string]> = [
    ["cut-a", "提案中"], // active 清單，無 started、0/24
    ["cut-b", "進行中"], // active 清單，有 started、13/24
    ["cut-ready", "已就緒"], // active 清單，24/24
    ["cut-arch", "已封存"], // 封存清單（dated name 尾碼命中）
    ["cut-gone", "已刪除"], // 兩清單皆無（討論維持已促轉）
  ];
  // 函式回傳 i18n key；斷言值仍為 spec Example 的 zh-TW 標示（經字典解析）。
  it.each(rows)("%s → %s", (name, label) => {
    const key = discussionChipStage(name, chipChanges, chipArchived);
    expect(MESSAGES["zh-TW"][key]).toBe(label);
  });
});

describe("KanbanBoard 四欄整合", () => {
  const lists: DiscussionLists = {
    active: [openD, concludedD],
    archived: [
      {
        slug: "done-topic",
        topic: "Done archived topic",
        status: "promoted",
        rounds: 2,
        created: "2026-06-01",
        promotedTo: ["old-cut"],
      },
    ],
  };
  const changes: ChangeItem[] = [
    { name: "working-y", status: "in-progress", totalTasks: 10, completedTasks: 4, startedAt: "2026-07-06" },
  ];

  it("討論欄為第 0 欄（最左），與既有三欄並列", () => {
    render(<KanbanBoard changes={changes} discussions={lists} />);
    const discussionsCol = column("discussions");
    expect(discussionsCol).toBeTruthy();
    expect(column("proposed")).toBeTruthy();
    // 第 0 欄在 DOM 序位於 proposed 之前。
    const cols = Array.from(document.querySelectorAll("[data-column]")).map((el) =>
      el.getAttribute("data-column"),
    );
    expect(cols.indexOf("discussions")).toBeLessThan(cols.indexOf("proposed"));
    expect(within(discussionsCol as HTMLElement).getByText("Open topic")).toBeTruthy();
  });

  it("封存討論不出現於討論欄", () => {
    render(<KanbanBoard changes={changes} discussions={lists} />);
    expect(screen.queryByText("Done archived topic")).toBeNull();
  });

  it("無討論的專案顯示欄空狀態", () => {
    render(
      <KanbanBoard changes={changes} discussions={{ active: [], archived: [] }} />,
    );
    expect(within(column("discussions") as HTMLElement).getByText("尚無討論")).toBeTruthy();
  });

  it("未傳 discussions 時維持三欄（向後相容）", () => {
    render(<KanbanBoard changes={changes} />);
    expect(column("discussions")).toBeNull();
  });
});

// spec「看板欄與卡片的容器外觀」＋「討論於看板第 0 欄兩級呈現」（desktop-board-reskin design D1／D2）：
// 討論欄與階段欄共用容器卡；欄底收合列為白底上緣細線列、› 展開旋轉；展開狀態可由宿主受控。
describe("DiscussionColumn 容器卡與受控收合列（desktop-board-reskin）", () => {
  it("欄為白底細框 16px 圓角容器：淡灰卡片區、白底標頭、欄名不全大寫", () => {
    render(<DiscussionColumn discussions={[openD]} changes={[]} archived={[]} />);
    const col = document.querySelector('[data-column="discussions"]') as HTMLElement;
    const cls = col.className.split(/\s+/);
    expect(cls).toContain("rounded-2xl");
    expect(cls).toContain("bg-sidebar");
    expect(cls).toContain("border");
    const heading = screen.getByText("討論");
    expect(heading.className).not.toContain("uppercase");
    expect(heading.parentElement!.className).toContain("bg-card");
  });

  it("「尚無討論」置中灰字，與其他欄的空文案同款", () => {
    render(<DiscussionColumn discussions={[]} changes={[]} archived={[]} />);
    const empty = screen.getByText("尚無討論");
    expect(empty.className).toContain("text-center");
    expect(empty.className).toContain("text-muted-foreground");
  });

  it("收合列為白底上緣細線列，右端收合時為 ›、展開時朝上（指向其上方展開的細列）；promoted 細列為白底細框 8px 圓角", () => {
    render(<DiscussionColumn discussions={[openD, promotedD]} changes={chipChanges} archived={chipArchived} />);
    const bar = screen.getByRole("button", { name: /已轉出/ });
    expect(bar.className).toContain("bg-card");
    expect(bar.className).toContain("border-t");
    const chevron = () => (bar.querySelector("svg.lucide-chevron-right")!.getAttribute("class") ?? "").split(/\s+/);
    expect(chevron()).not.toContain("-rotate-90");
    expect(chevron()).not.toContain("rotate-90");
    fireEvent.click(bar);
    expect(chevron()).toContain("-rotate-90");
    expect(chevron()).not.toContain("rotate-90");
    // 收合後恢復 ›，再展開供下方細列斷言。
    fireEvent.click(bar);
    expect(chevron()).not.toContain("-rotate-90");
    expect(chevron()).not.toContain("rotate-90");
    fireEvent.click(bar);
    const row = document.querySelector('[data-discussion="fanout"]') as HTMLElement;
    const rowCls = row.className.split(/\s+/);
    expect(rowCls).toContain("rounded-lg");
    expect(rowCls).toContain("bg-card");
    expect(rowCls).toContain("border-border");
    expect(rowCls.some((c) => c.startsWith("bg-background"))).toBe(false);
  });

  it("受控：點收合列呼叫 onPromotedExpandedChange(true) 且不自行展開", () => {
    const onChange = vi.fn();
    render(
      <DiscussionColumn
        discussions={[openD, promotedD]}
        changes={chipChanges}
        archived={chipArchived}
        promotedExpanded={false}
        onPromotedExpandedChange={onChange}
      />,
    );
    const bar = screen.getByRole("button", { name: /已轉出/ });
    fireEvent.click(bar);
    expect(onChange).toHaveBeenCalledWith(true);
    expect(bar.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByText("Fanout topic")).toBeNull();
  });

  it("受控：promotedExpanded={true} 時細列可見，點收合列回報 false", () => {
    const onChange = vi.fn();
    render(
      <DiscussionColumn
        discussions={[openD, promotedD]}
        changes={chipChanges}
        archived={chipArchived}
        promotedExpanded
        onPromotedExpandedChange={onChange}
      />,
    );
    const bar = screen.getByRole("button", { name: /已轉出/ });
    expect(bar.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getByText("Fanout topic")).toBeTruthy();
    expect(screen.getByText("Open topic")).toBeTruthy();
    fireEvent.click(bar);
    expect(onChange).toHaveBeenCalledWith(false);
  });

  it("非受控（兩個 props 皆缺席）：點收合列仍自行展開", () => {
    render(<DiscussionColumn discussions={[openD, promotedD]} changes={chipChanges} archived={chipArchived} />);
    const bar = screen.getByRole("button", { name: /已轉出/ });
    fireEvent.click(bar);
    expect(bar.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getByText("Fanout topic")).toBeTruthy();
  });

  it("KanbanBoard 同名透傳 promotedExpanded／onPromotedExpandedChange", () => {
    const onChange = vi.fn();
    render(
      <KanbanBoard
        changes={[]}
        discussions={{ active: [openD, promotedD], archived: [] }}
        archivedChanges={chipArchived}
        promotedExpanded
        onPromotedExpandedChange={onChange}
      />,
    );
    expect(screen.getByText("Fanout topic")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    expect(onChange).toHaveBeenCalledWith(false);
  });
});

// 品質關卡 round 1 修補（review R-C1／R-C2、R-S1）：展開的 promoted 細列落在收合列正上方的
// 有界區塊（欄內卡片再多也看得到）；受控 props 兩者同進同出；階段欄與討論欄共用同一欄殼。
describe("DiscussionColumn 收合列展開區與欄殼（quality round 1）", () => {
  const manyOpen: DiscussionItem[] = Array.from({ length: 12 }, (_, i) => ({
    ...openD,
    slug: `open-${i}`,
    topic: `Open ${i}`,
  }));

  it("展開的 promoted 細列在收合列正上方的有界區塊，不在可捲動的卡片區底部", () => {
    render(
      <DiscussionColumn discussions={[...manyOpen, promotedD]} changes={chipChanges} archived={chipArchived} />,
    );
    const bar = screen.getByRole("button", { name: /已轉出/ });
    fireEvent.click(bar);
    const block = bar.previousElementSibling as HTMLElement;
    const blockCls = block.className.split(/\s+/);
    expect(blockCls).toEqual(expect.arrayContaining(["max-h-64", "overflow-y-auto"]));
    // 不帶 shrink-0：視窗很矮時區塊可被壓縮，收合列不會被欄外框的 overflow-hidden 切掉（review round 2）。
    expect(blockCls).not.toContain("shrink-0");
    expect(within(block).getByText("Fanout topic")).toBeTruthy();
    // 卡片區（flex-1 捲動區）只放全卡，不再包含 promoted 細列。
    const cardArea = block.previousElementSibling as HTMLElement;
    expect(cardArea.className).toContain("flex-1");
    expect(within(cardArea).queryByText("Fanout topic")).toBeNull();
    expect(within(cardArea).getByText("Open 11")).toBeTruthy();
  });

  it("收合時沒有展開區塊，收合列緊接在卡片區之後", () => {
    render(<DiscussionColumn discussions={[openD, promotedD]} changes={chipChanges} archived={chipArchived} />);
    const bar = screen.getByRole("button", { name: /已轉出/ });
    expect((bar.previousElementSibling as HTMLElement).className).toContain("flex-1");
  });

  it("只給受控 props 其一：型別層擋下；執行期退回內部狀態（預設收合、點按自行展開）", () => {
    render(
      // @ts-expect-error — promotedExpanded 與 onPromotedExpandedChange 必須同進同出
      <DiscussionColumn discussions={[openD, promotedD]} changes={chipChanges} archived={chipArchived} promotedExpanded />,
    );
    const bar = screen.getByRole("button", { name: /已轉出/ });
    expect(bar.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(bar);
    expect(bar.getAttribute("aria-expanded")).toBe("true");
  });

  it("階段欄與討論欄共用同一欄殼：外框、色相條高度、標頭、卡片區 class 一致", () => {
    render(<KanbanBoard changes={[]} discussions={{ active: [], archived: [] }} />);
    const disc = column("discussions") as HTMLElement;
    const prop = column("proposed") as HTMLElement;
    const strip = (cls: string) => cls.split(/\s+/).filter((c) => !c.startsWith("bg-stage-")).sort();
    expect(disc.className).toBe(prop.className);
    expect(strip(disc.children[0].className)).toEqual(strip(prop.children[0].className));
    expect(disc.children[1].className).toBe(prop.children[1].className);
    expect(disc.children[2].className).toBe(prop.children[2].className);
    expect(screen.getByText("尚無討論").className).toBe(screen.getByText("沒有提案中的變更").className);
  });
});

// spec desktop-app「變更與討論詳情頁的宿主為看板」Scenario「宿主頁不推動詳情頁外框」：
// 捲動區不是定位容器時，卡片裡沒釘位置的 absolute 元素會跳出它的裁切、撐高 desktop 的 main。
// 這是 class 字面守門（jsdom 不算版面），版面本身由該 Scenario 的 Mac 實機手動任務確認。
describe("看板捲動區是定位容器（copy-button-live-region-pin）", () => {
  it("grid、各欄卡片區與已轉出展開區都帶 relative", () => {
    render(
      <KanbanBoard
        changes={chipChanges}
        discussions={{ active: [openD, promotedD], archived: [] }}
        archivedChanges={chipArchived}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: /已轉出/ }));
    const grid = column("proposed")!.closest(".overflow-x-auto") as HTMLElement;
    const scrollers = [grid, ...Array.from(grid.querySelectorAll<HTMLElement>(".overflow-y-auto"))];
    // grid＋四欄卡片區＋已轉出展開區。
    expect(scrollers).toHaveLength(6);
    for (const el of scrollers) expect(el.classList).toContain("relative");
  });
});

// fix-english-status-labels-and-plurals：desktop-config「數量為 1 時用單數」的討論卡情境。
describe("英文介面的討論卡輪數", () => {
  it("只有 1 輪時寫「1 round」", () => {
    rtlRender(<DiscussionColumn discussions={[{ ...openD, rounds: 1 }]} changes={[]} archived={[]} />, {
      wrapper: ({ children }: { children: ReactNode }) => <I18nProvider locale="en">{children}</I18nProvider>,
    });
    const card = screen.getByText("open-topic").closest("[data-discussion]") as HTMLElement;
    expect(within(card).getByText(/1 round/).textContent).not.toContain("rounds");
  });
});

// 規格 herd-side-detail「看板清單的卡片寫出做到哪裡與誰在做」與「把名稱放進旁邊 agent 的輸入區」。
describe("看板以外的清單用同一張討論卡", () => {
  const buttons = () => screen.getAllByRole("button").map((button) => button.getAttribute("aria-label") ?? button.textContent);

  it("名稱旁的動作排在複製按鈕後面，按它不會打開卡片；名稱是按鈕，按 Enter 打開", async () => {
    const onOpen = vi.fn();
    render(<DiscussionCard d={openD} onOpenDiscussion={onOpen} opensFromName nameActions={<button>放進輸入區</button>} />);
    expect(buttons()).toEqual(["open-topic", MESSAGES["zh-TW"]["discussion.copySlug"], "放進輸入區"]);
    await userEvent.click(screen.getByRole("button", { name: "放進輸入區" }));
    expect(onOpen).not.toHaveBeenCalled();
    screen.getByRole("button", { name: "open-topic" }).focus();
    await userEvent.keyboard("{Enter}");
    expect(onOpen.mock.calls).toEqual([["open-topic"]]);
  });

  it("看板會自己收走的討論：寫「已轉出」，不說它沒有結論；留在上區的照舊", () => {
    const promoted = (extra: Partial<DiscussionItem>) => ({ ...openD, status: "promoted" as const, promotedTo: ["bulk-export"], ...extra });
    const { rerender } = render(<DiscussionCard d={promoted({ concluded: true })} />);
    expect(screen.getByText("已轉出")).toBeTruthy();
    rerender(<DiscussionCard d={promoted({ concluded: true, hold: true })} />);
    expect(screen.getByText("已轉出・保留中")).toBeTruthy();
    rerender(<DiscussionCard d={promoted({ concluded: false })} />);
    expect(screen.getByText("已轉出・尚無結論")).toBeTruthy();
  });

  it("都沒有給時，名稱列的結構和以前相同", () => {
    render(<DiscussionCard d={openD} onOpenDiscussion={vi.fn()} />);
    const name = document.querySelector("[data-name]")!;
    expect(name.tagName).toBe("SPAN");
    expect([...name.parentElement!.children].map((child) => child.tagName)).toEqual(["SPAN", "BUTTON", "SPAN"]);
  });
});
