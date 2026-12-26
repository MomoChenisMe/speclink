import { describe, it, expect, vi } from "vitest";
import { render as rtlRender, screen, fireEvent, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactElement, ReactNode } from "react";

import { I18nProvider } from "../i18n";

// 既有中文斷言包 I18nProvider locale zh-TW 後照舊斷言（i18n 抽 key 的回歸保護）。
const zhWrapper = ({ children }: { children: ReactNode }) => (
  <I18nProvider locale="zh-TW">{children}</I18nProvider>
);
function render(ui: ReactElement) {
  return rtlRender(ui, { wrapper: zhWrapper });
}

// 捕捉 DndContext 的接線 props（onDragStart/onDragEnd）——jsdom 無法模擬真實
// pointer 拖曳手勢，改直接驅動接線回呼驗證落點渲染與 archived 分支守門；
// 元件本身仍以原 DndContext 渲染，既有測試不受影響。
const captured = vi.hoisted(() => ({ dnd: null as any, overlayChildren: false }));
vi.mock("@dnd-kit/core", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@dnd-kit/core")>();
  const Wrapped = (props: any) => {
    captured.dnd = props;
    return <actual.DndContext {...props} />;
  };
  // DragOverlay 只在 dnd-kit 內部 active 存在時渲染子節點；直接驅動回呼的測試要看浮動卡時
  // 打開 overlayChildren，改為原樣渲染子節點（預設關閉，其餘測試照舊）。
  const Overlay = (props: any) =>
    captured.overlayChildren ? <div data-drag-overlay>{props.children}</div> : <actual.DragOverlay {...props} />;
  return { ...actual, DndContext: Wrapped, DragOverlay: Overlay };
});

import { act } from "@testing-library/react";

import { ChangeCard } from "../components/ChangeCard";
import { KanbanBoard, DRAG_ACTIVATION_DISTANCE } from "../components/KanbanBoard";
import { archiveZoneVisible, cardDndId, invalidDropTargets, resolveCardDrop, type ColumnCards } from "../boardDnd";
import { parseTasks } from "../tasks";
import { SEMANTIC_TONE } from "../tone";
import type { ChangeItem, DiscussionLists } from "../adapter";

const changes: ChangeItem[] = [
  // 欄位由生命週期標記驅動——全完成＝已就緒 ＞ started_at 或任務完成數>0＝進行中
  // ＞ 其餘＝提案中（剛 propose 完、全未勾、未開工）。
  { name: "proposing-x", status: "in-progress", totalTasks: 28, completedTasks: 0 },
  { name: "working-y", status: "in-progress", totalTasks: 10, completedTasks: 4, startedAt: "2026-07-06" },
  // 無章有進度（手改 tasks.md / agent 直改 / git pull 等繞道）——派生管顯示。
  { name: "progressed-w", status: "in-progress", totalTasks: 14, completedTasks: 2 },
  { name: "ready-z", status: "done", totalTasks: 5, completedTasks: 5 },
];

function column(id: string): HTMLElement {
  return document.querySelector(`[data-column="${id}"]`) as HTMLElement;
}

describe("KanbanBoard 生命週期四欄色相（spec「生命週期四欄各一色相」「看板欄與卡片的容器外觀」；design D1）", () => {
  it.each([
    ["proposed", "lucide-lightbulb"],
    ["in-progress", "lucide-hammer"],
    ["ready", "lucide-circle-check-big"],
  ])("%s 欄的圖示是 %s", (stage, glyph) => {
    render(<KanbanBoard changes={changes} />);
    expect(column(stage).querySelector("h2")!.parentElement!.querySelector("svg")!.classList).toContain(glyph);
  });

  it("三欄為白底細框圓角容器：首子節點為 bg-stage-* 色相條、標頭白底、欄名不全大寫；圖示與計數徽章取各自 stage token", () => {
    render(<KanbanBoard changes={changes} />);
    for (const stage of ["proposed", "in-progress", "ready"] as const) {
      const token = `stage-${stage}`;
      const col = column(stage);
      const cls = col.className.split(/\s+/);
      expect(cls).toContain("rounded-2xl");
      expect(cls).toContain("bg-sidebar");
      expect(cls).toContain("border");
      // 欄不再以 border-t-4 當色條：第一個子節點是 3px 色相條，取 STAGE_BAR 的純 bg-stage-*。
      expect(cls.some((c) => c.startsWith("border-t-"))).toBe(false);
      expect(col.firstElementChild!.className).toContain(`bg-${token}`);
      const heading = col.querySelector("h2")!;
      expect(heading.className).not.toContain("uppercase");
      expect(heading.parentElement!.className).toContain("bg-card");
      const icon = heading.previousElementSibling as Element;
      expect(icon.getAttribute("class")).toContain(`text-${token}`);
      expect(within(col).getByTestId("column-count").className).toContain(token);
    }
  });

  it("欄列為等寬 grid：有討論欄四欄、無討論欄三欄", () => {
    const row = () => column("proposed").parentElement as HTMLElement;
    const { unmount } = render(<KanbanBoard changes={changes} discussions={{ active: [], archived: [] }} />);
    expect(row().className).toContain("grid-cols-[repeat(4,minmax(220px,1fr))]");
    expect(row().className).not.toContain("safe_center");
    unmount();
    render(<KanbanBoard changes={changes} />);
    expect(row().className).toContain("grid-cols-[repeat(3,minmax(220px,1fr))]");
  });

  it("零卡且非載入中的欄於卡片區置中顯示空文案", () => {
    render(<KanbanBoard changes={[]} />);
    const empty = within(column("proposed")).getByText("沒有提案中的變更");
    expect(empty.className).toContain("text-center");
    expect(empty.className).toContain("text-muted-foreground");
    expect(within(column("in-progress")).getByText("沒有進行中的變更")).toBeTruthy();
    expect(within(column("ready")).getByText("沒有已就緒的變更")).toBeTruthy();
  });

  it("搜尋無命中時三欄各顯示空文案（spec「空欄顯示置中灰字」）", () => {
    render(<KanbanBoard changes={changes} query="zzz-no-match" onQuery={vi.fn()} />);
    expect(within(column("proposed")).getByText("沒有提案中的變更")).toBeTruthy();
    expect(within(column("in-progress")).getByText("沒有進行中的變更")).toBeTruthy();
    expect(within(column("ready")).getByText("沒有已就緒的變更")).toBeTruthy();
  });

  it("已就緒零卡且搜尋使進行中無命中：兩欄各顯示空文案、計數為 0（spec「空欄顯示置中灰字」）", () => {
    const noReady = changes.filter((c) => c.name !== "ready-z");
    render(<KanbanBoard changes={noReady} query="proposing" onQuery={vi.fn()} />);
    const count = (id: string) => within(column(id)).getByTestId("column-count").textContent;
    expect(within(column("ready")).getByText("沒有已就緒的變更")).toBeTruthy();
    expect(within(column("in-progress")).getByText("沒有進行中的變更")).toBeTruthy();
    expect(count("ready")).toBe("0");
    expect(count("in-progress")).toBe("0");
    // 有命中的欄照常顯示卡片、不出空文案。
    expect(column("proposed").querySelector('[data-change="proposing-x"]')).toBeTruthy();
    expect(within(column("proposed")).queryByText("沒有提案中的變更")).toBeNull();
  });

  it("有卡片的欄、載入中與載入失敗的欄都不顯示空文案", () => {
    const { unmount } = render(<KanbanBoard changes={changes} />);
    expect(screen.queryByText("沒有提案中的變更")).toBeNull();
    expect(screen.queryByText("沒有已就緒的變更")).toBeNull();
    unmount();
    const r2 = render(<KanbanBoard changes={[]} loading />);
    expect(screen.queryByText("沒有提案中的變更")).toBeNull();
    r2.unmount();
    render(<KanbanBoard changes={[]} loadFailed />);
    expect(screen.queryByText("沒有提案中的變更")).toBeNull();
  });

  it("en 空文案", () => {
    rtlRender(
      <I18nProvider locale="en">
        <KanbanBoard changes={[]} />
      </I18nProvider>,
    );
    expect(screen.getByText("No proposed changes")).toBeTruthy();
    expect(screen.getByText("No changes in progress")).toBeTruthy();
    expect(screen.getByText("No ready changes")).toBeTruthy();
  });

  it("變更卡與討論卡為容器內小卡（nested＋interactive）：12px 圓角、無陰影", () => {
    render(
      <KanbanBoard
        changes={changes}
        discussions={{
          active: [{ slug: "d1", topic: "D1", status: "open", rounds: 1, created: "2026-10-08", promotedTo: [] }],
          archived: [],
        }}
      />,
    );
    for (const card of [
      document.querySelector('[data-change="working-y"]')!,
      document.querySelector('[data-discussion="d1"]')!,
    ]) {
      const cls = card.className.split(/\s+/);
      expect(cls).toContain("rounded-xl");
      expect(cls.some((c) => c.includes("shadow"))).toBe(false);
      expect(cls.some((c) => c.startsWith("hover:bg-"))).toBe(true);
    }
  });

  it("卡片波次章隨所在欄色相，與欄計數徽章同色", () => {
    const waved: ChangeItem[] = [
      { name: "w-prop", status: "proposed", totalTasks: 3, completedTasks: 0, wave: 1 },
      { name: "w-prog", status: "in-progress", totalTasks: 3, completedTasks: 1, wave: 2 },
    ];
    render(<KanbanBoard changes={waved} />);
    const prop = within(column("proposed")).getByLabelText("第 1 波");
    const prog = within(column("in-progress")).getByLabelText("第 2 波");
    expect(prop.className).toContain("stage-proposed");
    expect(prop.className).not.toContain("stage-in-progress");
    expect(prog.className).toContain("stage-in-progress");
  });
});

