// 打開 acme-web 的看板，以及看板測試共用的卡片。
import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ChangeItem, DiscussionItem } from "@speclink/ui";
import { expect } from "vitest";

import type { Board } from "../board";
import type { Row } from "../herdState";
import { fakeTerminals, listed } from "./fakeTerminals";
import { board, group, openApp } from "./openApp";

/** 提案中、還沒做任何任務的變更。 */
export function change(name: string, extra: Partial<ChangeItem> = {}): ChangeItem {
  return {
    name,
    status: "in-progress",
    stage: "proposed",
    totalTasks: 8,
    completedTasks: 0,
    codeTotal: 8,
    codeComplete: 0,
    codeRemaining: 8,
    wave: 1,
    blockedBy: [],
    ...extra,
  };
}

/** 進行中的變更，做了 `done` 項。 */
export const started = (name: string, done = 3, extra: Partial<ChangeItem> = {}) =>
  change(name, { stage: "in-progress", startedAt: "2026-12-20", completedTasks: done, ...extra });

export const ROOT = "/work/acme-web";
export const COPY = { branch: "speclink/bulk-export", path: "/work/acme-web.worktrees/bulk-export" };
/** 程式任務都做完了，還剩手動任務。 */
export const coded = { completedTasks: 7, codeTotal: 7, codeComplete: 7, codeRemaining: 0 };
export const ready = { stage: "ready", completedTasks: 8, codeComplete: 8, codeRemaining: 0 } as const;
export const stamped = { reviewStatus: "reviewed", verifyStatus: "verified" } as const;

/** 開著 worktree 流程的專案。 */
export const flow = (changes: ChangeItem[], extra: Partial<Board> = {}) => board(changes, { worktree: true, ...extra });

export function talk(slug: string, extra: Partial<DiscussionItem> = {}): DiscussionItem {
  return { slug, topic: `談 ${slug}`, status: "open", rounds: 1, created: "2026-12-20", promotedTo: [], ...extra };
}

/** 後端目前的看板；`failure` 不是 null 時讀不到。 */
export interface Backend {
  board: Board;
  failure: string | null;
}

/** 點左欄的 acme-web，等到看板畫出來。 */
export async function openBoard(
  first: Board = board(),
  rows: Row[] = [],
  commands: Parameters<typeof openApp>[1] = {},
  settings: Parameters<typeof openApp>[2] = {},
) {
  const terminals = fakeTerminals();
  const backend: Backend = { board: first, failure: null };
  const app = openApp(
    listed(rows),
    {
      ...terminals.commands,
      read_board: () => (backend.failure === null ? backend.board : Promise.reject(backend.failure)),
      ...commands,
    },
    settings,
  );
  await openProject();
  await waitFor(() => expect(column("proposed")).toBeTruthy());
  // 啟動時的讀取都做完：很短的測試結束前才不會又來一次更新。
  await waitFor(() => expect(app.calls("guide_status")).toHaveLength(1));
  return { app, backend, terminals, setRows: (next: Row[]) => app.send(listed(next)) };
}

export const openProject = async (name = "acme-web") =>
  userEvent.click(within(await group(name)).getByRole("button", { name }));

export const column = (id: string) => document.querySelector<HTMLElement>(`[data-column="${id}"]`)!;
/** 一欄裡的卡片名稱，由上到下。 */
export const cardsIn = (id: string) =>
  [...column(id).querySelectorAll("[data-change], [data-discussion]")].map(
    (card) => card.getAttribute("data-change") ?? card.getAttribute("data-discussion"),
  );
/** 變更或討論的卡片。 */
export const cardOf = (name: string) =>
  document.querySelector<HTMLElement>(`[data-change="${name}"], [data-discussion="${name}"]`)!;
/** 卡片上的一個 agent。 */
export const agentOn = (name: string, address: string) =>
  within(within(cardOf(name)).getByRole("group", { name: address }));
/** 卡片上 agent 的編號，由上到下。 */
export const agentsOn = (name: string) =>
  within(cardOf(name)).queryAllByRole("group").map((one) => one.getAttribute("aria-label"));
/** 整頁詳情的外框；沒有打開詳情時是 null。 */
export const detailPage = () => document.querySelector<HTMLElement>("[data-change-detail], [data-discussion-detail]");
/** 整頁詳情是哪一個變更或討論；沒有打開詳情時沒有值。 */
export const detailName = () => detailPage()?.querySelector("[data-detail-identity] h1")?.textContent;
/** 整頁詳情標題列右邊的動作，畫在外框的外面。 */
export const detailActions = () => within(document.querySelector<HTMLElement>("[data-detail-actions]")!);
/** 打開卡片上的「⋯」；沒有下一步那一列時，卡片的項目在 `button` 那個 agent 的「⋯」裡。 */
export const openCardMenu = async (name: string, button = name) => {
  await userEvent.click(within(cardOf(name)).getByRole("button", { name: `${button} 的選單` }));
  return within(await screen.findByRole("menu"));
};
