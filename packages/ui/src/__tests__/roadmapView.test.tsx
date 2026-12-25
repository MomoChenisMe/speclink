// spec desktop-roadmap「路線圖依波次排列變更」「路線圖列出尚未轉出的刀」「路線圖的成環與空狀態」
// 「路線圖畫出依賴線並亮起路線」：版面與互動；線的座標由手動在 dev 視窗驗收（jsdom 沒有版面）。
import { afterEach, describe, it, expect, vi } from "vitest";
import { act, render as rtlRender, screen, fireEvent, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Hand } from "lucide-react";
import type { ReactElement, ReactNode } from "react";

import { I18nProvider } from "../i18n";
import { BoardViewSwitch, RoadmapView } from "../components/RoadmapView";
import type { ChangeItem, DiscussionLists, UnpromotedCutItem } from "../adapter";

const zhWrapper = ({ children }: { children: ReactNode }) => (
  <I18nProvider locale="zh-TW">{children}</I18nProvider>
);
function render(ui: ReactElement) {
  return rtlRender(ui, { wrapper: zhWrapper });
}

/** 正規化空白後的文字內容。 */
function text(el: Element | null | undefined): string {
  return (el?.textContent ?? "").replace(/\s+/g, " ").trim();
}

function station(name: string): HTMLElement {
  return document.querySelector(`[data-station="${name}"]`) as HTMLElement;
}

function item(
  name: string,
  wave: number | undefined,
  tasks: [done: number, total: number],
  dependsOn: string[] = [],
  blockedBy: string[] = [],
): ChangeItem {
  const [completedTasks, totalTasks] = tasks;
  const base: ChangeItem = { name, status: "x", totalTasks, completedTasks };
  return wave === undefined ? base : { ...base, wave, dependsOn, blockedBy };
}

// Scenario「兩波與下一個」：清單順序即 plan 的配置序。
const TWO_WAVES: ChangeItem[] = [
  item("add-a", 1, [0, 4]),
  item("add-c", 1, [2, 5]),
  item("add-b", 2, [0, 3], ["add-a"], ["add-a"]),
];

const PANEL_CUT: UnpromotedCutItem = {
  discussion: "herdr-speclink-panel",
  cut: "cut 4",
  title: "討論詳情頁改用引擎的刀",
  changes: ["discussion-cuts-from-engine"],
  unpromoted: ["discussion-cuts-from-engine"],
};

const PANEL_DISCUSSIONS: DiscussionLists = {
  active: [
    {
      slug: "herdr-speclink-panel",
      topic: "panel",
      status: "concluded",
      rounds: 3,
      created: "2026-11-01",
      promotedTo: ["desktop-deep-link"],
    },
  ],
  archived: [],
};

interface ViewProps {
  changes?: ChangeItem[];
  next?: string | null;
  unpromotedCuts?: UnpromotedCutItem[];
  planError?: string | null;
  discussions?: DiscussionLists;
  onOpenChange?: (name: string) => void;
  onOpenDiscussion?: (slug: string) => void;
  loading?: boolean;
  loadFailed?: boolean;
}

/** 變淡的站：路線外的。 */
function dimmedStations(): string[] {
  return [...document.querySelectorAll("[data-station][data-dimmed]")].map((s) => s.getAttribute("data-station")!);
}

function view({
  changes = TWO_WAVES,
  next = "add-a",
  unpromotedCuts = [],
  planError = null,
  discussions = { active: [], archived: [] },
  onOpenChange = vi.fn(),
  onOpenDiscussion = vi.fn(),
  loading = false,
  loadFailed = false,
}: ViewProps = {}) {
  return render(
    <RoadmapView
      title="變更"
      description="說明"
      changes={changes}
      next={next}
      unpromotedCuts={unpromotedCuts}
      planError={planError}
      discussions={discussions}
      onOpenChange={onOpenChange}
      onOpenDiscussion={onOpenDiscussion}
      viewSwitch={<span data-testid="view-switch" />}
      loading={loading}
      loadFailed={loadFailed}
    />,
  );
}