describe("KanbanBoard", () => {
  it("places each change in its lifecycle column (Chinese labels, no archived column)", () => {
    render(<KanbanBoard changes={changes} />);
    expect(screen.getByText("提案中")).toBeTruthy();
    expect(screen.getByText("進行中")).toBeTruthy();
    expect(screen.getByText("已就緒")).toBeTruthy();
    expect(within(column("proposed")).getByText("proposing-x")).toBeTruthy();
    expect(within(column("in-progress")).getByText("working-y")).toBeTruthy();
    // 無 started_at 而有任務進度的卡片列於進行中欄（spec Scenario「無章而有任務進度列於進行中」）。
    expect(within(column("in-progress")).getByText("progressed-w")).toBeTruthy();
    expect(within(column("ready")).getByText("ready-z")).toBeTruthy();
    // 封存欄不在看板（拖曳時才浮現落點）
    expect(column("archived")).toBeNull();
  });

  it("欄內卡片順序＝payload 順序（spec「看板卡片順序以 board_rank 欄位為真相」：看板只按階段過濾，不排序）", () => {
    // 順序真相在引擎 plan（桌面 core 的清單 payload）；前端不得再依名稱、建立日期
    // 或修改時間重排——這裡刻意用反字典序、反日期序的 payload。
    const ordered: ChangeItem[] = [
      { name: "zeta", status: "in-progress", totalTasks: 4, completedTasks: 1, created: "2026-07-09", wave: 1 },
      { name: "alpha", status: "in-progress", totalTasks: 4, completedTasks: 1, created: "2026-07-01", wave: 2 },
      { name: "mid", status: "in-progress", totalTasks: 4, completedTasks: 1, created: "2026-07-05", wave: 2 },
    ];
    render(<KanbanBoard changes={ordered} />);
    const names = Array.from(column("in-progress").querySelectorAll("[data-change]")).map((el) =>
      el.getAttribute("data-change"),
    );
    expect(names).toEqual(["zeta", "alpha", "mid"]);
  });

  it("shows the archive button only on ready cards", () => {
    render(<KanbanBoard changes={changes} onArchive={vi.fn()} />);
    const readyCard = screen.getByText("ready-z").closest("[data-change]") as HTMLElement;
    expect(within(readyCard).getByRole("button", { name: /封存/ })).toBeTruthy();
    const workingCard = screen.getByText("working-y").closest("[data-change]") as HTMLElement;
    expect(within(workingCard).queryByRole("button", { name: /封存/ })).toBeNull();
  });

  it("fires onArchive from a ready card's archive button", () => {
    const onArchive = vi.fn();
    render(<KanbanBoard changes={changes} onArchive={onArchive} />);
    const readyCard = screen.getByText("ready-z").closest("[data-change]") as HTMLElement;
    fireEvent.click(within(readyCard).getByRole("button", { name: /封存/ }));
    expect(onArchive).toHaveBeenCalledWith("ready-z");
  });

  it("shows the revert action only on in-progress cards (spec: 退回動作僅於進行中變更出現)", () => {
    render(<KanbanBoard changes={changes} onRevert={vi.fn()} />);
    // 蓋章的進行中卡與無章有進度的派生進行中卡皆顯示。
    const workingCard = screen.getByText("working-y").closest("[data-change]") as HTMLElement;
    expect(within(workingCard).getByRole("button", { name: /退回提案中/ })).toBeTruthy();
    const progressedCard = screen.getByText("progressed-w").closest("[data-change]") as HTMLElement;
    expect(within(progressedCard).getByRole("button", { name: /退回提案中/ })).toBeTruthy();
    // 提案中與已就緒不顯示。
    const proposedCard = screen.getByText("proposing-x").closest("[data-change]") as HTMLElement;
    expect(within(proposedCard).queryByRole("button", { name: /退回提案中/ })).toBeNull();
    const readyCard = screen.getByText("ready-z").closest("[data-change]") as HTMLElement;
    expect(within(readyCard).queryByRole("button", { name: /退回提案中/ })).toBeNull();
  });

  it("fires onRevert from an in-progress card's revert button without opening the card", () => {
    const onRevert = vi.fn();
    const onOpenChange = vi.fn();
    render(<KanbanBoard changes={changes} onRevert={onRevert} onOpenChange={onOpenChange} />);
    const workingCard = screen.getByText("working-y").closest("[data-change]") as HTMLElement;
    fireEvent.click(within(workingCard).getByRole("button", { name: /退回提案中/ }));
    expect(onRevert).toHaveBeenCalledWith("working-y");
    expect(onOpenChange).not.toHaveBeenCalled();
  });

  it("clicking the action row's blank area opens the card instead of being swallowed", () => {
    const onRevert = vi.fn();
    const onArchive = vi.fn();
    const onOpenChange = vi.fn();
    render(
      <KanbanBoard changes={changes} onRevert={onRevert} onArchive={onArchive} onOpenChange={onOpenChange} />,
    );
    // 進行中卡退回鈕列：點按鈕旁空白 → 開卡、不觸發退回。
    const workingCard = screen.getByText("working-y").closest("[data-change]") as HTMLElement;
    fireEvent.click(
      within(workingCard).getByRole("button", { name: /退回提案中/ }).parentElement as HTMLElement,
    );
    expect(onOpenChange).toHaveBeenCalledWith("working-y");
    expect(onRevert).not.toHaveBeenCalled();
    // 已就緒卡封存鈕列同理。
    const readyCard = screen.getByText("ready-z").closest("[data-change]") as HTMLElement;
    fireEvent.click(
      within(readyCard).getByRole("button", { name: /封存/ }).parentElement as HTMLElement,
    );
    expect(onOpenChange).toHaveBeenCalledWith("ready-z");
    expect(onArchive).not.toHaveBeenCalled();
  });

  it("opens a change when its card body is clicked", () => {
    const onOpenChange = vi.fn();
    render(<KanbanBoard changes={changes} onOpenChange={onOpenChange} />);
    fireEvent.click(screen.getByText("working-y"));
    expect(onOpenChange).toHaveBeenCalledWith("working-y");
  });

  it("renders English strings under the en locale", () => {
    // 5.3：至少一個元件於 en 下渲染英文字串（i18n 生效的正向證明）。
    rtlRender(
      <I18nProvider locale="en">
        <KanbanBoard changes={changes} />
      </I18nProvider>,
    );
    expect(screen.getByText("Proposed")).toBeTruthy();
    expect(screen.getByText("In progress")).toBeTruthy();
    expect(screen.getByText("Ready")).toBeTruthy();
    expect(screen.queryByText("提案中")).toBeNull();
  });

  it("card copy button copies the change name without opening the card", () => {
    const onOpenChange = vi.fn();
    const writeText = vi.fn();
    Object.assign(navigator, { clipboard: { writeText } });
    render(<KanbanBoard changes={changes} onOpenChange={onOpenChange} />);
    const card = screen.getByText("working-y").closest("[data-change]") as HTMLElement;
    fireEvent.click(within(card).getByLabelText("複製名稱"));
    expect(writeText).toHaveBeenCalledWith("working-y");
    expect(onOpenChange).not.toHaveBeenCalled();
  });

  it("shows the restale badge only on cards whose change carries a restaleFrom flag", () => {
    // 「待重新反映」徽章：restaleFrom 非空的卡片顯示、為空/缺席不顯示；不影響欄位派生。
    const withFlag: ChangeItem[] = [
      { name: "stale-a", status: "in-progress", totalTasks: 4, completedTasks: 1, restaleFrom: ["alpha"] },
      { name: "fresh-b", status: "in-progress", totalTasks: 4, completedTasks: 1 },
    ];
    render(<KanbanBoard changes={withFlag} />);
    const staleCard = screen.getByText("stale-a").closest("[data-change]") as HTMLElement;
    const restale = within(staleCard).getByLabelText("待重新反映");
    expect(restale).toBeTruthy();
    // 警示語意走語意色表（深色值由 theme.css 的深色 token 承擔）。
    expect(restale.className).toContain(SEMANTIC_TONE.warning);
    const freshCard = screen.getByText("fresh-b").closest("[data-change]") as HTMLElement;
    expect(within(freshCard).queryByLabelText("待重新反映")).toBeNull();
    // 兩張皆在進行中欄——徽章與欄位歸屬正交。
    expect(within(column("in-progress")).getByText("stale-a")).toBeTruthy();
    expect(within(column("in-progress")).getByText("fresh-b")).toBeTruthy();
  });

  it("shows the worktree marker only on cards whose change is mapped to a worktree", () => {
    // spec worktree-overlay「desktop 看板的 worktree 呈現」：有映射的卡片帶標示，
    // 無映射不帶——標示與欄位歸屬正交。
    const withWorktree: ChangeItem[] = [
      {
        name: "wt-a",
        status: "in-progress",
        totalTasks: 4,
        completedTasks: 1,
        worktree: { branch: "speclink/wt-a", path: "/work/speclink.worktrees/wt-a" },
      },
      { name: "plain-b", status: "in-progress", totalTasks: 4, completedTasks: 1 },
    ];
    render(<KanbanBoard changes={withWorktree} />);
    const wtCard = screen.getByText("wt-a").closest("[data-change]") as HTMLElement;
    const marker = within(wtCard).getByLabelText("worktree");
    expect(marker).toBeTruthy();
    // spec「worktree 標示以藍呈現」：worktree 掛著＝工作正於副本進行中，屬狀態
    // 而非靜態 metadata，走「進行中」語意色，不用主色淡化。
    expect(marker.className).toContain(SEMANTIC_TONE.inProgress);
    expect(marker.className).not.toContain("text-primary/60");
    const plainCard = screen.getByText("plain-b").closest("[data-change]") as HTMLElement;
    expect(within(plainCard).queryByLabelText("worktree")).toBeNull();
    expect(within(column("in-progress")).getByText("wt-a")).toBeTruthy();
  });

  it("shows the invalid-metadata marker only on cards whose change carries metaError", () => {
    // spec「看板照常開啟並標記損壞卡」：metaError 卡帶最小 invalid 標記
    // （tooltip 載解析原因），有效卡不帶；兩張卡照常列於看板。
    const withInvalid: ChangeItem[] = [
      { name: "broken-a", status: "in-progress", totalTasks: 4, completedTasks: 1, metaError: "invalid type: sequence" },
      { name: "valid-b", status: "in-progress", totalTasks: 4, completedTasks: 1 },
    ];
    render(<KanbanBoard changes={withInvalid} />);
    const brokenCard = screen.getByText("broken-a").closest("[data-change]") as HTMLElement;
    const marker = within(brokenCard).getByLabelText("metadata 損壞");
    expect(marker).toBeTruthy();
    expect(marker.getAttribute("title")).toBeNull();
    const validCard = screen.getByText("valid-b").closest("[data-change]") as HTMLElement;
    expect(within(validCard).queryByLabelText("metadata 損壞")).toBeNull();
    expect(within(column("in-progress")).getByText("broken-a")).toBeTruthy();
  });

  it("變更卡顯示建立者首字母圓標（有 createdBy）、無則省略（D3）", () => {
    const withAuthor: ChangeItem[] = [
      { name: "auth-a", status: "in-progress", totalTasks: 4, completedTasks: 1, createdBy: "Momo Chen <momo@example.com>" },
      { name: "anon-b", status: "in-progress", totalTasks: 4, completedTasks: 1 },
    ];
    render(<KanbanBoard changes={withAuthor} />);
    const authCard = screen.getByText("auth-a").closest("[data-change]") as HTMLElement;
    const avatar = within(authCard).getByLabelText("Momo Chen <momo@example.com>");
    expect(avatar.textContent).toBe("M");
    // 建立者是靜態 metadata，走中性；主色留給連結／互動／進度。
    expect(avatar.className).toContain("bg-muted");
    expect(avatar.className).not.toContain("bg-primary");
    const anonCard = screen.getByText("anon-b").closest("[data-change]") as HTMLElement;
    expect(within(anonCard).queryByLabelText(/@/)).toBeNull();
  });

  it("已認領的變更卡顯示認領人標記，未認領的卡片不顯示（remote-claim-ownership D4）", () => {
    const claimed: ChangeItem[] = [
      { name: "held-a", status: "in-progress", totalTasks: 4, completedTasks: 1, claimedBy: "Alice <a@example.com>" },
      { name: "free-b", status: "in-progress", totalTasks: 4, completedTasks: 1 },
    ];
    render(<KanbanBoard changes={claimed} />);
    const heldCard = screen.getByText("held-a").closest("[data-change]") as HTMLElement;
    const badge = within(heldCard).getByLabelText("已由 Alice <a@example.com> 認領");
    expect(badge.textContent).toContain("A");
    const freeCard = screen.getByText("free-b").closest("[data-change]") as HTMLElement;
    expect(within(freeCard).queryByLabelText(/認領/)).toBeNull();
  });

  it("關係指示（來自討論／待重新反映）改用主題化提示，不再帶原生 title（D3）", () => {
    const rel: ChangeItem[] = [
      { name: "rel-a", status: "in-progress", totalTasks: 4, completedTasks: 1, fromDiscussions: ["alpha"], restaleFrom: ["beta"] },
    ];
    render(<KanbanBoard changes={rel} />);
    const card = screen.getByText("rel-a").closest("[data-change]") as HTMLElement;
    const from = within(card).getByLabelText("來自討論");
    const restale = within(card).getByLabelText("待重新反映");
    // shadcn Tooltip 取代原生 title——指示元件不再帶 title 屬性。
    expect(from.getAttribute("title")).toBeNull();
    expect(restale.getAttribute("title")).toBeNull();
  });
});

