// 專案有沒有 Speclink，以及替還沒有的專案啟用。欄位的意義見 apps/herd/core/src/enable.rs。
import { invoke } from "@tauri-apps/api/core";

import type { AgentId } from "./herdState";

/** 能安裝技能的 agent，與技能放在專案的哪裡。 */
export interface Tool {
  id: AgentId;
  folder: string;
}

export type SpeclinkStatus = {
  later: boolean;
  /** 找得到 `speclink` 指令。 */
  command: boolean;
  tools: Tool[];
} & (
  | { state: "ready" | "none" | "remote" }
  | { state: "needsAdopt"; renames: boolean }
  | { state: "broken"; reason: string }
);

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與引擎的原文；用 t() 顯示。 */
export const speclink = {
  /** `recheck` 時重新找一次 `speclink` 指令。 */
  status: (project: string, recheck: boolean) => invoke<SpeclinkStatus>("project_speclink", { project, recheck }),
  enable: (project: string, tools: AgentId[]) => invoke<void>("enable_speclink", { project, tools }),
  later: (project: string) => invoke<void>("speclink_later", { project }),
};
