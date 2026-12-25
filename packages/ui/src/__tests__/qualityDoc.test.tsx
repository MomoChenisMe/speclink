// 品質合成一頁（add-herd-side-detail design D3；spec herd-side-detail「品質關卡合成一頁」）。
import { describe, it, expect, vi } from "vitest";
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";

import type { ChangeItem, StationTicket, TicketFinding, TicketRound, TicketStation } from "../adapter";
import { ChangeDetailPage, type ChangeDetailPageProps } from "../components/ChangeDetailPage";
import { I18nProvider } from "../i18n";

const wrapper = ({ children }: { children: ReactNode }) => <I18nProvider locale="zh-TW">{children}</I18nProvider>;

const finding = (severity: TicketFinding["severity"], text: string, path = "src/export.rs"): TicketFinding => ({ severity, path, text });
const round = (index: number, findings: TicketFinding[]): TicketRound => ({
  index,
  phase: index === 1 ? "discovery" : "validation",
  patchHash: "sha256:a",
  scope: ["src/export.rs"],
  findings,
});

const change: ChangeItem = { name: "bulk-export", status: "ready", totalTasks: 2, completedTasks: 2 };

/** 打開一個變更的詳情；`tickets` 有的那一站正在進行。 */
async function open(tickets: Partial<Record<TicketStation, StationTicket | Error>>, over: Partial<ChangeDetailPageProps> = {}) {
  const props: ChangeDetailPageProps = {
    change: {
      ...change,
      ...(tickets.review && { reviewStatus: "inReview" }),
      ...(tickets.verify && { verifyStatus: "inVerify" }),
    },
    layout: "column",
    tab: "quality",
    loadDocument: async () => "## 1. 甲\n\n- [x] 1.1 一\n",
    loadCapabilities: async () => [],
    loadMeta: async () => null,
    loadStationTicket: async (_change, station) => {
      const ticket = tickets[station];
      if (ticket instanceof Error) throw ticket;
      return ticket ?? null;
    },
    failureText: (reason) => (reason as Error).message,
    ...over,
  };
  const view = render(<ChangeDetailPage {...props} />, { wrapper });
  await act(async () => {});
  return { ...view, props, page: view.container.querySelector("[data-quality-doc]") as HTMLElement };
}

const station = (root: HTMLElement, name: TicketStation) => root.querySelector(`[data-status-${name}]`)!.textContent;
/** 最新一輪的每一項：站、嚴重度與內容。 */
const latest = (root: HTMLElement) =>
  [...root.querySelectorAll("[data-quality-latest] [data-ticket-finding]")].map((row) =>
    ["station", "severity", "text"].map((part) => row.querySelector(`[data-ticket-${part}]`)!.textContent).join(" "),
  );