describe("KanbanBoard 欄標題的動作位置", () => {
  const discussions: DiscussionLists = {
    active: [{ slug: "export-format", topic: "匯出格式", status: "open", rounds: 1, created: "2026-07-01", promotedTo: [] }],
    archived: [],
  };
  const header = (id: string) => within(column(id)).getByRole("heading").parentElement!;

  it("階段欄的動作在計數左邊，討論欄的在右邊；沒給的欄和以前相同", () => {
    const plain = render(<KanbanBoard changes={changes} discussions={discussions} />);
    const before = ["discussions", "proposed", "in-progress", "ready"].map((id) => header(id).innerHTML);
    plain.unmount();

    render(
      <KanbanBoard
        changes={changes}
        discussions={discussions}
        columnActions={{ proposed: <button>全部開工</button>, discussions: <button>開始討論</button> }}
      />,
    );
    const order = (id: string, name: string) => {
      const action = within(header(id)).getByRole("button", { name });
      return action.compareDocumentPosition(within(header(id)).getByTestId("column-count"));
    };
    expect(order("proposed", "全部開工") & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(order("discussions", "開始討論") & Node.DOCUMENT_POSITION_PRECEDING).toBeTruthy();
    expect([header("in-progress").innerHTML, header("ready").innerHTML]).toEqual(before.slice(2));
    // 欄位多寬由標題列自己量，只在有動作時：量寬度的外層在舊的 WebKit 會讓拖曳中的卡片偏移，不能放在整個看板外面。
    const measured = ["discussions", "proposed", "in-progress", "ready"].filter((id) => header(id).className.includes("@container/column"));
    expect(measured).toEqual(["proposed"]);
  });

  it("載入中沒有計數時，動作仍在", () => {
    const columnActions = { discussions: <button>開始討論</button> };
    render(<KanbanBoard changes={[]} discussions={{ active: [], archived: [] }} loading columnActions={columnActions} />);
    expect(within(header("discussions")).queryByRole("button", { name: "開始討論" })).not.toBeNull();
    expect(within(header("discussions")).queryByTestId("column-count")).toBeNull();
  });
});

describe("KanbanBoard search（看板搜尋過濾卡片）", () => {
  // GIVEN 對齊 delta spec 的 Example 表：提案中欄兩張變更卡＋討論欄一張卡。
  const searchChanges: ChangeItem[] = [
    { name: "desktop-acp-agent", status: "in-progress", totalTasks: 8, completedTasks: 0, summary: "桌面版 ACP 代理" },
    { name: "web-role-views", status: "in-progress", totalTasks: 6, completedTasks: 0, summary: "情境 1 的角色檢視" },
  ];
  const searchDiscussions: DiscussionLists = {
    active: [
      { slug: "gui-auto-stamp", topic: "GUI 勾任務自動蓋開工章", status: "open", rounds: 2, created: "2026-07-06", promotedTo: [] },
    ],
    archived: [],
  };

  function renderBoard(query: string, onQuery = vi.fn()) {
    render(
      <KanbanBoard
        changes={searchChanges}
        discussions={searchDiscussions}
        query={query}
        onQuery={onQuery}
      />,
    );
    return onQuery;
  }

  function count(id: string): string {
    return within(column(id)).getByTestId("column-count").textContent ?? "";
  }

  it("renders a search input above the columns when query/onQuery are provided", () => {
    const onQuery = renderBoard("");
    const input = screen.getByPlaceholderText("搜尋看板卡片…");
    fireEvent.change(input, { target: { value: "desk" } });
    expect(onQuery).toHaveBeenCalledWith("desk");
  });

  it("renders the English search placeholder under the en locale", () => {
    // 同類搜尋輸入（已封存頁、清單）皆已 i18n 化——看板不落單（verify SUGGESTION）。
    rtlRender(
      <I18nProvider locale="en">
        <KanbanBoard changes={searchChanges} discussions={searchDiscussions} query="" onQuery={vi.fn()} />
      </I18nProvider>,
    );
    expect(screen.getByPlaceholderText("Search board cards…")).toBeTruthy();
  });

  it("does not render a search input when query is not provided", () => {
    render(<KanbanBoard changes={searchChanges} discussions={searchDiscussions} />);
    expect(screen.queryByPlaceholderText("搜尋看板卡片…")).toBeNull();
  });

  // spec Example 表逐行參數化：輸入 → 提案中欄顯示（計數）／討論欄顯示（計數）。
  // 卡片以 data-change／data-discussion 查詢——命中字段經高亮 mark 拆分（design D7），
  // 完整文字節點斷言不再適用。
  it.each([
    ["desktop", ["desktop-acp-agent"], "1", [], "0"], // 名稱子字串命中
    ["桌面", ["desktop-acp-agent"], "1", [], "0"], // 摘要命中
    [" GUI ", [], "0", ["gui-auto-stamp"], "1"], // 去頭尾空白、不分大小寫
    ["", ["desktop-acp-agent", "web-role-views"], "2", ["gui-auto-stamp"], "1"], // 清空還原全量
  ])(
    "query %j filters proposed column and discussion column per the spec example table",
    (query, proposedShown, proposedCount, discussionShown, discussionCount) => {
      renderBoard(query);
      for (const name of proposedShown) {
        expect(column("proposed").querySelector(`[data-change="${name}"]`)).toBeTruthy();
      }
      expect(column("proposed").querySelectorAll("[data-change]")).toHaveLength(proposedShown.length);
      expect(count("proposed")).toBe(proposedCount);
      for (const slug of discussionShown) {
        expect(column("discussions").querySelector(`[data-discussion="${slug}"]`)).toBeTruthy();
      }
      expect(column("discussions").querySelectorAll("[data-discussion]")).toHaveLength(discussionShown.length);
      expect(count("discussions")).toBe(discussionCount);
    },
  );

  it("matches case-insensitively and against the discussion slug", () => {
    // 需求文字：不分大小寫；討論卡以主題「與 slug」比對。
    renderBoard("gui");
    expect(column("discussions").querySelector('[data-discussion="gui-auto-stamp"]')).toBeTruthy();
    expect(count("discussions")).toBe("1");
  });

  it("matches against the discussion slug", () => {
    renderBoard("auto-stamp");
    expect(within(column("discussions")).getByText("GUI 勾任務自動蓋開工章")).toBeTruthy();
    expect(count("discussions")).toBe("1");
    expect(count("proposed")).toBe("0");
  });

  it("whitespace-only query shows everything (treated as empty)", () => {
    renderBoard("   ");
    expect(count("proposed")).toBe("2");
    expect(count("discussions")).toBe("1");
  });

  it("no match leaves empty columns with zero counts but keeps the column structure", () => {
    renderBoard("zzz-no-match");
    for (const id of ["discussions", "proposed", "in-progress", "ready"]) {
      expect(column(id)).toBeTruthy();
      expect(count(id)).toBe("0");
      expect(column(id).querySelectorAll("[data-change], [data-discussion]")).toHaveLength(0);
    }
  });
});

// spec「看板搜尋過濾卡片」Scenario「建立者篩選以識別認人」（design D2）：遠端資料的
// A（Ann／u_1）、B（Ann Lee／u_1）與討論卡 C（Ann／沒有識別）是同一個人。
describe("KanbanBoard 建立者篩選以識別認人", () => {
  it("選單只有一個「Ann」，選定後 A、B、C 三張都留下、開關鈕的啟用計數為 1", async () => {
    const user = userEvent.setup({ pointerEventsCheck: 0 });
    render(
      <KanbanBoard
        changes={[
          { name: "card-a", status: "in-progress", totalTasks: 3, completedTasks: 0, createdBy: "Ann", createdById: "u_1" },
          { name: "card-b", status: "in-progress", totalTasks: 3, completedTasks: 0, createdBy: "Ann Lee", createdById: "u_1" },
          { name: "card-x", status: "in-progress", totalTasks: 3, completedTasks: 0, createdBy: "Bob", createdById: "u_9" },
        ]}
        discussions={{
          active: [{ slug: "card-c", topic: "C", status: "open", rounds: 1, created: "2026-11-20", createdBy: "Ann", promotedTo: [] }],
          archived: [],
        }}
        query=""
        onQuery={vi.fn()}
      />,
    );
    const toggle = screen.getByRole("button", { name: "篩選" });
    fireEvent.click(toggle);
    await user.click(screen.getByLabelText("建立者"));
    const options = (await screen.findAllByRole("option")).map((o) => o.textContent);
    expect(options).toEqual(["全部", "Ann", "Bob"]);
    await user.click(screen.getByRole("option", { name: "Ann" }));
    for (const name of ["card-a", "card-b"]) {
      expect(document.querySelector(`[data-change="${name}"]`)).toBeTruthy();
    }
    expect(document.querySelector('[data-discussion="card-c"]')).toBeTruthy();
    expect(document.querySelector('[data-change="card-x"]')).toBeNull();
    expect(toggle.textContent).toContain("1");
  });

  // 審查 Round 1 的必修：重載後歸屬鍵可能改變，選定的人要跟著走；人不見了就清掉這個維度。
  it("重載後選定的名稱併進一個識別時篩選跟著那個人；那個人不見時清掉建立者篩選", async () => {
    const user = userEvent.setup({ pointerEventsCheck: 0 });
    const card = (name: string, createdBy: string, createdById?: string): ChangeItem => ({
      name, status: "in-progress", totalTasks: 3, completedTasks: 0, createdBy, createdById,
    });
    const board = (changes: ChangeItem[]) => <KanbanBoard changes={changes} query="" onQuery={vi.fn()} />;
    const { rerender } = render(board([card("old-c", "Ann"), card("bob-x", "Bob")]));
    const toggle = screen.getByRole("button", { name: "篩選" });
    fireEvent.click(toggle);
    await user.click(screen.getByLabelText("建立者"));
    await user.click(screen.getByRole("option", { name: "Ann" }));
    expect(document.querySelector('[data-change="bob-x"]')).toBeNull();

    rerender(board([card("old-c", "Ann"), card("new-a", "Ann", "u_1"), card("bob-x", "Bob")]));
    for (const name of ["old-c", "new-a"]) expect(document.querySelector(`[data-change="${name}"]`)).toBeTruthy();
    expect(document.querySelector('[data-change="bob-x"]')).toBeNull();
    expect(screen.getByLabelText("建立者").textContent).toBe("Ann");
    expect(toggle.textContent).toContain("1");

    rerender(board([card("bob-x", "Bob")]));
    expect(document.querySelector('[data-change="bob-x"]')).toBeTruthy();
    expect(screen.getByLabelText("建立者").textContent).toBe("全部");
    expect(toggle.textContent).not.toContain("1");
  });
});

// desktop-app「看板頁的頁標題區」（design D6）：title 選配；提供時搜尋與篩選落在標題同一列右端。
describe("KanbanBoard 頁標題區", () => {
  it("傳 title 時出現 h2 標題與說明，搜尋輸入在同一列", () => {
    render(
      <KanbanBoard
        changes={changes}
        query=""
        onQuery={vi.fn()}
        title="變更"
        description="依生命週期分欄。"
      />,
    );
    const heading = screen.getByRole("heading", { level: 2, name: "變更" });
    const header = heading.closest("[data-page-header]") as HTMLElement;
    expect(within(header).getByText("依生命週期分欄。")).toBeTruthy();
    expect(within(header).getByPlaceholderText("搜尋看板卡片…")).toBeTruthy();
  });

  it("不傳 title 時無頁標題區，搜尋列照舊", () => {
    render(<KanbanBoard changes={changes} query="" onQuery={vi.fn()} />);
    expect(screen.queryByRole("heading", { name: "變更" })).toBeNull();
    expect(document.querySelector("[data-page-header]")).toBeNull();
    expect(screen.getByPlaceholderText("搜尋看板卡片…")).toBeTruthy();
  });
});

describe("KanbanBoard 拖排（design D6）", () => {
  // 每欄可見卡的識別碼（視覺序）——resolveCardDrop 的輸入形狀。
  const cols: ColumnCards[] = [
    { kind: "discussion", ids: ["d-one", "d-two"] },
    { kind: "change", ids: ["a", "b", "c"] },
    { kind: "change", ids: ["x"] },
  ];

  // dragEnd 落點解析：同欄放開 → 以 arrayMove 後的相鄰卡為 prevId/nextId。
  it.each([
    ["c", "a", null, "a"], // 拖到欄頂：prev=null
    ["a", "b", "b", "c"], // 向下一格：插於 b、c 之間
    ["a", "c", "c", null], // 拖到欄底：next=null
  ])(
    "same-column drop of %s over %s resolves prev=%s next=%s",
    (active, over, prev, next) => {
      const r = resolveCardDrop(cols, cardDndId("change", active), cardDndId("change", over));
      expect(r).toEqual({ kind: "change", id: active, prevId: prev, nextId: next });
    },
  );

  it("resolves discussion drops within the discussion column", () => {
    const r = resolveCardDrop(cols, cardDndId("discussion", "d-two"), cardDndId("discussion", "d-one"));
    expect(r).toEqual({ kind: "discussion", id: "d-two", prevId: null, nextId: "d-one" });
  });

  it("cross-column drops resolve to null (snap back, zero writes)", () => {
    // spec「跨欄拖曳不改變變更階段」：跨欄放開不得產生 reorder 呼叫。
    expect(resolveCardDrop(cols, cardDndId("change", "a"), cardDndId("change", "x"))).toBeNull();
    expect(resolveCardDrop(cols, cardDndId("change", "a"), cardDndId("discussion", "d-one"))).toBeNull();
    expect(resolveCardDrop(cols, cardDndId("discussion", "d-one"), cardDndId("change", "b"))).toBeNull();
  });

  it("column containers and the archive drop zone resolve to null", () => {
    // 封存落點走既有 onArchive 路徑、欄容器不成落點——皆不產生 reorder。
    expect(resolveCardDrop(cols, cardDndId("change", "a"), "archived")).toBeNull();
    expect(resolveCardDrop(cols, cardDndId("change", "a"), "proposed")).toBeNull();
    expect(resolveCardDrop(cols, cardDndId("change", "a"), cardDndId("change", "a"))).toBeNull();
  });

  it("帶 hold 的已結論 promoted 討論進可拖集，未保留者收合在外", () => {
    // 規格「討論於看板第 0 欄兩級呈現」的拖排判準：上區卡集與可拖集恆等——
    // 兩者共用 isCollapsedPromoted，沒有第二份判準。
    const base = { topic: "Fanout", status: "promoted", rounds: 2, created: "2026-07-06" };
    const discussions: DiscussionLists = {
      active: [
        { ...base, slug: "held-one", promotedTo: ["cut-a"], concluded: true, hold: true },
        { ...base, slug: "released-one", promotedTo: ["cut-b"], concluded: true, hold: false },
      ],
      archived: [],
    };
    render(<KanbanBoard changes={changes} discussions={discussions} onReorder={vi.fn()} />);
    const col = column("discussions");
    const held = col.querySelector('[data-discussion="held-one"]') as HTMLElement;
    expect(held).toBeTruthy();
    expect(held.closest('[aria-roledescription="sortable"]')).toBeTruthy();
    expect(col.querySelector('[data-discussion="released-one"]')).toBeNull();
  });

  it("change cards mount as sortables with a localized drag label", () => {
    render(<KanbanBoard changes={changes} onReorder={vi.fn()} />);
    const card = screen.getByText("working-y").closest('[aria-roledescription="sortable"]') as HTMLElement;
    expect(card).toBeTruthy();
    expect(card.getAttribute("aria-label")).toContain("working-y");
  });

  it("does not mount change cards as sortables when reorder is unavailable", () => {
    render(<KanbanBoard changes={changes} />);
    expect(document.querySelector('[aria-roledescription="sortable"]')).toBeNull();
  });

  it("shows the provided reorder-unavailable reason without adding a drag handle", () => {
    render(
      <KanbanBoard
        changes={changes}
        reorderUnavailableReason="此 Workspace 目前為唯讀狀態——無法拖曳調整卡片順序"
      />,
    );
    expect(screen.getByText(/唯讀狀態.*無法拖曳調整卡片順序/)).toBeTruthy();
    expect(document.querySelector('[aria-roledescription="sortable"]')).toBeNull();
  });

  it("pins the pointer activation distance at 8 (click-through lesson)", () => {
    // dnd-kit 可拖曳元素必須設 distance 8，否則單擊被拖曳監聽吃掉（CLAUDE.md）。
    expect(DRAG_ACTIVATION_DISTANCE).toBe(8);
  });
});

describe("parseTasks", () => {
  it("parses checked and unchecked checkbox lines, ignoring other lines", () => {
    const md = "## Group\n\n- [x] done one\n- [ ] todo two\nsome prose\n- [X] done three\n";
    const tasks = parseTasks(md);
    expect(tasks).toHaveLength(3);
    expect(tasks.filter((t) => t.done)).toHaveLength(2);
    expect(tasks[1]).toEqual({ done: false, text: "todo two" });
  });
});

// spec 需求「看板搜尋過濾卡片」的命中呈現（design D7）：子字串命中高亮、
// 僅模糊命中不高亮、全文命中卡片呈 snippet 行。
describe("命中高亮與 snippet（design D7）", () => {
  const one: ChangeItem[] = [
    { name: "engine-typed-core", status: "in-progress", totalTasks: 2, completedTasks: 0 },
  ];
  const cardEl = () =>
    document.querySelector('[data-change="engine-typed-core"]') as HTMLElement;

  it("子字串命中於卡名以 mark 高亮命中原文", () => {
    render(<KanbanBoard changes={one} query="engine" onQuery={() => {}} />);
    const mark = cardEl().querySelector("mark");
    expect(mark).toBeTruthy();
    expect(mark!.textContent).toBe("engine");
    // 搜尋高亮是「注意這裡」的警示層級，不是互動——改琥珀 mark，不佔用主色。
    expect(mark!.className).toContain("status-warning");
    expect(mark!.className).not.toContain("primary");
  });

  it("僅模糊命中（無連續子字串）顯示卡片但不高亮", () => {
    render(<KanbanBoard changes={one} query="etc" onQuery={() => {}} />);
    expect(cardEl()).toBeTruthy();
    expect(cardEl().querySelector("mark")).toBeNull();
  });

  it("全文命中卡片呈 snippet 行：artifact 名＋裁切前後文＋命中高亮", () => {
    render(
      <KanbanBoard
        changes={one}
        query="dispatch"
        onQuery={() => {}}
        fulltextHits={[
          {
            kind: "change",
            id: "engine-typed-core",
            artifact: "design.md",
            snippet: "…唯一 dispatch 相容層…",
          },
        ]}
      />,
    );
    const card = cardEl();
    const snippet = card.querySelector("[data-snippet]") as HTMLElement;
    expect(snippet).toBeTruthy();
    expect(within(snippet).getByText(/design\.md/)).toBeTruthy();
    expect(snippet.textContent).toContain("相容層");
    const mark = snippet.querySelector("mark");
    expect(mark?.textContent).toBe("dispatch");
  });
});

// spec 需求「拖曳封存落點以浮層呈現」的 jsdom 可驗部分（design D8＋
// archive-readiness-gating D3）：浮現條件純函式＋接線經捕捉的 DndContext
// props 驅動；真實拖曳的欄寬零變動與放開行為屬真視窗驗證。
describe("封存落點浮層（design D8 + archive-readiness-gating D3）", () => {
  // 就緒名單：落點僅於拖曳已就緒變更卡時浮現（fixture 中僅 ready-z 就緒）。
  const readyIds: ReadonlySet<string> = new Set(["ready-z"]);

  it("archiveZoneVisible：已就緒變更卡拖曳才浮現、非就緒與討論卡不浮現", () => {
    expect(archiveZoneVisible(cardDndId("change", "ready-z"), readyIds)).toBe(true);
    expect(archiveZoneVisible(cardDndId("change", "working-y"), readyIds)).toBe(false);
    expect(archiveZoneVisible(cardDndId("discussion", "collab"), readyIds)).toBe(false);
    expect(archiveZoneVisible("archived", readyIds)).toBe(false);
    expect(archiveZoneVisible(null, readyIds)).toBe(false);
  });

  it("未拖曳時看板不渲染封存落點", () => {
    render(<KanbanBoard changes={changes} />);
    expect(document.querySelector('[data-column="archived"]')).toBeNull();
  });

  const startDrag = (id: string) => act(() => captured.dnd.onDragStart({ active: { id } }));
  const endDrag = (id: string, overId: string | null) =>
    act(() =>
      captured.dnd.onDragEnd({ active: { id }, over: overId ? { id: overId } : null }),
    );

  it("拖曳進行中變更卡不渲染封存落點；已就緒卡渲染", () => {
    render(<KanbanBoard changes={changes} onArchive={vi.fn()} />);
    startDrag(cardDndId("change", "working-y"));
    expect(document.querySelector('[data-column="archived"]')).toBeNull();
    endDrag(cardDndId("change", "working-y"), null);
    startDrag(cardDndId("change", "ready-z"));
    expect(document.querySelector('[data-column="archived"]')).toBeTruthy();
  });

  it("未結論的 promoted 討論卡在上區可拖排（落點清單與欄分區同判準）", () => {
    // conclusion-gated-discussion-archive R1：concluded === false 的 promoted 卡
    // 進上區全卡與 SortableContext，落點解析的欄清單必須用同一分區判準——
    // 否則拖它或落在它上面的手勢整次被吞（resolveCardDrop 回 null、零寫入）。
    const onReorder = vi.fn();
    const dnd: DiscussionLists = {
      active: [
        { slug: "aa-open", topic: "開放", status: "open", rounds: 1, created: "2026-07-01", promotedTo: [] },
        {
          slug: "mid-flight",
          topic: "未結論轉出",
          status: "promoted",
          rounds: 2,
          created: "2026-07-02",
          promotedTo: ["cut-a"],
          concluded: false,
        },
      ],
      archived: [],
    };
    render(<KanbanBoard changes={changes} discussions={dnd} onReorder={onReorder} />);
    startDrag(cardDndId("discussion", "mid-flight"));
    endDrag(cardDndId("discussion", "mid-flight"), cardDndId("discussion", "aa-open"));
    expect(onReorder).toHaveBeenCalledWith("discussion", "mid-flight", null, "aa-open");
  });

  it("dragEnd 於 over=archived 且卡非就緒時不觸發 onArchive；就緒卡照常", () => {
    const onArchive = vi.fn();
    render(<KanbanBoard changes={changes} onArchive={onArchive} />);
    // 落點不可見時理論上不會 over，此守門防快速手勢與測試路徑（design D3）。
    startDrag(cardDndId("change", "working-y"));
    endDrag(cardDndId("change", "working-y"), "archived");
    expect(onArchive).not.toHaveBeenCalled();
    startDrag(cardDndId("change", "ready-z"));
    endDrag(cardDndId("change", "ready-z"), "archived");
    expect(onArchive).toHaveBeenCalledWith("ready-z");
  });

  // desktop-board-reskin design D3：落點浮層只用 theme token（主色虛線框＋主色淡底），
  // 不再半透明背景＋backdrop 模糊；語意（僅就緒卡拖曳時浮現）不變。
  it("拖曳已就緒卡時落點浮層為主色虛線框與淡底、無 backdrop 模糊", () => {
    render(<KanbanBoard changes={changes} onArchive={vi.fn()} />);
    startDrag(cardDndId("change", "ready-z"));
    const zone = document.querySelector('[data-column="archived"]') as HTMLElement;
    const cls = zone.className.split(/\s+/);
    expect(cls).toContain("rounded-2xl");
    expect(cls).toContain("border-dashed");
    expect(cls).toContain("border-primary/60");
    expect(cls).toContain("bg-primary/10");
    expect(cls).toContain("text-primary");
    expect(cls.some((c) => c.startsWith("backdrop-"))).toBe(false);
    expect(cls.some((c) => c.startsWith("bg-background"))).toBe(false);
  });

  it("拖曳中的浮動卡帶陰影（浮層）；放開後浮動卡消失（spec「卡片無陰影而浮動卡有陰影」）", () => {
    captured.overlayChildren = true;
    try {
      render(<KanbanBoard changes={changes} onReorder={vi.fn()} />);
      startDrag(cardDndId("change", "ready-z"));
      const overlay = document.querySelector("[data-drag-overlay]") as HTMLElement;
      const floating = overlay.firstElementChild as HTMLElement;
      expect(floating.className.split(/\s+/)).toEqual(expect.arrayContaining(["rounded-xl", "shadow-lg"]));
      expect(floating.querySelector('[data-change="ready-z"]')).toBeTruthy();
      endDrag(cardDndId("change", "ready-z"), null);
      expect(overlay.childElementCount).toBe(0);
    } finally {
      captured.overlayChildren = false;
    }
  });

  it("靜置的變更卡與其 sortable 包裝層都無陰影（陰影只在拖曳浮動卡）", () => {
    render(<KanbanBoard changes={changes} onReorder={vi.fn()} />);
    const card = document.querySelector('[data-change="ready-z"]') as HTMLElement;
    expect(card.className.split(/\s+/).some((c) => c.includes("shadow"))).toBe(false);
    expect(card.parentElement!.className).not.toContain("shadow");
  });
});

// spec desktop-app「拖排時不合法落點灰化」（add-change-plan-desktop design D3 前端層）：
// 純函式只看宣告依賴（dependsOn）、不看重疊；接線在拖動中標記不合法目標，放開於
// 其上不觸發寫回。
describe("拖排時不合法落點灰化", () => {
  const col: ColumnCards = { kind: "change", ids: ["a", "b", "c"] };
  const deps = (m: Record<string, string[]>) => new Map(Object.entries(m));

  it("invalidDropTargets：拖依賴者 c 時，前置 a 及其上方為不合法落點，b 正常", () => {
    expect(invalidDropTargets(col, deps({ c: ["a"] }), "c")).toEqual(new Set(["a"]));
    // 前置上方的卡也不合法：落在 p 之上仍排到前置之前。
    const wide: ColumnCards = { kind: "change", ids: ["p", "q", "b", "x"] };
    expect(invalidDropTargets(wide, deps({ x: ["q"] }), "x")).toEqual(new Set(["p", "q"]));
  });

  it("invalidDropTargets：拖前置 a 時，依賴者 c 及其下方為不合法落點，b 正常", () => {
    expect(invalidDropTargets(col, deps({ c: ["a"] }), "a")).toEqual(new Set(["c"]));
    const wide: ColumnCards = { kind: "change", ids: ["x", "b", "d", "e"] };
    expect(invalidDropTargets(wide, deps({ d: ["x"] }), "x")).toEqual(new Set(["d", "e"]));
  });

  it("invalidDropTargets：重疊夥伴（無宣告依賴）與缺欄位時沒有不合法落點", () => {
    expect(invalidDropTargets(col, deps({}), "b")).toEqual(new Set());
    expect(invalidDropTargets(col, new Map(), "a")).toEqual(new Set());
    // 不在欄內的卡（跨欄拖曳）沒有落點可標。
    expect(invalidDropTargets(col, deps({ c: ["a"] }), "zzz")).toEqual(new Set());
  });

  // 同欄三卡（皆進行中）：c 宣告前置 a；a 與 b 只因重疊而依序。
  const planned: ChangeItem[] = [
    { name: "a", status: "in-progress", totalTasks: 4, completedTasks: 1, wave: 1, blockedBy: [], dependsOn: [], overlaps: [{ change: "b", capabilities: ["cap"] }] },
    { name: "b", status: "in-progress", totalTasks: 4, completedTasks: 1, wave: 2, blockedBy: ["a"], dependsOn: [], overlaps: [{ change: "a", capabilities: ["cap"] }] },
    { name: "c", status: "in-progress", totalTasks: 4, completedTasks: 1, wave: 2, blockedBy: ["a"], dependsOn: ["a"], overlaps: [] },
  ];
  const startDrag = (id: string) => act(() => captured.dnd.onDragStart({ active: { id } }));
  const endDrag = (id: string, overId: string | null) =>
    act(() => captured.dnd.onDragEnd({ active: { id }, over: overId ? { id: overId } : null }));
  const sortable = (name: string) =>
    screen.getByText(name).closest('[aria-roledescription="sortable"]') as HTMLElement;

  it("拖動依賴者時前置帶 data-drop-invalid 且降透明度，放開於其上不寫回", () => {
    const onReorder = vi.fn();
    render(<KanbanBoard changes={planned} onReorder={onReorder} />);
    expect(sortable("a").getAttribute("data-drop-invalid")).toBeNull();
    startDrag(cardDndId("change", "c"));
    expect(sortable("a").getAttribute("data-drop-invalid")).toBe("true");
    expect(sortable("a").style.opacity).not.toBe("");
    expect(sortable("b").getAttribute("data-drop-invalid")).toBeNull();
    endDrag(cardDndId("change", "c"), cardDndId("change", "a"));
    expect(onReorder).not.toHaveBeenCalled();
    // 放開後標記清除。
    expect(sortable("a").getAttribute("data-drop-invalid")).toBeNull();
  });

  it("拖動前置時依賴者灰化；放開於中間卡照常寫回（a 落在 b 之後、c 之前）", () => {
    const onReorder = vi.fn();
    render(<KanbanBoard changes={planned} onReorder={onReorder} />);
    startDrag(cardDndId("change", "a"));
    expect(sortable("c").getAttribute("data-drop-invalid")).toBe("true");
    expect(sortable("b").getAttribute("data-drop-invalid")).toBeNull();
    endDrag(cardDndId("change", "a"), cardDndId("change", "b"));
    expect(onReorder).toHaveBeenCalledWith("change", "a", "b", "c");
  });

  it("重疊夥伴不灰化，放開於其上觸發寫回", () => {
    const onReorder = vi.fn();
    render(<KanbanBoard changes={planned} onReorder={onReorder} />);
    startDrag(cardDndId("change", "b"));
    expect(sortable("a").getAttribute("data-drop-invalid")).toBeNull();
    endDrag(cardDndId("change", "b"), cardDndId("change", "a"));
    expect(onReorder).toHaveBeenCalledWith("change", "b", null, "a");
  });

  it("搜尋過濾隱藏前置時仍以同欄全序判定：前置上方的可見卡灰化、放開不寫回（審查 Round 1）", () => {
    // 同欄全序 beta-two、alpha-one、gamma-two（gamma 宣告前置 alpha）；query「two」藏起
    // alpha。拖 gamma 時 alpha 及其上方的 beta 都是不合法落點——若只看可見欄，beta 會
    // 漏標、放開後才被引擎退回。
    const row = { status: "in-progress", totalTasks: 4, completedTasks: 1, overlaps: [] };
    const filtered: ChangeItem[] = [
      { name: "beta-two", ...row, wave: 1, blockedBy: [], dependsOn: [] },
      { name: "alpha-one", ...row, wave: 1, blockedBy: [], dependsOn: [] },
      { name: "gamma-two", ...row, wave: 2, blockedBy: ["alpha-one"], dependsOn: ["alpha-one"] },
    ];
    const onReorder = vi.fn();
    render(<KanbanBoard changes={filtered} onReorder={onReorder} query="two" onQuery={vi.fn()} />);
    const sortableOf = (name: string) =>
      (document.querySelector(`[data-change="${name}"]`) as HTMLElement).closest(
        '[aria-roledescription="sortable"]',
      ) as HTMLElement;
    expect(document.querySelector('[data-change="alpha-one"]')).toBeNull();
    startDrag(cardDndId("change", "gamma-two"));
    expect(sortableOf("beta-two").getAttribute("data-drop-invalid")).toBe("true");
    endDrag(cardDndId("change", "gamma-two"), cardDndId("change", "beta-two"));
    expect(onReorder).not.toHaveBeenCalled();
  });
});

// spec desktop-app「依賴成環時看板提示」（add-change-plan-desktop design D5）：planError
// 非 null 時欄位上方一行提示（tw 前綴「依賴成環：」＋原文），null 時不渲染。
describe("依賴成環時看板提示", () => {
  it("planError 非 null → 欄位上方出現「依賴成環：」＋訊息原文，拖排照常掛載", () => {
    render(
      <KanbanBoard changes={changes} onReorder={vi.fn()} planError="dependency cycle: a -> b -> a" />,
    );
    const note = screen.getByText("依賴成環：dependency cycle: a -> b -> a");
    expect(note.getAttribute("role")).toBe("note");
    expect(document.querySelector('[aria-roledescription="sortable"]')).toBeTruthy();
  });

  it("planError 非 null 時沒有不合法落點（即使項目仍帶 dependsOn）", () => {
    const onReorder = vi.fn();
    const withDeps: ChangeItem[] = [
      { name: "a", status: "in-progress", totalTasks: 4, completedTasks: 1 },
      { name: "c", status: "in-progress", totalTasks: 4, completedTasks: 1, dependsOn: ["a"] },
    ];
    render(<KanbanBoard changes={withDeps} onReorder={onReorder} planError="dependency cycle: a -> c -> a" />);
    act(() => captured.dnd.onDragStart({ active: { id: cardDndId("change", "c") } }));
    const a = screen.getByText("a").closest('[aria-roledescription="sortable"]') as HTMLElement;
    expect(a.getAttribute("data-drop-invalid")).toBeNull();
    act(() =>
      captured.dnd.onDragEnd({ active: { id: cardDndId("change", "c") }, over: { id: cardDndId("change", "a") } }),
    );
    expect(onReorder).toHaveBeenCalledWith("change", "c", null, "a");
  });

  it("planError 為 null／缺席 → 不出現提示列", () => {
    render(<KanbanBoard changes={changes} planError={null} />);
    expect(screen.queryByText(/依賴成環/)).toBeNull();
  });

  it("en 前綴為 Dependency cycle:", () => {
    rtlRender(
      <I18nProvider locale="en">
        <KanbanBoard changes={changes} planError="dependency cycle: a -> b -> a" />
      </I18nProvider>,
    );
    expect(screen.getByText("Dependency cycle: dependency cycle: a -> b -> a")).toBeTruthy();
  });
});

// spec「看板卡片統一解剖學」的變更卡（board-card-anatomy design D1/D2）：
// 等寬標題單行截斷、省略號收尾、複製鈕行內尾隨（釘住 desktop-ux-polish 落地的位置
// 不回退）、whyExcerpt 描述列、變更卡無狀態 chip（所在欄即階段）。
describe("看板卡片統一解剖學（變更卡）", () => {
  const anatomyChanges: ChangeItem[] = [
    {
      name: "with-desc",
      status: "in-progress",
      totalTasks: 21,
      completedTasks: 5,
      createdBy: "Momo <m@example.com>",
      whyExcerpt: "看板卡片各自演化、無共用骨架。",
    },
    { name: "no-desc", status: "in-progress", totalTasks: 4, completedTasks: 1, whyExcerpt: null },
  ];

  it("標題等寬字型、單行不折行、複製鈕與標題同列尾隨", () => {
    render(<KanbanBoard changes={anatomyChanges} />);
    const title = screen.getByText("with-desc");
    expect(title.className).toContain("font-mono");
    // 名稱恆單行：過長就地截斷、以省略號收尾（truncate 一併帶入 nowrap），
    // 不折到次行把複製鈕帶下去。
    expect(title.className).toContain("truncate");
    // 行內尾隨：複製鈕與標題同在名稱列容器內，不是被推到卡片右緣的兄弟元素。
    const nameRow = title.parentElement as HTMLElement;
    expect(within(nameRow).getByLabelText("複製名稱")).toBeTruthy();
  });

  it("whyExcerpt 渲染為一行截斷描述列，null 時整列缺席", () => {
    render(<KanbanBoard changes={anatomyChanges} />);
    const withDesc = screen.getByText("with-desc").closest("[data-change]") as HTMLElement;
    const desc = within(withDesc).getByText("看板卡片各自演化、無共用骨架。");
    expect(desc.className).toContain("truncate");
    const noDesc = screen.getByText("no-desc").closest("[data-change]") as HTMLElement;
    expect(noDesc.querySelector("[data-desc]")).toBeNull();
  });

  it("變更卡無狀態 chip（所在欄即階段）", () => {
    render(<KanbanBoard changes={anatomyChanges} />);
    const card = screen.getByText("with-desc").closest("[data-change]") as HTMLElement;
    expect(within(card).queryByText(/提案中|進行中|已就緒/)).toBeNull();
  });
});

// spec desktop-app「看板卡片顯示最後更新」Scenario「變更卡同樣顯示」與 Example
// 「modifiedAt 與顯示的文字」（design D3）。
describe("看板卡片顯示最後更新（變更卡）", () => {
  const DAY = 86_400_000;
  const ago = (days: number) => new Date(Date.now() - days * DAY).toISOString();
  const card = (name: string) => document.querySelector(`[data-change="${name}"]`) as HTMLElement;

  // 日曆日（design D5）：現在固定在本地 2026-11-26 09:00，日期以本地時間建構，任何時區都成立。
  it.each([
    [[26, 0, 10], "今天"],
    [[25, 23, 0], "昨天"], // 只過了 10 小時，但已是前一個日曆日
    [[23, 12, 0], "3 天前"],
  ] as const)("modifiedAt 本地 11/%j → meta 列在完成數之後顯示「%s」，提示含最後更新", ([d, h, m], text) => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(new Date(2026, 10, 26, 9, 0));
    const modifiedAt = new Date(2026, 10, d, h, m).toISOString();
    try {
      render(<KanbanBoard changes={[{ name: "demo", status: "in-progress", totalTasks: 4, completedTasks: 1, modifiedAt }]} />);
    } finally {
      vi.useRealTimers();
    }
    const segment = card("demo").querySelector("[data-last-updated]") as HTMLElement;
    expect(segment.textContent).toBe(text);
    expect(segment.getAttribute("aria-label")).toMatch(/^最後更新 /);
    // 位置：meta 列的尾端，緊接在「完成數/總數」之後。
    expect(segment.previousElementSibling?.textContent).toBe("1/4");
    expect(segment.nextElementSibling).toBeNull();
  });

  // spec Scenario「看板開著跨過午夜時自動重算」（design D6）。
  it("看板開著跨過午夜時，不重載就由「今天」變成「昨天」；卸載後不留計時器", () => {
    vi.useFakeTimers();
    try {
      vi.setSystemTime(new Date(2026, 10, 26, 23, 59));
      const modifiedAt = new Date(2026, 10, 26, 9, 0).toISOString();
      const { unmount } = render(
        <KanbanBoard changes={[{ name: "demo", status: "in-progress", totalTasks: 4, completedTasks: 1, modifiedAt }]} />,
      );
      const segment = () => card("demo").querySelector("[data-last-updated]") as HTMLElement;
      const columnOf = () => card("demo").closest("[data-column]")?.getAttribute("data-column");
      expect(segment().textContent).toBe("今天");
      const label = segment().getAttribute("aria-label");
      const column = columnOf();

      act(() => {
        vi.advanceTimersByTime(2 * 60_000);
      });
      expect(segment().textContent).toBe("昨天");
      expect(segment().getAttribute("aria-label")).toBe(label);
      expect(columnOf()).toBe(column);

      unmount();
      expect(vi.getTimerCount()).toBe(0);
    } finally {
      vi.useRealTimers();
    }
  });

  it("modifiedAt 缺席或解析不出來時這一段缺席，不顯示原始字串", () => {
    render(
      <KanbanBoard
        changes={[
          { name: "absent", status: "in-progress", totalTasks: 4, completedTasks: 1 },
          { name: "garbled", status: "in-progress", totalTasks: 4, completedTasks: 1, modifiedAt: "not-a-time" },
        ]}
      />,
    );
    expect(card("absent").querySelector("[data-last-updated]")).toBeNull();
    expect(card("garbled").querySelector("[data-last-updated]")).toBeNull();
    expect(within(card("garbled")).queryByText("not-a-time")).toBeNull();
  });

  it("拖曳時浮起的卡片沒有這一段，原位的卡片照常", () => {
    captured.overlayChildren = true;
    try {
      render(
        <KanbanBoard
          changes={[{ name: "demo", status: "in-progress", totalTasks: 4, completedTasks: 1, modifiedAt: ago(0) }]}
          onReorder={vi.fn()}
        />,
      );
      act(() => captured.dnd.onDragStart({ active: { id: cardDndId("change", "demo") } }));
      const overlay = document.querySelector("[data-drag-overlay]") as HTMLElement;
      expect(overlay.querySelector('[data-change="demo"]')).toBeTruthy();
      expect(overlay.querySelector("[data-last-updated]")).toBeNull();
      const resting = [...document.querySelectorAll('[data-change="demo"]')].find((el) => !overlay.contains(el));
      expect(resting?.querySelector("[data-last-updated]")).toBeTruthy();
    } finally {
      captured.overlayChildren = false;
    }
  });

  it("拖曳時浮起的討論卡同樣沒有這一段", () => {
    captured.overlayChildren = true;
    try {
      render(
        <KanbanBoard
          changes={[]}
          discussions={{
            active: [{ slug: "talk", topic: "Talk", status: "open", rounds: 1, created: "2026-11-20", modifiedAt: ago(0), promotedTo: [] }],
            archived: [],
          }}
          onReorder={vi.fn()}
        />,
      );
      act(() => captured.dnd.onDragStart({ active: { id: cardDndId("discussion", "talk") } }));
      const overlay = document.querySelector("[data-drag-overlay]") as HTMLElement;
      expect(overlay.querySelector('[data-discussion="talk"]')).toBeTruthy();
      expect(overlay.querySelector("[data-last-updated]")).toBeNull();
    } finally {
      captured.overlayChildren = false;
    }
  });
});

