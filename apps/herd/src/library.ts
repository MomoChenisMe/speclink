// 規格、手冊與已封存三頁的資料，只讀不寫。欄位的意義見 apps/herd/core/src/library.rs，和 Speclink Desktop 的三頁相同。
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { ManualIndex, SpecItem, StationTicket } from "@speclink/ui";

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

interface Shown<T> {
  /** 最後一次讀到的；還沒讀到時是 null。 */
  data: T | null;
  /** 最近一次讀不到的原因。 */
  problem: string | null;
}

/** 一份清單；`reads` 是看板讀過幾次，每多一次就重讀。 */
export function useList<T>(read: () => Promise<T>, reads: number): Shown<T> & { retry: () => void } {
  const [shown, setShown] = useState<Shown<T>>({ data: null, problem: null });
  const [retries, setRetries] = useState(0);
  /** 要求過幾次，和畫面上的是第幾次的回應。 */
  const asked = useRef(0);
  const answered = useRef(0);
  useEffect(() => {
    const mine = ++asked.current;
    const show = (next: Partial<Shown<T>>) => {
      // 舊的回應不能蓋掉新的。
      if (mine < answered.current) return;
      answered.current = mine;
      setShown((now) => ({ ...now, ...next }));
    };
    read().then(
      (data) => show({ data, problem: null }),
      (reason) => show({ problem: String(reason) }),
    );
  }, [reads, retries]);
  return { ...shown, retry: () => setRetries((n) => n + 1) };
}