describe("RoadmapView 波次欄與站（需求「路線圖依波次排列變更」）", () => {
  it("表的每一波一欄，欄頭寫第 N 波、變更數與並行／等待提示；每個變更一列，圓點落在所屬波次欄（Scenario「兩波與下一個」）", () => {
    view();
    const heads = [...document.querySelectorAll("[data-roadmap-wave]")];
    expect(heads.map((w) => w.getAttribute("data-roadmap-wave"))).toEqual(["1", "2"]);
    expect(text(heads[0].querySelector("[data-wave-title]"))).toBe("第 1 波");
    expect(text(heads[0].querySelector("[data-wave-note]"))).toBe("2 · 可以並行");
    expect(text(heads[1].querySelector("[data-wave-title]"))).toBe("第 2 波");
    expect(text(heads[1].querySelector("[data-wave-note]"))).toBe("1 · 等第 1 波");
    const rows = [...document.querySelectorAll("[data-station]")].map((s) => s.getAttribute("data-station"));
    expect(rows).toEqual(["add-a", "add-c", "add-b"]);
    const nodeWave = (name: string) =>
      station(name).querySelector("[data-station-node]")!.closest("[data-wave-cell]")!.getAttribute("data-wave-cell");
    expect(nodeWave("add-a")).toBe("1");
    expect(nodeWave("add-c")).toBe("1");
    expect(nodeWave("add-b")).toBe("2");
    // 每列在每個波次欄各一格，圓點以外的格留白。
    expect(station("add-b").querySelectorAll("[data-wave-cell]")).toHaveLength(2);
    expect(station("add-b").querySelector('[data-wave-cell="1"]')!.children).toHaveLength(0);
  });

  it("頁首帶頁標題與宿主給的檢視切換", () => {
    view();
    expect(screen.getByRole("heading", { name: "變更" })).toBeTruthy();
    expect(screen.getByTestId("view-switch")).toBeTruthy();
  });

  // Example「站的階段文字」：站是一顆圓點，次行寫「完成數/總數 · 狀態」。
  it("站的圓點與次行依階段：外框 n/m、進度圓圈 n/m、實心已就緒、被擋的站虛線圈、變淡並寫出等誰", () => {
    view({
      changes: [
        item("add-a", 1, [0, 4]),
        item("add-c", 1, [2, 5]),
        item("add-d", 1, [6, 6]),
        item("add-b", 2, [0, 3], ["add-a"], ["add-a"]),
      ],
      next: null,
    });
    const status = (name: string) => text(station(name).querySelector("[data-station-status]"));
    const node = (name: string) => station(name).querySelector("[data-station-node]")!.getAttribute("data-station-node");
    expect(station("add-a").getAttribute("data-stage")).toBe("proposed");
    expect(node("add-a")).toBe("proposed");
    expect(status("add-a")).toBe("0/4 · 提案中");
    expect(station("add-c").getAttribute("data-stage")).toBe("in-progress");
    expect(node("add-c")).toBe("in-progress");
    expect(station("add-c").querySelector("[data-progress-ring]")).not.toBeNull();
    expect(status("add-c")).toBe("2/5 · 進行中");
    expect(station("add-d").getAttribute("data-stage")).toBe("ready");
    expect(node("add-d")).toBe("ready");
    expect(status("add-d")).toBe("6/6 · 已就緒");
    expect(node("add-b")).toBe("waiting");
    expect(status("add-b")).toBe("0/3 · 等待：add-a");
    expect(station("add-b").hasAttribute("data-blocked")).toBe(true);
    expect(text(station("add-b").querySelector("[data-station-blocked]"))).toBe("等待：add-a");
    for (const name of ["add-a", "add-c", "add-d"]) {
      expect(station(name).hasAttribute("data-blocked"), name).toBe(false);
      expect(station(name).querySelector("[data-progress-ring]") !== null, name).toBe(name === "add-c");
    }
  });

  it("已就緒圓點的勾以卡片底色畫在 stage-ready 實心圓上（不借主色底的前景色）", () => {
    view({ changes: [item("add-d", 1, [6, 6])], next: null });
    const check = station("add-d").querySelector("[data-station-node] path")!;
    expect(check.getAttribute("class")).toContain("stroke-card");
    expect(check.getAttribute("class")).not.toContain("primary");
  });

  it("名稱等於 next 的站帶「下一個」籤與光暈；next 為 null 時沒有站帶籤", () => {
    const { unmount } = view();
    expect(text(station("add-a").querySelector("[data-station-status]"))).toBe("0/4 · 下一個");
    expect(text(station("add-a").querySelector("[data-next-badge]"))).toBe("下一個");
    expect(document.querySelectorAll("[data-next-badge]")).toHaveLength(1);
    expect(station("add-a").querySelector("[data-node-halo]")).not.toBeNull();
    expect(document.querySelectorAll("[data-node-halo]")).toHaveLength(1);
    unmount();
    view({ next: null });
    expect(document.querySelectorAll("[data-next-badge]")).toHaveLength(0);
    expect(document.querySelectorAll("[data-node-halo]")).toHaveLength(0);
  });

  it("路線圖下方有圖例，說明每種圓點、尚未轉出的方塊與線", () => {
    view();
    const legend = document.querySelector("[data-roadmap-legend]")!;
    expect(legend.getAttribute("aria-label")).toBe("圖例");
    expect([...legend.querySelectorAll("[data-legend-item]")].map(text)).toEqual([
      "已就緒",
      "進行中（圈＝任務進度）",
      "提案中",
      "下一個",
      "等待前置變更",
      "尚未轉出",
      "線：前置 → 依賴者",
    ]);
  });

  it("只有尚未轉出的刀時照樣有表與圖例", () => {
    view({ changes: [], next: null, unpromotedCuts: [PANEL_CUT] });
    expect(document.querySelector("[data-roadmap-table]")).not.toBeNull();
    expect(document.querySelector("[data-roadmap-legend]")).not.toBeNull();
  });

  it("成環、空狀態與載入中沒有圖例", () => {
    // 成環時引擎不排波次：清單項都沒有 wave。
    const cycle = view({
      changes: [item("add-a", undefined, [0, 1], ["add-b"]), item("add-b", undefined, [0, 1], ["add-a"])],
      next: null,
      planError: "dependency cycle: add-a -> add-b -> add-a",
    });
    expect(document.querySelector("[data-roadmap-legend]")).toBeNull();
    cycle.unmount();
    const empty = view({ changes: [] });
    expect(document.querySelector("[data-roadmap-legend]")).toBeNull();
    empty.unmount();
    view({ loading: true });
    expect(document.querySelector("[data-roadmap-legend]")).toBeNull();
  });

  it("點站與聚焦後按 Enter 都以變更名呼叫 onOpenChange", async () => {
    const onOpenChange = vi.fn();
    view({ onOpenChange });
    fireEvent.click(station("add-b"));
    expect(onOpenChange).toHaveBeenLastCalledWith("add-b");
    station("add-c").focus();
    await userEvent.keyboard("{Enter}");
    expect(onOpenChange).toHaveBeenLastCalledWith("add-c");
    expect(onOpenChange).toHaveBeenCalledTimes(2);
  });

  it("沒有波次的變更不成為站，頁首下方一行說明（Scenario「無法排程的變更不成為站」）", () => {
    view({
      changes: [item("good-a", 1, [0, 1]), item("broken-meta", undefined, [0, 1]), item("good-b", 1, [0, 1])],
      next: null,
    });
    expect(document.querySelectorAll("[data-station]")).toHaveLength(2);
    expect(station("broken-meta")).toBeNull();
    expect(text(document.querySelector("[data-roadmap-unplaced]"))).toBe("1 個變更無法排程，只在看板顯示");
  });

  it("每個變更都排得到時沒有無法排程的說明", () => {
    view();
    expect(document.querySelector("[data-roadmap-unplaced]")).toBeNull();
  });
});