// spec「看板首訪以 skeleton 佔位」（design D2）：首訪 workspace 的整批載入未完成前，
// 空清單與「真的沒東西」無法區分——以佔位卡明示「有東西正在載」。
describe("看板首訪 skeleton", () => {
  const emptyDiscussions: DiscussionLists = { active: [], archived: [] };

  it("載入中 → 四欄欄名照常，卡片區為佔位卡", () => {
    render(<KanbanBoard changes={[]} discussions={emptyDiscussions} loading />);
    expect(screen.getByText("提案中")).toBeTruthy();
    expect(screen.getByText("進行中")).toBeTruthy();
    expect(screen.getByText("已就緒")).toBeTruthy();
    for (const id of ["discussions", "proposed", "in-progress", "ready"]) {
      expect(column(id).querySelectorAll('[aria-busy="true"]').length).toBeGreaterThan(0);
    }
  });

  it("載入中 → 不顯示討論欄空態文案（載入中不冒充空）", () => {
    render(<KanbanBoard changes={[]} discussions={emptyDiscussions} loading />);
    expect(screen.queryByText("尚無討論")).toBeNull();
  });

  it("載入中 → 不顯示計數徽章（不謊報 0 筆）", () => {
    render(<KanbanBoard changes={[]} discussions={emptyDiscussions} loading />);
    expect(document.querySelector('[data-testid="column-count"]')).toBeNull();
  });

  it("載入完成且真的沒東西 → 既有空態照舊，無佔位卡", () => {
    render(<KanbanBoard changes={[]} discussions={emptyDiscussions} />);
    expect(screen.getByText("尚無討論")).toBeTruthy();
    expect(document.querySelector('[aria-busy="true"]')).toBeNull();
    expect(document.querySelectorAll('[data-testid="column-count"]').length).toBeGreaterThan(0);
  });

  it("載入完成且有資料 → 顯示卡片，無佔位卡", () => {
    render(<KanbanBoard changes={changes} discussions={emptyDiscussions} />);
    expect(within(column("ready")).getByText("ready-z")).toBeTruthy();
    expect(document.querySelector('[aria-busy="true"]')).toBeNull();
  });

  it("載入中 → 不渲染任何變更卡（舊資料不與佔位卡並存）", () => {
    render(<KanbanBoard changes={changes} discussions={emptyDiscussions} loading />);
    expect(document.querySelector("[data-change]")).toBeNull();
  });
});

