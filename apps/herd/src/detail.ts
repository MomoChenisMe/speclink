// 變更與討論的整頁詳情的資料與動作。欄位的意義見 apps/herd/core/src/detail.rs，和 Speclink Desktop 的詳情頁相同。
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  hasQuality,
  type AnalyzeReport,
  type ChangeItem,
  type ChangeMetaInfo,
  type DiscussionDocument,
  type DiscussionItem,
  type DocumentLocation,
  type StationTicket,
  type VerbDrawerResult,
} from "@speclink/ui";

import type { Row } from "./herdState";
import { changeAgents } from "./panelRules";

/** 主區打開的一頁詳情。 */
export interface Detail {
  kind: "change" | "discussion";
  name: string;
  /** 從哪個 agent 的終端機旁邊打開的；離開這一頁時回到它。 */
  from?: Row;
}

/** agent 標記的變更或討論；一般終端機與沒有標記的是 null。 */
export function workOf({ agent, work }: Row): Detail | null {
  if (agent === "terminal") return null;
  if (work.change) return { kind: "change", name: work.change };
  return work.discussion ? { kind: "discussion", name: work.discussion } : null;
}

const APPLYING = ["speclink-apply", "speclink-apply-with-worktree"];

/** 正在實作這個變更的 agent；有好幾個時是最早開的。 */
export const implementer = (change: ChangeItem, rows: Row[]): Row | undefined =>
  changeAgents(change, rows)
    .filter(({ state, work }) => state === "working" && APPLYING.includes(work.skill ?? ""))
    .sort((a, b) => a.created - b.created)[0];

const STATIONS = ["speclink-quality", "speclink-review", "speclink-verify"];

/** 使用者還沒選時，在終端機旁邊先看變更的哪一份；`skill` 是 agent 正在用的技能。 */
export function firstChangeDoc(change: ChangeItem, skill: string | null): string {
  if (hasQuality(change) && STATIONS.includes(skill ?? "")) return "quality";
  return change.totalTasks === 0 || skill === "speclink-propose" ? "proposal" : "tasks";
}

/** 使用者還沒選時，在終端機旁邊先看討論的哪一份。 */
export const firstDiscussionDoc = ({ status, concluded }: DiscussionItem) =>
  status === "open" || concluded === false ? "rounds" : "conclusion";

/**
 * 每個 agent 的每個變更與討論停在哪一份，右欄與放大後的整頁用同一個；關掉 app 就忘記。
 * 回傳的函式給詳情頁目前的文件，使用者還沒換過時是 `first`。
 */
export function useShownDocs() {
  const [chosen, setChosen] = useState<Record<string, string | undefined>>({});
  return (address: string, { kind, name }: Detail, first: string) => {
    const key = JSON.stringify([address, kind, name]);
    return { tab: chosen[key] ?? first, onTabChange: (tab: string) => setChosen((all) => ({ ...all, [key]: tab })) };
  };
}

export type ShownDocs = ReturnType<typeof useShownDocs>;

/** 要用別的 app 打開的那一份；在哪裡由後端查。`artifact` 是變更資料夾裡的檔案。 */
export type HerdDocument = { kind: "change"; name: string; artifact: string } | { kind: "discussion"; name: string };

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與引擎的原文；用 t() 顯示。 */
export const detail = {
  /** 還沒寫的文件是 null；檔案在、讀不到時失敗。 */
  document: (project: string, change: string, artifact: string) =>
    invoke<string | null>("change_document", { project, change, artifact }),
  capabilities: (project: string, change: string) => invoke<string[]>("change_capabilities", { project, change }),
  meta: (project: string, change: string) => invoke<ChangeMetaInfo | null>("change_meta", { project, change }),
  ticket: (project: string, change: string, station: "review" | "verify") =>
    invoke<StationTicket | null>("station_ticket", { project, change, station }),
  discussion: (project: string, slug: string) => invoke<DiscussionDocument | null>("discussion_document", { project, slug }),
  /** 驗證與分析的結果。 */
  analyze: (project: string, change: string) =>
    invoke<{ validate: VerbDrawerResult["validate"]; analyze: AnalyzeReport }>("analyze_change", { project, change }),
  /** 可以設成前置的變更。 */
  dependsCandidates: (project: string, change: string) => invoke<string[]>("depends_candidates", { project, change }),

  /** `task` 是任務的 ID；沒有 ID 的任務用它是第幾項，從 1 開始。 */
  setTaskDone: (project: string, change: string, task: string, done: boolean) =>
    invoke<void>("set_task_done", { project, change, task, done }),
  setAllTasks: (project: string, change: string, done: boolean) => invoke<void>("set_all_tasks", { project, change, done }),
  /** 把第 `from` 項移到第 `to` 項的前面或後面；沒有給 `before` 時由移動的方向決定。 */
  moveTask: (project: string, change: string, from: number, to: number, before?: boolean) =>
    invoke<void>("move_task", { project, change, from, to, before }),
  setDepends: (project: string, change: string, on: string[], remove: boolean) =>
    invoke<void>("set_change_depends", { project, change, on, remove }),
  /** 刪掉整個變更；已經開工時會被拒絕。 */
  remove: (project: string, change: string) => invoke<void>("delete_change", { project, change }),

  /** 檔案不在時是 null。 */
  locate: (project: string, document: HerdDocument) =>
    invoke<DocumentLocation | null>("document_location", { project, document }),
  open: (project: string, document: HerdDocument) => invoke<void>("open_document", { project, document }),
  reveal: (project: string, document: HerdDocument) => invoke<void>("reveal_document", { project, document }),
};
