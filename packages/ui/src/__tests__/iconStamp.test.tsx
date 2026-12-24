// 只有圖示的小章：名稱要有角色，螢幕閱讀器才念得出來（add-herd-board design D3）。看板卡片的在 kanban.test。
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { expect, it, vi } from "vitest";

import type { ArchivedItem, SpecItem } from "../adapter";
import { ArchivedList } from "../components/ArchivedList";
import { IconStamp } from "../components/IconStamp";
import { SpecList } from "../components/SpecList";
import { TooltipProvider } from "../components/ui/tooltip";
import { I18nProvider } from "../i18n";

const names = (scope: string) => [...document.querySelectorAll(`${scope} [role="img"]`)].map((one) => one.getAttribute("aria-label"));
/** 有名稱、卻沒有角色的。 */
const silent = (scope: string) => [...document.querySelectorAll(`${scope} span[aria-label]:not([role])`)];

it("滑鼠停在上面時顯示說明；沒有給時就是名稱", async () => {
  render(
    <TooltipProvider delayDuration={0}>
      <IconStamp label="worktree" title="在 worktree speclink/x 中進行" className="shrink-0" />
      <IconStamp label="已審查" />
    </TooltipProvider>,
  );
  fireEvent.focus(screen.getByRole("img", { name: "worktree" }));
  await waitFor(() => expect(screen.getByRole("tooltip").textContent).toBe("在 worktree speclink/x 中進行"));
  fireEvent.blur(screen.getByRole("img", { name: "worktree" }));
  fireEvent.focus(screen.getByRole("img", { name: "已審查" }));
  await waitFor(() => expect(screen.getByRole("tooltip").textContent).toBe("已審查"));
});

it("已封存的變更與討論、規格清單：每個小章都有角色", () => {
  const change: ArchivedItem = {
    datedName: "2026-12-01-bulk-export",
    date: "2026-12-01",
    name: "bulk-export",
    tasksTotal: 3,
    tasksDone: 3,
    specCount: 2,
    createdBy: "Mei <mei@example.com>",
    fromDiscussions: ["export-format"],
    whyExcerpt: null,
    reviewStatus: "reviewed",
    verifyStatus: "verified",
  };
  const talk = { slug: "export-format", topic: "匯出", status: "promoted", rounds: 1, created: "2026-11-30", promotedTo: ["bulk-export"] } as const;
  const spec: SpecItem = { id: "export", modifiedAt: "2026-12-01", requirementCount: 7, purposeExcerpt: "匯出。", purposeTbd: false, traceCount: 3 };
  const { rerender } = render(
    <I18nProvider locale="zh-TW">
      <ArchivedList archived={[change]} archivedDiscussions={[{ ...talk, promotedTo: [...talk.promotedTo] }]} query="" onQuery={vi.fn()} onOpen={vi.fn()} />
    </I18nProvider>,
  );
  expect(names("[data-archived]")).toHaveLength(5);
  expect(silent("[data-archived]")).toEqual([]);
  fireEvent.mouseDown(screen.getByRole("tab", { name: /討論/ }));
  expect(names("[data-archived-discussion]")).toHaveLength(1);
  expect(silent("[data-archived-discussion]")).toEqual([]);
  rerender(
    <I18nProvider locale="zh-TW">
      <SpecList specs={[spec]} query="" onQuery={vi.fn()} onOpen={vi.fn()} />
    </I18nProvider>,
  );
  expect(names("")).toHaveLength(2);
});