// spec「首訪載入失敗終態呈現」：讀不到 ≠ 確認是空的——失敗要與真空 workspace
// 可區分，且不得停在 skeleton（載入已經結束了）。
describe("看板首訪載入失敗終態", () => {
  const emptyDiscussions: DiscussionLists = { active: [], archived: [] };

  it("載入失敗 → 四欄卡片區顯示失敗提示，欄名照常", () => {
    render(<KanbanBoard changes={[]} discussions={emptyDiscussions} loadFailed />);
    expect(screen.getByText("提案中")).toBeTruthy();
    for (const id of ["discussions", "proposed", "in-progress", "ready"]) {
      expect(within(column(id)).getByTestId("column-load-failed")).toBeTruthy();
    }
  });

  it("載入失敗 → 不顯示空態文案、不留佔位卡", () => {
    render(<KanbanBoard changes={[]} discussions={emptyDiscussions} loadFailed />);
    expect(screen.queryByText("尚無討論")).toBeNull();
    expect(document.querySelector('[aria-busy="true"]')).toBeNull();
  });

  it("載入失敗 → 不顯示計數徽章（不謊報 0 筆）", () => {
    render(<KanbanBoard changes={[]} discussions={emptyDiscussions} loadFailed />);
    expect(document.querySelector('[data-testid="column-count"]')).toBeNull();
  });

  it("載入中優先於失敗提示（重試在途時不留舊提示）", () => {
    render(<KanbanBoard changes={[]} discussions={emptyDiscussions} loading loadFailed />);
    expect(document.querySelectorAll('[aria-busy="true"]').length).toBeGreaterThan(0);
    expect(document.querySelector('[data-testid="column-load-failed"]')).toBeNull();
  });

  it("成功載入後 → 失敗提示消失，回到既有呈現", () => {
    render(<KanbanBoard changes={changes} discussions={emptyDiscussions} />);
    expect(document.querySelector('[data-testid="column-load-failed"]')).toBeNull();
    expect(within(column("ready")).getByText("ready-z")).toBeTruthy();
  });
});

