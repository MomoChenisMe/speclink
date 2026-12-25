// 規格、手冊與已封存三頁的資料，只讀不寫。欄位的意義見 apps/herd/core/src/library.rs，和 Speclink Desktop 的三頁相同。
import { useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { ManualIndex, SpecItem, StationTicket } from "@speclink/ui";

import { useLatest } from "./latest";

/** 失敗時 reject 一行字串：介面字典的鍵，或系統的原文；用 t() 顯示。沒有那一份時是 null。 */
export const library = {
  specs: async (project: string) => (await invoke<{ specs: SpecItem[] }>("list_specs", { project })).specs,
  spec: (project: string, name: string) => invoke<string | null>("spec_document", { project, name }),
  manual: (project: string) => invoke<ManualIndex>("list_manual_pages", { project }),
  /** 一頁手冊的內文；`slug` 是檔名，不含副檔名。 */
  manualPage: (project: string, slug: string) => invoke<string | null>("manual_page", { project, slug }),
  /** `change` 是封存目錄的名稱，帶日期。 */
  archivedDocument: (project: string, change: string, artifact: string) =>
    invoke<string | null>("archived_document", { project, change, artifact }),
  archivedCapabilities: (project: string, change: string) => invoke<string[]>("archived_capabilities", { project, change }),
  archivedTicket: (project: string, change: string, station: "review" | "verify") =>
    invoke<StationTicket | null>("archived_ticket", { project, change, station }),
};

/** 正式規格的清單；`reads` 是看板讀過幾次，每多一次就重讀。 */
export const useSpecList = (project: string, reads: number) =>
  useLatest(useCallback(() => library.specs(project), [project]), reads);

/** 手冊有哪些頁；和 `useSpecList` 一樣跟著看板重讀。 */
export const useManual = (project: string, reads: number) =>
  useLatest(useCallback(() => library.manual(project), [project]), reads);

/** 內文提到的規格要有這一份才打得開；還沒讀到或讀不到時沒有，只是不能點。 */
export const useSpecNames = (project: string, reads: number) => useSpecList(project, reads).data?.map(({ id }) => id);