describe("RoadmapView 尚未轉出欄（需求「路線圖列出尚未轉出的刀」）", () => {
  const writeText = vi.fn<(v: string) => Promise<void>>();
  afterEach(() => {
    vi.unstubAllGlobals();
    writeText.mockReset();
  });

  it("表最右一欄是尚未轉出，每把刀一列排在站的列之下（Scenario「列出一把尚未轉出的刀」）", async () => {
    writeText.mockResolvedValue();
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    view({ unpromotedCuts: [PANEL_CUT], discussions: PANEL_DISCUSSIONS });
    const head = document.querySelector("[data-roadmap-cuts]")!;
    expect(head.parentElement!.lastElementChild).toBe(head);
    expect(text(head.querySelector("[data-cuts-title]"))).toBe("尚未轉出");
    expect(text(head.querySelector("[data-cuts-count]"))).toBe("1 刀");
    const rows = [...document.querySelectorAll("[data-station], [data-roadmap-cut]")];
    const cut = rows[rows.length - 1] as HTMLElement;
    expect(cut.hasAttribute("data-roadmap-cut")).toBe(true);
    const name = cut.querySelector("[data-cut-unpromoted]")!;
    expect(text(name)).toBe("discussion-cuts-from-engine");
    expect(name.getAttribute("title")).toBe("討論詳情頁改用引擎的刀");
    expect(text(cut.querySelector("[data-cut-head]"))).toBe("herdr-speclink-panel · cut 4");
    // 波次欄留白，虛線方塊在尚未轉出欄。
    const waveCells = [...cut.querySelectorAll("[data-wave-cell]")];
    expect(waveCells).toHaveLength(2);
    expect(waveCells.every((c) => c.children.length === 0)).toBe(true);
    expect(cut.querySelector("[data-cut-cell] [data-cut-marker]")).not.toBeNull();
    // 轉出指令以討論詳情頁同款的指令籤寫出，籤上的鈕複製它。
    const chip = cut.querySelector("[data-command-chip]")!;
    expect(text(chip)).toBe("/speclink-propose --from-discussion herdr-speclink-panel");
    fireEvent.click(within(chip as HTMLElement).getByRole("button", { name: "複製指令" }));
    await Promise.resolve();
    expect(writeText).toHaveBeenCalledWith("/speclink-propose --from-discussion herdr-speclink-panel");
  });

  it("刀的列順序與 unpromotedCuts 相同；範圍句為空字串時沒有提示", () => {
    const second: UnpromotedCutItem = { ...PANEL_CUT, discussion: "other-talk", cut: "cut 2", title: "" };
    view({ unpromotedCuts: [PANEL_CUT, second] });
    expect(text(document.querySelector("[data-cuts-count]"))).toBe("2 刀");
    const cuts = [...document.querySelectorAll("[data-roadmap-cut]")];
    expect(cuts.map((c) => text(c.querySelector("[data-cut-head]")))).toEqual([
      "herdr-speclink-panel · cut 4",
      "other-talk · cut 2",
    ]);
    expect(cuts[1].querySelector("[data-cut-unpromoted]")!.hasAttribute("title")).toBe(false);
  });

  it("討論 slug 在討論清單內時可點並開該討論（Scenario「點討論名稱開討論詳情」）", () => {
    const onOpenDiscussion = vi.fn();
    view({ unpromotedCuts: [PANEL_CUT], discussions: PANEL_DISCUSSIONS, onOpenDiscussion });
    fireEvent.click(screen.getByRole("button", { name: "herdr-speclink-panel" }));
    expect(onOpenDiscussion).toHaveBeenCalledWith("herdr-speclink-panel");
  });

  it("討論 slug 不在討論清單內時是不可點的文字", () => {
    view({ unpromotedCuts: [PANEL_CUT] });
    expect(screen.queryByRole("button", { name: "herdr-speclink-panel" })).toBeNull();
    expect(text(document.querySelector("[data-cut-head]"))).toBe("herdr-speclink-panel · cut 4");
  });

  it("unpromotedCuts 為空時沒有這一欄與刀的列（Scenario「全部刀都已轉出時沒有這一欄」）", () => {
    view();
    expect(document.querySelector("[data-roadmap-cuts]")).toBeNull();
    expect(document.querySelector("[data-roadmap-cut]")).toBeNull();
    expect(station("add-a").querySelector("[data-cut-cell]")).toBeNull();
  });
});