// spec「詳情頁的導覽與返回」（design D2）：看板回報目前呈現順序（含搜尋與篩選），
// 供詳情頁 ‹ n／m › 與 ⌥↑／⌥↓ 切換——變更依欄序再欄內序；討論為上區全卡依序、
// 其後接欄底「已轉出」細列（不論收合）。
describe("KanbanBoard 呈現順序回報", () => {
  const orderDiscussions: DiscussionLists = {
    active: [
      { slug: "promoted-done", topic: "已轉出", status: "promoted", rounds: 3, created: "2026-07-01", promotedTo: ["x"], concluded: true },
      { slug: "talk-a", topic: "A", status: "open", rounds: 1, created: "2026-07-02", promotedTo: [] },
      { slug: "talk-b", topic: "B", status: "concluded", rounds: 2, created: "2026-07-03", promotedTo: [] },
    ],
    archived: [],
  };

  it("初次渲染回報三欄順序與討論順序（上區卡後接已轉出細列）", () => {
    const onVisibleOrderChange = vi.fn();
    render(
      <KanbanBoard changes={changes} discussions={orderDiscussions} onVisibleOrderChange={onVisibleOrderChange} />,
    );
    expect(onVisibleOrderChange).toHaveBeenLastCalledWith({
      changes: ["proposing-x", "working-y", "progressed-w", "ready-z"],
      discussions: ["talk-a", "talk-b", "promoted-done"],
    });
  });

  it("輸入搜尋後回報過濾後順序；順序不變時不重複回報", () => {
    const onVisibleOrderChange = vi.fn();
    const { rerender } = render(
      <KanbanBoard
        changes={changes}
        discussions={orderDiscussions}
        query=""
        onQuery={vi.fn()}
        onVisibleOrderChange={onVisibleOrderChange}
      />,
    );
    const calls = onVisibleOrderChange.mock.calls.length;
    rerender(
      <KanbanBoard
        changes={changes}
        discussions={orderDiscussions}
        query=""
        onQuery={vi.fn()}
        onVisibleOrderChange={onVisibleOrderChange}
      />,
    );
    expect(onVisibleOrderChange.mock.calls.length).toBe(calls);
    rerender(
      <KanbanBoard
        changes={changes}
        discussions={orderDiscussions}
        query="ing"
        onQuery={vi.fn()}
        onVisibleOrderChange={onVisibleOrderChange}
      />,
    );
    expect(onVisibleOrderChange).toHaveBeenLastCalledWith({
      changes: ["proposing-x", "working-y"],
      discussions: [],
    });
  });

  it("未傳 discussions 時討論序列為空陣列", () => {
    const onVisibleOrderChange = vi.fn();
    render(<KanbanBoard changes={changes} onVisibleOrderChange={onVisibleOrderChange} />);
    expect(onVisibleOrderChange).toHaveBeenLastCalledWith({
      changes: ["proposing-x", "working-y", "progressed-w", "ready-z"],
      discussions: [],
    });
  });
});