describe("品質合成一頁", () => {
  it("兩站都有發現：嚴重的在最前面，同級時審查在前，每一項寫出是哪一站", async () => {
    const { page } = await open({
      review: { rounds: [round(1, [finding("SUGGESTION", "甲"), finding("CRITICAL", "乙"), finding("SUGGESTION", "丙")])] },
      verify: { rounds: [round(1, [finding("CRITICAL", "丁")])] },
    });
    expect(latest(page)).toEqual(["審查 CRITICAL 乙", "驗證 CRITICAL 丁", "審查 SUGGESTION 甲", "審查 SUGGESTION 丙"]);
    expect(page.closest("[data-detail-reading]")!.querySelector("[data-doc-tiles]")!.textContent).toBe("2CRITICAL0WARNING2SUGGESTION");
  });

  it("最新一輪取每站自己的最後一輪；較早的輪次依站與序號各收成一行，可以打開", async () => {
    const { page } = await open({
      // 檔案裡的順序不一定照序號。
      review: { rounds: [round(3, [finding("WARNING", "還在")]), round(1, [finding("CRITICAL", "修好了")]), round(2, [])] },
      verify: { rounds: [round(1, [finding("WARNING", "舊的")]), round(2, [finding("CRITICAL", "新的")])] },
    });
    expect(latest(page)).toEqual(["驗證 CRITICAL 新的", "審查 WARNING 還在"]);
    const earlier = [...page.querySelectorAll("[data-quality-earlier] [data-ticket-round]")] as HTMLElement[];
    expect(earlier.map((one) => one.querySelector("h3")!.textContent)).toEqual(["審查 · 第 1 輪", "審查 · 第 2 輪", "驗證 · 第 1 輪"]);
    expect(within(earlier[0]).queryByText("修好了")).toBeNull();
    fireEvent.click(within(earlier[0]).getByRole("button", { name: /第 1 輪/ }));
    expect(within(earlier[0]).getByText("修好了")).toBeTruthy();
  });

  it("打開較早的一輪在看時，另一站多記一輪：仍然開著", async () => {
    const verify = { rounds: [round(1, [finding("WARNING", "舊的")]), round(2, [])] };
    const review = { rounds: [round(1, [])] };
    const { rerender, props } = await open({ review, verify });
    const old = () => screen.queryByText("舊的");
    fireEvent.click(screen.getByRole("button", { name: /驗證 · 第 1 輪/ }));
    expect(old()).toBeTruthy();
    const more = { review: { rounds: [...review.rounds, round(2, [])] }, verify };
    rerender(<ChangeDetailPage {...props} refreshGen={1} loadStationTicket={async (_change, one) => more[one]} />);
    await waitFor(() => expect(screen.getByRole("button", { name: /審查 · 第 1 輪/ })).toBeTruthy());
    expect(old()).toBeTruthy();
  });

  it("只跑過審查：只有審查的發現，並寫出驗證還沒跑", async () => {
    const { page } = await open({ review: { rounds: [round(1, [finding("WARNING", "甲")])] } });
    expect(latest(page)).toEqual(["審查 WARNING 甲"]);
    expect(station(page, "review")).toContain("第 1 輪");
    expect(station(page, "verify")).toBe("驗證還沒跑");
  });

  it("都沒跑過時，上面一排沒有「品質」，改看任務", async () => {
    const { page } = await open({});
    expect(page).toBeNull();
    expect(screen.queryByRole("tab", { name: /品質/ })).toBeNull();
    expect(screen.getByRole("tab", { name: /任務/ }).getAttribute("aria-selected")).toBe("true");
  });

  it("已接受的發現標出來，內容不含結尾的記號", async () => {
    const { page } = await open({ review: { rounds: [round(2, [finding("WARNING", "Standards: 名稱不一致 (accepted)")])] } });
    const row = page.querySelector("[data-ticket-finding]") as HTMLElement;
    expect(row.querySelector("[data-ticket-accepted]")!.textContent).toBe("已接受");
    expect(row.querySelector("[data-ticket-text]")!.textContent).toBe("名稱不一致");
  });

  it("只能看：沒有回答的按鈕，說明要在終端機裡回答", async () => {
    const { page } = await open({ review: { rounds: [round(1, [finding("CRITICAL", "甲")])] } });
    expect(within(page).queryByRole("button")).toBeNull();
    expect(within(page).queryByRole("checkbox")).toBeNull();
    expect(page.textContent).toContain("在終端機裡回答");
  });

  it("最新一輪沒有發現、還沒有結果、已經蓋章，各自寫出來", async () => {
    const clean = await open({ review: { rounds: [round(2, [])] }, verify: { rounds: [] } });
    expect(latest(clean.page)).toEqual([]);
    expect(clean.page.textContent).toContain("本輪無發現");
    expect(station(clean.page, "verify")).toContain("還沒有結果");
    clean.unmount();
    const stamped = await open(
      { verify: { rounds: [round(1, [finding("WARNING", "甲")])] } },
      { change: { ...change, reviewStatus: "reviewed", reviewedAt: "2026-12-25", reviewedBy: "Mia <mia@example.com>", verifyStatus: "inVerify" } },
    );
    expect(station(stamped.page, "review")).toBe("審查已審查2026-12-25");
    expect(latest(stamped.page)).toEqual(["驗證 WARNING 甲"]);
    // 和整頁一樣看得到是誰蓋的。
    fireEvent.focus(stamped.page.querySelector("[data-review-row]")!);
    expect((await screen.findByRole("tooltip")).textContent).toContain("Mia <mia@example.com>");
  });

  it("其中一站讀不到時寫出原因，另一站照常", async () => {
    const { page } = await open({ review: new Error("檔案打不開"), verify: { rounds: [round(1, [finding("WARNING", "甲")])] } });
    expect(station(page, "review")).toContain("檔案打不開");
    expect(latest(page)).toEqual(["驗證 WARNING 甲"]);
  });

  it("agent 記下新的一輪後自動出現", async () => {
    let rounds = [round(1, [finding("WARNING", "甲")])];
    const props = { loadStationTicket: vi.fn(async (_change: string, name: TicketStation) => (name === "review" ? { rounds } : null)) };
    const { page, rerender } = await open({ review: { rounds } }, props);
    rounds = [...rounds, round(2, [])];
    rerender(
      <ChangeDetailPage
        change={{ ...change, reviewStatus: "inReview" }}
        layout="column"
        tab="quality"
        refreshGen={1}
        loadDocument={async () => null}
        loadCapabilities={async () => []}
        loadMeta={async () => null}
        {...props}
      />,
    );
    await act(async () => {});
    expect(station(page, "review")).toContain("第 2 輪");
    expect(page.querySelector("[data-quality-earlier]")!.textContent).toContain("審查 · 第 1 輪");
  });
});

describe("兩種版面的品質文件", () => {
  const tickets = { review: { rounds: [round(1, [])] }, verify: { rounds: [round(1, [])] } };
  const names = () => screen.getAllByRole("tab").map((one) => one.textContent!.trim());

  it("一欄只有「品質」；整頁維持審查與驗證兩份", async () => {
    const side = await open(tickets);
    expect(names().slice(-1)).toEqual(["品質"]);
    expect(side.container.querySelector("[data-doc-header] h2")!.textContent).toBe("品質");
    expect(names().join()).not.toMatch(/審查|驗證/);
    side.unmount();
    await open(tickets, { layout: "page" });
    expect(names().slice(-2)).toEqual(["審查第 1 輪", "驗證第 1 輪"]);
    expect(names().join()).not.toContain("品質");
  });

  it("換版面時停在同一件事：品質放大後是還在進行的那一站，審查與驗證縮回後是品質", async () => {
    const selected = () => screen.getByRole("tab", { selected: true }).textContent!.trim();
    const both = await open(tickets, { layout: "page", tab: "quality" });
    expect(selected()).toBe("審查第 1 輪");
    both.unmount();
    const one = await open({ verify: tickets.verify }, { layout: "page", tab: "quality" });
    expect(selected()).toBe("驗證第 1 輪");
    one.unmount();
    await open(tickets, { tab: "verify" });
    expect(selected()).toBe("品質");
  });
});