describe("RoadmapView 成環、空狀態與載入中（需求「路線圖的成環與空狀態」）", () => {
  it("planError 非空時沒有波次欄與線，顯示成環提示與引擎訊息（Scenario「依賴成環」）", () => {
    view({
      changes: [item("add-a", undefined, [0, 1], ["add-b"]), item("add-b", undefined, [0, 1], ["add-a"])],
      next: null,
      planError: "dependency cycle: add-a -> add-b -> add-a",
    });
    expect(document.querySelector("[data-roadmap-table]")).toBeNull();
    expect(document.querySelector("[data-roadmap-edge]")).toBeNull();
    expect(text(screen.getByRole("note"))).toBe("依賴成環：dependency cycle: add-a -> add-b -> add-a");
    expect(document.querySelector("[data-roadmap-unplaced]")).toBeNull();
    expect(screen.queryByText("沒有進行中的變更")).toBeNull();
  });

  it("沒有站也沒有刀時顯示「沒有進行中的變更」（Scenario「沒有進行中的變更」）", () => {
    view({ changes: [], next: null });
    expect(screen.getByText("沒有進行中的變更")).toBeTruthy();
    expect(document.querySelector("[data-roadmap-wave]")).toBeNull();
  });

  it("只有尚未轉出的刀時不顯示空狀態", () => {
    view({ changes: [], next: null, unpromotedCuts: [PANEL_CUT] });
    expect(screen.queryByText("沒有進行中的變更")).toBeNull();
    expect(document.querySelector("[data-roadmap-cuts]")).not.toBeNull();
  });

  it("全部變更都無法排程時只留頁首下方的說明，不畫表、不顯示空狀態（Scenario「全部變更都無法排程」）", () => {
    view({ changes: [item("add-a", undefined, [0, 1]), item("add-b", undefined, [0, 2])], next: null });
    expect(text(document.querySelector("[data-roadmap-unplaced]"))).toBe("2 個變更無法排程，只在看板顯示");
    expect(screen.queryByText("沒有進行中的變更")).toBeNull();
    expect(document.querySelector("[data-roadmap-table]")).toBeNull();
    expect(document.querySelector("[data-roadmap-legend]")).toBeNull();
  });

  it("首訪載入失敗時顯示失敗提示，不落回空狀態", () => {
    view({ changes: [], next: null, loadFailed: true });
    expect(screen.getByTestId("column-load-failed")).toBeTruthy();
    expect(screen.queryByText("沒有進行中的變更")).toBeNull();
    expect(document.querySelector("[data-roadmap-legend]")).toBeNull();
  });

  it("載入中呈現佔位卡、不顯示空狀態", () => {
    view({ changes: [], next: null, loading: true });
    expect(document.querySelector('[aria-busy="true"]')).not.toBeNull();
    expect(screen.queryByText("沒有進行中的變更")).toBeNull();
  });
});