// spec desktop-roadmap「看板頁的路線圖檢視」：卡片檢視的頁首放「看板｜路線圖」切換。切換放在頁首
// 最右端（搜尋列與篩選鈕之後）——路線圖的頁首只有切換，兩種檢視的切換才會停在同一個位置。
describe("KanbanBoard 頁首的檢視切換", () => {
  it("viewSwitch 是頁首動作區的最後一個，排在搜尋列與篩選鈕之後", () => {
    render(
      <KanbanBoard
        changes={changes}
        title="變更"
        query=""
        onQuery={vi.fn()}
        viewSwitch={<span data-testid="view-switch" />}
      />,
    );
    const header = document.querySelector("[data-page-header]") as HTMLElement;
    const viewSwitch = within(header).getByTestId("view-switch");
    expect(viewSwitch.parentElement!.lastElementChild).toBe(viewSwitch);
    const search = within(header).getByPlaceholderText("搜尋看板卡片…");
    const filters = within(header).getByRole("button", { name: "篩選" });
    for (const before of [search, filters]) {
      expect(before.compareDocumentPosition(viewSwitch) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    }
  });

  it("沒有頁標題時切換與搜尋列照樣出現", () => {
    render(<KanbanBoard changes={changes} query="" onQuery={vi.fn()} viewSwitch={<span data-testid="view-switch" />} />);
    expect(screen.getByTestId("view-switch")).toBeTruthy();
    expect(screen.getByPlaceholderText("搜尋看板卡片…")).toBeTruthy();
  });
});

// spec herd-lead-agent「從「變更」頁開始統籌」（add-herd-lead-button design D1）；沒有給時的結構由下面 titleExtra 的測試守著。
describe("KanbanBoard 頁首的宿主動作", () => {
  const board = (headerAction?: ReactNode) => (
    <KanbanBoard changes={changes} title="變更" query="" onQuery={vi.fn()} viewSwitch={<span data-testid="view-switch" />} headerAction={headerAction} />
  );

  it("headerAction 在搜尋框左邊", () => {
    render(board(<button>全部做到封存</button>));
    const header = document.querySelector("[data-page-header]") as HTMLElement;
    const action = within(header).getByRole("button", { name: "全部做到封存" });
    const search = within(header).getByPlaceholderText("搜尋看板卡片…");
    expect(action.compareDocumentPosition(search) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("沒有搜尋列也沒有切換時，只有 headerAction 也會出現", () => {
    render(<KanbanBoard changes={changes} title="變更" headerAction={<button>全部做到封存</button>} />);
    expect(screen.getByRole("button", { name: "全部做到封存" })).toBeTruthy();
  });

  it("headerAction 出現或消失：搜尋框是同一個，焦點與打到一半的字不會掉", () => {
    const { rerender } = render(board(false));
    const search = screen.getByPlaceholderText("搜尋看板卡片…");
    const plain = document.querySelector("[data-page-header]")!.outerHTML;
    act(() => search.focus());
    rerender(board(<button>全部做到封存</button>));
    expect(document.activeElement).toBe(search);
    rerender(board());
    expect(document.activeElement).toBe(search);
    expect(document.querySelector("[data-page-header]")!.outerHTML).toBe(plain);
  });
});

// spec herd-roadmap「在看板與路線圖之間切換」（restyle-herd-project-view design D2）。
describe("KanbanBoard 標題後面的內容", () => {
  it("titleExtra 緊接在標題後面，不在右邊的動作區", () => {
    render(
      <KanbanBoard changes={changes} title="變更" query="" onQuery={vi.fn()} titleExtra={<span data-testid="extra" />} />,
    );
    const heading = screen.getByRole("heading", { name: "變更" });
    expect(heading.nextElementSibling).toBe(screen.getByTestId("extra"));
    expect(heading.parentElement!.contains(screen.getByPlaceholderText("搜尋看板卡片…"))).toBe(false);
    // 放不下時動作區換到下一列，不擠壞標題。
    expect(document.querySelector("[data-page-header]")!.firstElementChild!.className).toContain("basis-auto");
  });

  it("有 titleExtra 時，成環的說明在標題列下面，標題不會移動；沒有時照舊在上面", () => {
    const board = (titleExtra?: ReactNode) => <KanbanBoard changes={changes} title="變更" planError="a -> a" titleExtra={titleExtra} />;
    const isAbove = () =>
      Boolean(screen.getByRole("note").compareDocumentPosition(document.querySelector("[data-page-header]")!) & Node.DOCUMENT_POSITION_FOLLOWING);
    const { rerender } = render(board());
    expect(isAbove()).toBe(true);
    rerender(board(<span />));
    expect(isAbove()).toBe(false);
  });

  it("沒有給時標題列的結構和以前相同", () => {
    render(<KanbanBoard changes={changes} title="變更" description="說明" viewSwitch={<span data-testid="view-switch" />} />);
    const header = document.querySelector("[data-page-header]")!;
    expect(header.outerHTML).toBe(
      '<div data-page-header="true" class="flex shrink-0 flex-wrap items-end justify-between gap-3">' +
        '<div class="min-w-0 grow basis-64"><h2 class="text-2xl font-normal">變更</h2>' +
        '<p class="mt-0.5 text-[13px] text-muted-foreground">說明</p></div>' +
        '<div class="flex max-w-full shrink-0 flex-wrap items-center gap-1.5"><span data-testid="view-switch"></span></div></div>',
    );
  });
});

// 規格 herd-board「看板不提供直接封存」、design D3：封存由宿主給回呼才有；卡片最下面的內容由宿主提供。
describe("宿主沒有提供的動作不出現，底部內容由宿主提供", () => {
  const discussions: DiscussionLists = {
    active: [
      { slug: "talk-done", topic: "談完了", status: "concluded", rounds: 2, created: "2026-07-01", promotedTo: [] },
    ],
    archived: [],
  };
  const card = (name: string) => document.querySelector(`[data-change="${name}"]`) as HTMLElement;
  const talk = () => document.querySelector('[data-discussion="talk-done"]') as HTMLElement;
  const startDrag = (id: string) => act(() => captured.dnd.onDragStart({ active: { id } }));

  it("沒有給 onArchive 時已就緒的卡片沒有封存鈕，拖曳時也沒有封存落點", () => {
    render(<KanbanBoard changes={changes} discussions={discussions} onReorder={vi.fn()} />);
    expect(within(card("ready-z")).queryByRole("button", { name: /封存/ })).toBeNull();
    startDrag(cardDndId("change", "ready-z"));
    expect(column("archived")).toBeNull();
  });

  it("沒有給 onArchiveDiscussion 時已有結論的討論卡沒有封存鈕；給了就有", () => {
    const { rerender } = render(<KanbanBoard changes={changes} discussions={discussions} />);
    expect(within(talk()).queryByRole("button", { name: /封存/ })).toBeNull();
    const onArchiveDiscussion = vi.fn();
    rerender(<KanbanBoard changes={changes} discussions={discussions} onArchiveDiscussion={onArchiveDiscussion} />);
    fireEvent.click(within(talk()).getByRole("button", { name: /封存/ }));
    expect(onArchiveDiscussion).toHaveBeenCalledWith("talk-done");
  });

  it("拿起有封存鈕的卡片時，浮起的複本也有；沒有給時都沒有", () => {
    captured.overlayChildren = true;
    try {
      const { rerender } = render(
        <KanbanBoard changes={changes} discussions={discussions} onReorder={vi.fn()} onArchive={vi.fn()} onArchiveDiscussion={vi.fn()} />,
      );
      const overlay = () => within(document.querySelector("[data-drag-overlay]") as HTMLElement);
      for (const id of [cardDndId("change", "ready-z"), cardDndId("discussion", "talk-done")]) {
        startDrag(id);
        expect(overlay().getByRole("button", { name: /封存/ })).toBeTruthy();
      }
      rerender(<KanbanBoard changes={changes} discussions={discussions} onReorder={vi.fn()} />);
      expect(overlay().queryByRole("button", { name: /封存/ })).toBeNull();
    } finally {
      captured.overlayChildren = false;
    }
  });

  it.each([
    ["可以拖曳", vi.fn()],
    ["不能拖曳", undefined],
  ])("底部內容畫在卡片裡，沒有內容時不留空白（%s）", (_, onReorder) => {
    render(
      <KanbanBoard
        changes={changes}
        discussions={discussions}
        onReorder={onReorder}
        renderChangeFooter={(c) => (c.name === "working-y" ? <p>做 {c.name} 的人</p> : null)}
        renderDiscussionFooter={(d) => <p>談 {d.slug} 的人</p>}
      />,
    );
    expect(within(card("working-y")).getByText("做 working-y 的人")).toBeTruthy();
    expect(within(talk()).getByText("談 talk-done 的人")).toBeTruthy();
    expect(card("ready-z").querySelector("[data-card-footer]")).toBeNull();
  });

  it("底部內容貼齊卡片的左右與底部，上方一條分隔線", () => {
    render(<KanbanBoard changes={changes} discussions={discussions} renderChangeFooter={() => <p>人</p>} renderDiscussionFooter={() => <p>人</p>} />);
    for (const one of [card("working-y"), talk()]) {
      const footer = one.querySelector("[data-card-footer]")!;
      expect(footer.className.split(/\s+/)).toEqual(expect.arrayContaining(["-mx-3", "-mb-3", "border-t", "bg-sidebar"]));
      // 抵銷的是卡片內距，所以它要是內距那一層的最後一個。
      expect(footer.parentElement!.lastElementChild).toBe(footer);
      expect(footer.parentElement!.className.split(/\s+/)).toContain("p-3");
    }
  });

  it("在底部內容裡按下與點擊，不會開始拖曳，也不會打開卡片", () => {
    const onOpenChange = vi.fn();
    const onOpenDiscussion = vi.fn();
    const pressed = vi.fn();
    render(
      <div onPointerDown={pressed}>
        <KanbanBoard
          changes={changes}
          discussions={discussions}
          onReorder={vi.fn()}
          onOpenChange={onOpenChange}
          onOpenDiscussion={onOpenDiscussion}
          renderChangeFooter={() => <input aria-label="傳話" />}
          renderDiscussionFooter={() => <input aria-label="傳話" />}
        />
      </div>,
    );
    for (const one of [card("working-y"), talk()]) {
      const input = within(one).getByLabelText("傳話");
      fireEvent.pointerDown(input);
      fireEvent.click(input);
    }
    // 拖曳的監聽掛在卡片外層：事件沒有往外傳，就不會開始拖曳。
    expect(pressed).not.toHaveBeenCalled();
    expect(onOpenChange).not.toHaveBeenCalled();
    expect(onOpenDiscussion).not.toHaveBeenCalled();
    fireEvent.click(card("working-y"));
    expect(onOpenChange).toHaveBeenCalledWith("working-y");
  });

  it("只有圖示的小章都有角色，螢幕閱讀器才念得出名稱", () => {
    const badges: Partial<ChangeItem> = {
      createdBy: "Mei <mei@example.com>",
      claimedBy: "Ken <ken@example.com>",
      reviewStatus: "reviewed",
      verifyStatus: "verified",
      codeTotal: 2,
      codeRemaining: 0,
      completedTasks: 2,
      totalTasks: 3,
      wave: 1,
      worktree: { branch: "speclink/x", path: "/x" },
      fromDiscussions: ["talk"],
      restaleFrom: ["talk"],
      metaError: "壞了",
    };
    const talks = { active: [{ ...discussions.active[0], kind: "improve", createdBy: "Mei <mei@example.com>" }], archived: [] };
    render(<KanbanBoard changes={[{ ...changes[0], ...badges }]} discussions={talks} />);
    const labelled = [...document.querySelectorAll("[data-change] span[aria-label], [data-discussion] span[aria-label]")];
    expect(labelled).toHaveLength(12);
    expect(labelled.filter((one) => one.getAttribute("role") !== "img")).toEqual([]);
  });

  it("可拖曳的外層不是按鈕：裡面還有按鈕與輸入框", () => {
    render(<KanbanBoard changes={changes} discussions={discussions} onReorder={vi.fn()} />);
    for (const wrapper of document.querySelectorAll('[aria-roledescription="sortable"]')) {
      expect(wrapper.getAttribute("role")).toBe("group");
    }
  });
});

// 規格 herd-side-detail「看板清單的卡片寫出做到哪裡與誰在做」與「把名稱放進旁邊 agent 的輸入區」。
describe("看板以外的清單用同一張變更卡", () => {
  const one = changes[1];
  const buttons = () => screen.getAllByRole("button").map((button) => button.getAttribute("aria-label") ?? button.textContent);

  it("名稱旁的動作排在複製按鈕後面，按它不會打開卡片", async () => {
    const onOpen = vi.fn();
    const onGive = vi.fn();
    render(<ChangeCard change={one} onOpen={onOpen} nameActions={<button onClick={onGive}>放進輸入區</button>} />);
    expect(buttons()).toEqual(["複製名稱", "放進輸入區"]);
    await userEvent.click(screen.getByRole("button", { name: "放進輸入區" }));
    expect(onGive).toHaveBeenCalledOnce();
    expect(onOpen).not.toHaveBeenCalled();
  });

  it("名稱是按鈕：按 Enter 或點它都只打開一次", async () => {
    const onOpen = vi.fn();
    render(<ChangeCard change={one} onOpen={onOpen} opensFromName />);
    expect(buttons()).toEqual(["working-y", "複製名稱"]);
    await userEvent.tab();
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "working-y" }));
    await userEvent.keyboard("{Enter}");
    expect(onOpen.mock.calls).toEqual([["working-y"]]);
    await userEvent.click(screen.getByRole("button", { name: "working-y" }));
    expect(onOpen).toHaveBeenCalledTimes(2);
  });

  it("都沒有給時，名稱列的結構和以前相同", () => {
    render(<ChangeCard change={one} onOpen={vi.fn()} />);
    const name = document.querySelector("[data-name]")!;
    expect(name.tagName).toBe("SPAN");
    expect([...name.parentElement!.children].map((child) => child.tagName)).toEqual(["SPAN", "BUTTON", "SPAN"]);
    expect(name.className).toBe("font-mono font-semibold text-sm leading-tight min-w-0 truncate");
  });
});