describe("RoadmapView 依賴線與路線高亮（需求「路線圖畫出依賴線並亮起路線」）", () => {
  // Scenario「停在中間的站亮起整條路線」：add-b depends_on add-a、add-c depends_on add-b、
  // add-x 與三者無依賴；另加 add-y→add-z 一條路線外的線。
  const ROUTE: ChangeItem[] = [
    item("add-a", 1, [0, 1]),
    item("add-x", 1, [0, 1]),
    item("add-y", 1, [0, 1]),
    item("add-b", 2, [0, 1], ["add-a"], ["add-a"]),
    item("add-z", 2, [0, 1], ["add-y"], ["add-y"]),
    item("add-c", 3, [0, 1], ["add-b"], ["add-b"]),
  ];

  function edge(key: string): Element | null {
    return document.querySelector(`[data-roadmap-edge="${key}"]`);
  }

  function expectRouteOfAddB() {
    expect(dimmedStations().sort()).toEqual(["add-x", "add-y", "add-z"]);
    for (const key of ["add-a→add-b", "add-b→add-c"]) {
      expect(edge(key)!.hasAttribute("data-active"), key).toBe(true);
      expect(edge(key)!.hasAttribute("data-dimmed"), key).toBe(false);
    }
    expect(edge("add-y→add-z")!.hasAttribute("data-dimmed")).toBe(true);
    expect(edge("add-y→add-z")!.hasAttribute("data-active")).toBe(false);
  }

  function expectNothingHighlighted() {
    expect(document.querySelectorAll("[data-dimmed]")).toHaveLength(0);
    expect(document.querySelectorAll("[data-active]")).toHaveLength(0);
  }

  it("每條兩端都在路線圖上的依賴畫一條線", () => {
    view({ changes: ROUTE, next: null });
    const keys = [...document.querySelectorAll("[data-roadmap-edge]")].map((p) => p.getAttribute("data-roadmap-edge"));
    expect(keys.sort()).toEqual(["add-a→add-b", "add-b→add-c", "add-y→add-z"]);
    for (const path of document.querySelectorAll("[data-roadmap-edge]")) {
      expect(path.tagName.toLowerCase()).toBe("path");
      expect(path.closest("svg")!.getAttribute("class")).toContain("pointer-events-none");
    }
  });

  // 版面替身：每個波次欄 88px、變更欄 200px，第 i 列的圓心高度 40 + 48i；畫布在原點。
  function stubLayout() {
    let ready = true;
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
      const rect = (left: number, top: number, size: number) =>
        ({ left, top, right: left + size, bottom: top + size, width: size, height: size, x: left, y: top }) as DOMRect;
      if (!ready || !this.matches("[data-station-node]")) return rect(0, 0, 0);
      const cell = this.closest("[data-wave-cell]")!;
      const column = [...cell.parentElement!.querySelectorAll("[data-wave-cell]")].indexOf(cell);
      const row = [...document.querySelectorAll("[data-station]")].indexOf(this.closest("[data-station]")!);
      return rect(200 + column * 88 + 44 - 16, 40 + row * 48 - 16, 32);
    });
    return {
      hide: () => (ready = false),
      show: () => (ready = true),
    };
  }

  /** 折線直線段的 x（路徑裡第一個 Q 的控制點）；還沒量到位置、畫成一條橫線時為 NaN。 */
  function verticalX(key: string): number {
    const match = / Q (\S+) /.exec(edge(key)!.getAttribute("d")!);
    return match ? Number(match[1]) : NaN;
  }

  // add-c 依賴 add-a 與 add-b：add-a→add-c 跨過第 2 波。
  const SKIP: ChangeItem[] = [
    item("add-a", 1, [0, 1]),
    item("add-b", 2, [0, 1], ["add-a"], ["add-a"]),
    item("add-c", 3, [0, 1], ["add-a", "add-b"], ["add-a", "add-b"]),
  ];

  it("直線段走在依賴者所在波次欄的左邊界，跨波的線不經過中間那一波的圓點", () => {
    stubLayout();
    view({ changes: SKIP, next: null });
    // 第 2 波欄左邊界 288、第 3 波欄左邊界 376；同一條邊界上的兩個前置站錯開 6px。
    expect(verticalX("add-a→add-b")).toBe(288);
    expect(verticalX("add-a→add-c")).toBe(373);
    expect(verticalX("add-b→add-c")).toBe(379);
    vi.restoreAllMocks();
  });

  it("畫布尺寸一變就同步重量，切回路線圖的第一格畫面已是新座標", () => {
    let notify: (() => void) | undefined;
    vi.stubGlobal(
      "ResizeObserver",
      class {
        constructor(callback: () => void) {
          notify = callback;
        }
        observe() {}
        disconnect() {}
      },
    );
    const layout = stubLayout();
    layout.hide();
    view({ changes: SKIP, next: null });
    expect(verticalX("add-a→add-b")).not.toBe(288);
    layout.show();
    // act 內一般的 state 更新要等 act 結束才畫；同步重量則在回呼返回前就畫好。
    act(() => {
      notify!();
      expect(verticalX("add-a→add-b")).toBe(288);
    });
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it("滑鼠停在 add-b：路線外的站與線變淡、路線上的線強調；移出後恢復", () => {
    view({ changes: ROUTE, next: null });
    expectNothingHighlighted();
    fireEvent.mouseEnter(station("add-b"));
    expectRouteOfAddB();
    fireEvent.mouseLeave(station("add-b"));
    expectNothingHighlighted();
  });

  it("焦點落在 add-a 時同樣亮起整條路線，失焦後恢復", () => {
    view({ changes: ROUTE, next: null });
    fireEvent.focus(station("add-a"));
    expectRouteOfAddB();
    fireEvent.blur(station("add-a"));
    expectNothingHighlighted();
  });

  it("滑鼠移出但焦點仍在站上時維持焦點的路線", () => {
    view({ changes: ROUTE, next: null });
    fireEvent.focus(station("add-a"));
    fireEvent.mouseEnter(station("add-x"));
    expect(dimmedStations().sort()).toEqual(["add-a", "add-b", "add-c", "add-y", "add-z"]);
    fireEvent.mouseLeave(station("add-x"));
    expectRouteOfAddB();
  });

  it("高亮不呼叫任何回呼", () => {
    const onOpenChange = vi.fn();
    view({ changes: ROUTE, next: null, onOpenChange });
    fireEvent.mouseEnter(station("add-b"));
    fireEvent.focus(station("add-c"));
    expect(onOpenChange).not.toHaveBeenCalled();
  });
});

// spec herd-roadmap（restyle-herd-project-view design D5）：宿主可以在每一列放動作，畫在變更那一欄的右邊。
// 都省略時，路線圖和加上這些位置之前相同，由上面每一條測試守住。
describe("RoadmapView 列上的動作（renderStationAction、renderCutAction、headerAction）", () => {
  const actionCells = () => [...document.querySelectorAll<HTMLElement>("[data-roadmap-action]")];
  const rowOf = (name: string) => station(name).closest<HTMLElement>("[data-roadmap-row]")!;

  function withActions({
    onOpenChange = vi.fn(),
    onAct = vi.fn(),
    changes = TWO_WAVES,
    cuts = [PANEL_CUT],
  }: { onOpenChange?: (name: string) => void; onAct?: (name: string) => void; changes?: ChangeItem[]; cuts?: UnpromotedCutItem[] } = {}) {
    return render(
      <RoadmapView
        title="變更"
        description="說明"
        changes={changes}
        next={null}
        unpromotedCuts={cuts}
        planError={null}
        discussions={PANEL_DISCUSSIONS}
        onOpenChange={onOpenChange}
        onOpenDiscussion={vi.fn()}
        viewSwitch={<span data-testid="view-switch" />}
        headerAction={<button type="button">全部開工</button>}
        renderStationAction={(name) => <button onClick={() => onAct(name)}>{`開工 ${name}`}</button>}
        renderCutAction={(cut) => <button onClick={() => onAct(cut.cut)}>{`寫 ${cut.cut}`}</button>}
      />,
    );
  }

  it("都沒有給：沒有動作與外框，一列就是一整顆按鈕", () => {
    view({ unpromotedCuts: [PANEL_CUT] });
    expect(document.querySelector("[data-roadmap-action], [data-roadmap-row]")).toBeNull();
    const table = document.querySelector<HTMLElement>("[data-roadmap-table]")!;
    expect(station("add-a").parentElement).toBe(table);
    expect(table.className).toContain("overflow-hidden");
    // 尚未轉出的刀：變更那一欄只有一層。
    const cut = document.querySelector("[data-roadmap-cut]")!;
    expect(cut.firstElementChild!.className).toBe("flex min-w-0 flex-col gap-0.5 px-3 py-2");
    expect(cut.querySelector("[data-cut-unpromoted]")!.parentElement).toBe(cut.firstElementChild);
    // 200（變更）＋ 2 × 88（波次）＋ 80（尚未轉出）＋ 2（外框）。
    expect(table.parentElement!.style.minWidth).toBe("458px");
  });

  it("有給：動作在變更那一欄的右邊、列的按鈕外面；欄頭沒有多一欄，變更欄最窄 420", () => {
    withActions();
    expect(actionCells().map(text)).toEqual(["開工 add-a", "開工 add-c", "開工 add-b", "寫 cut 4"]);
    for (const name of ["add-a", "add-c", "add-b"]) {
      expect(station(name).querySelector("button"), name).toBeNull();
      const action = within(rowOf(name)).getByRole("button", { name: `開工 ${name}` }).closest("[data-roadmap-action]")!;
      expect(station(name).nextElementSibling, name).toBe(action);
      // 變更那一欄是列的第一格，後面接波次欄。
      expect(station(name).parentElement, name).toBe(rowOf(name).firstElementChild);
      expect(rowOf(name).children[1].getAttribute("data-wave-cell"), name).toBe("1");
      expect(rowOf(name).querySelector("[data-station-node]"), name).not.toBeNull();
    }
    const head = document.querySelector<HTMLElement>("[data-roadmap-head]")!;
    expect(head.lastElementChild!.hasAttribute("data-roadmap-cuts")).toBe(true);
    expect(head.style.gridTemplateColumns).toContain("minmax(420px, 1fr)");
    // 420（變更）＋ 2 × 88（波次）＋ 80（尚未轉出）＋ 2（外框）。
    expect(document.querySelector<HTMLElement>("[data-roadmap-table]")!.parentElement!.style.minWidth).toBe("678px");
  });

  it("沒有動作可以做的列不留空位", () => {
    render(
      <RoadmapView
        title="變更"
        changes={TWO_WAVES}
        next={null}
        unpromotedCuts={[]}
        planError={null}
        discussions={PANEL_DISCUSSIONS}
        onOpenChange={vi.fn()}
        onOpenDiscussion={vi.fn()}
        renderStationAction={(name) => (name === "add-a" ? <button>開工</button> : null)}
      />,
    );
    expect(rowOf("add-a").querySelector("[data-roadmap-action]")).not.toBeNull();
    expect(rowOf("add-b").querySelector("[data-roadmap-action]")).toBeNull();
  });

  it("整列都打開那一列：名稱的按鈕撐滿整列，動作疊在它上面", () => {
    withActions();
    expect(rowOf("add-b").className.split(" ")).toContain("relative");
    expect(station("add-b").className.split(" ")).toEqual(expect.arrayContaining(["after:absolute", "after:inset-0"]));
    const [overlay, above] = [/after:z-\[(\d+)\]/.exec(station("add-b").className)!, /(?:^| )z-\[(\d+)\]/.exec(actionCells()[2].className)!];
    expect(Number(above[1])).toBeGreaterThan(Number(overlay[1]));
  });

  it("點動作、在動作上按鍵：只做那個動作，不開啟那一列", async () => {
    const [onOpenChange, onAct] = [vi.fn(), vi.fn()];
    withActions({ onOpenChange, onAct });
    await userEvent.click(screen.getByRole("button", { name: "開工 add-b" }));
    await userEvent.keyboard("{Enter}");
    expect(onAct.mock.calls).toEqual([["add-b"], ["add-b"]]);
    expect(onOpenChange).not.toHaveBeenCalled();
    await userEvent.click(station("add-b"));
    expect(onOpenChange.mock.calls).toEqual([["add-b"]]);
  });

  it("停在動作上、焦點在動作上：亮起那一列的路線；按下之後仍然亮著", async () => {
    withActions();
    const start = screen.getByRole("button", { name: "開工 add-b" });
    await userEvent.hover(start);
    expect(dimmedStations()).toEqual(["add-c"]);
    await userEvent.click(start);
    await userEvent.unhover(start);
    expect(dimmedStations()).toEqual(["add-c"]);
    act(() => start.blur());
    expect(dimmedStations()).toEqual([]);
  });

  it("有焦點的動作被換掉（按了開工，按鈕變成一行字）：瀏覽器不發 blur，路線也恢復", async () => {
    const rowsWhen = (started: boolean) => (
      <RoadmapView
        title="變更"
        description="說明"
        changes={TWO_WAVES}
        next={null}
        unpromotedCuts={[]}
        planError={null}
        discussions={PANEL_DISCUSSIONS}
        onOpenChange={vi.fn()}
        onOpenDiscussion={vi.fn()}
        viewSwitch={null}
        renderStationAction={(name) => (started && name === "add-b" ? <span>t1</span> : <button>{`開工 ${name}`}</button>)}
      />
    );
    const { rerender } = render(rowsWhen(false));
    act(() => screen.getByRole("button", { name: "開工 add-b" }).focus());
    expect(dimmedStations()).toEqual(["add-c"]);
    rerender(rowsWhen(false));
    expect(dimmedStations()).toEqual(["add-c"]);
    rerender(rowsWhen(true));
    expect(dimmedStations()).toEqual([]);
  });

  it("給了刀的動作時，那一列不再顯示要複製的指令；其他內容不變", () => {
    withActions();
    const cut = document.querySelector<HTMLElement>("[data-roadmap-cut]")!;
    expect(cut.querySelector("[data-command-chip]")).toBeNull();
    expect(text(cut.querySelector("[data-cut-unpromoted]"))).toBe("discussion-cuts-from-engine");
    expect(text(cut.querySelector("[data-cut-head]"))).toBe("herdr-speclink-panel · cut 4");
    expect(cut.querySelector("[data-cut-cell] [data-cut-marker]")).not.toBeNull();
  });

  it("renderStationNote 接在狀態後面，沒有說明的列不多一個分隔點", () => {
    render(
      <RoadmapView
        title="變更"
        changes={TWO_WAVES}
        next="add-a"
        unpromotedCuts={[]}
        planError={null}
        discussions={PANEL_DISCUSSIONS}
        onOpenChange={vi.fn()}
        onOpenDiscussion={vi.fn()}
        renderStationNote={(name) => (name === "add-c" ? <b>2.3 依更新時間加權</b> : null)}
      />,
    );
    const status = (name: string) => text(station(name).querySelector("[data-station-status]"));
    expect([status("add-c"), status("add-a")]).toEqual(["2/5 · 進行中 · 2.3 依更新時間加權", "0/4 · 下一個"]);
    // 只給說明時沒有動作的外框。
    expect(document.querySelector("[data-roadmap-row]")).toBeNull();
  });

  it("titleExtra 緊接在標題後面；沒有說明時標題下面沒有一行空的", () => {
    render(
      <RoadmapView
        title="變更"
        titleExtra={<span data-testid="extra" />}
        changes={TWO_WAVES}
        next={null}
        unpromotedCuts={[]}
        planError={null}
        discussions={PANEL_DISCUSSIONS}
        onOpenChange={vi.fn()}
        onOpenDiscussion={vi.fn()}
      />,
    );
    const heading = screen.getByRole("heading", { name: "變更" });
    expect(heading.nextElementSibling).toBe(screen.getByTestId("extra"));
    expect(document.querySelector("[data-page-header] p")).toBeNull();
    expect(document.querySelector("[data-page-header]")!.firstElementChild!.className).toContain("basis-auto");
  });

  it("有 titleExtra 時，成環的說明在標題列下面，標題不會移動；沒有時照舊在上面", () => {
    const roadmap = (titleExtra?: ReactNode) => (
      <RoadmapView
        title="變更"
        titleExtra={titleExtra}
        changes={[]}
        next={null}
        unpromotedCuts={[]}
        planError="a -> a"
        discussions={PANEL_DISCUSSIONS}
        onOpenChange={vi.fn()}
        onOpenDiscussion={vi.fn()}
      />
    );
    const isAbove = () =>
      Boolean(screen.getByRole("note").compareDocumentPosition(document.querySelector("[data-page-header]")!) & Node.DOCUMENT_POSITION_FOLLOWING);
    const { rerender } = render(roadmap());
    expect(isAbove()).toBe(true);
    rerender(roadmap(<span />));
    expect(isAbove()).toBe(false);
  });

  it("headerAction 在切換鈕的左邊", () => {
    withActions();
    const all = screen.getByRole("button", { name: "全部開工" });
    expect(all.compareDocumentPosition(screen.getByTestId("view-switch")) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(all.closest("[data-page-header]")).not.toBeNull();
  });

  it("headerAction 出現或消失：切換鈕是同一個，鍵盤焦點不會掉", () => {
    const withHeader = (headerAction: ReactNode) => (
      <RoadmapView
        title="變更"
        description="說明"
        changes={TWO_WAVES}
        next={null}
        unpromotedCuts={[]}
        planError={null}
        discussions={PANEL_DISCUSSIONS}
        onOpenChange={vi.fn()}
        onOpenDiscussion={vi.fn()}
        viewSwitch={<button>路線圖</button>}
        headerAction={headerAction}
      />
    );
    const { rerender } = render(withHeader(false));
    const focused = () => document.activeElement!.textContent;
    act(() => screen.getByRole("button", { name: "路線圖" }).focus());
    rerender(withHeader(<button>全部開工</button>));
    expect(focused()).toBe("路線圖");
    rerender(withHeader(false));
    expect(focused()).toBe("路線圖");
  });

  it("一列變高、另一列變矮，整張表一樣高時，線也重新量測", () => {
    // 動作在兩列之間換位置時，表的大小不變；只看表的大小會畫在舊的位置。
    const watched = new Map<Element, () => void>();
    vi.stubGlobal(
      "ResizeObserver",
      class {
        constructor(private callback: () => void) {}
        observe(el: Element) {
          watched.set(el, this.callback);
        }
        disconnect() {}
      },
    );
    let tall = 0;
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
      const row = this.matches("[data-station-node]")
        ? [...document.querySelectorAll("[data-roadmap-row]")].indexOf(this.closest("[data-roadmap-row]")!)
        : 0;
      const top = this.matches("[data-station-node]") ? 40 + row * 48 + (row > 0 ? tall : 0) : 0;
      return { left: 0, top, right: 32, bottom: top + 32, width: 32, height: 32, x: 0, y: top } as DOMRect;
    });
    withActions({ cuts: [] });
    const endY = () => / V (\S+) /.exec(document.querySelector('[data-roadmap-edge="add-a→add-b"]')!.getAttribute("d")!)![1];
    const before = Number(endY());
    tall = 30;
    const cell = rowOf("add-a").querySelector("[data-station-node]")!.closest("[data-wave-cell]")!;
    act(() => watched.get(cell)!());
    expect(Number(endY()) - before).toBe(30);
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });
});

describe("BoardViewSwitch（看板頁頁首的「看板｜路線圖」切換）", () => {
  it("兩個分頁標出目前的檢視，點另一個以其值呼叫 onChange", async () => {
    const onChange = vi.fn();
    render(<BoardViewSwitch value="cards" onChange={onChange} />);
    expect(screen.getByRole("tablist", { name: "看板檢視" })).toBeTruthy();
    expect(screen.getByRole("tab", { name: "看板" }).getAttribute("aria-selected")).toBe("true");
    expect(screen.getByRole("tab", { name: "路線圖" }).getAttribute("aria-selected")).toBe("false");
    await userEvent.click(screen.getByRole("tab", { name: "路線圖" }));
    expect(onChange).toHaveBeenCalledWith("roadmap");
  });

  it("兩種檢視由宿主自己畫：分頁不指向不存在的內容", () => {
    render(<BoardViewSwitch value="cards" onChange={vi.fn()} />);
    for (const tab of screen.getAllByRole("tab")) expect(tab.hasAttribute("aria-controls")).toBe(false);
  });

  it("沒有給 extra 時只有兩個分頁", () => {
    render(<BoardViewSwitch value="roadmap" onChange={vi.fn()} />);
    expect(screen.getAllByRole("tab").map(text)).toEqual(["看板", "路線圖"]);
  });

  it("extra 畫在最右邊，帶數字；點它以它的值呼叫 onChange", async () => {
    const onChange = vi.fn();
    const extra = { value: "checks", label: "手動驗收", count: 2 } as const;
    const { rerender } = render(<BoardViewSwitch value="cards" onChange={onChange} extra={extra} />);
    expect(screen.getAllByRole("tab").map(text)).toEqual(["看板", "路線圖", "手動驗收2"]);
    const tab = screen.getByRole("tab", { name: "手動驗收 2" });
    expect([tab.getAttribute("aria-selected"), tab.hasAttribute("aria-controls")]).toEqual(["false", false]);
    await userEvent.click(tab);
    expect(onChange).toHaveBeenCalledWith("checks");

    rerender(<BoardViewSwitch value="checks" onChange={onChange} extra={{ ...extra, count: undefined }} />);
    expect(screen.getByRole("tab", { name: "手動驗收" }).getAttribute("aria-selected")).toBe("true");
  });

  // restyle-herd-project-view design D2：接在標題後面的那一組，Speclink Herd 用。
  it("variant=views：高 34、每一種都有圖示，多加的那一種的數字是待手動的顏色", () => {
    const extra = { value: "checks", label: "手動驗收", count: 2, icon: Hand } as const;
    render(<BoardViewSwitch variant="views" value="cards" onChange={vi.fn()} extra={extra} />);
    const list = screen.getByRole("tablist", { name: "看板檢視" });
    expect(list.parentElement!.className.split(/\s+/)).toContain("h-[34px]");
    expect(screen.getAllByRole("tab").map((tab) => tab.querySelector("svg")?.getAttribute("class"))).toEqual([
      expect.stringContaining("lucide-columns-3"),
      expect.stringContaining("lucide-route"),
      expect.stringContaining("lucide-hand"),
    ]);
    expect(screen.getByRole("tab", { name: "手動驗收 2" }).querySelector("[data-tab-count]")!.className).toContain("bg-status-manual/10");
  });

  it("沒有給 variant 時沒有圖示，外框和計數籤和以前相同", () => {
    render(<BoardViewSwitch value="cards" onChange={vi.fn()} extra={{ value: "checks", label: "手動驗收", count: 2 }} />);
    const list = screen.getByRole("tablist", { name: "看板檢視" });
    expect(list.querySelector("svg")).toBeNull();
    expect(list.parentElement!.className).toBe("flex items-center w-auto h-7 rounded-lg bg-muted p-0.5");
    expect(list.parentElement!.parentElement!.className).toBe("flex h-8 items-center");
    expect(screen.getByRole("tab", { name: "手動驗收 2" }).querySelector("[data-tab-count]")!.className).toContain("bg-muted");
  });
});
