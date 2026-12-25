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
  tools: Tool[];
} & (
  | { state: "ready" | "none" | "remote" }
  | { state: "needsAdopt"; renames: boolean }
  | { state: "broken"; reason: string }
);

/** 專案的頁面是看板，不是 agent 的清單。 */
export const isBoard = (state: SpeclinkStatus["state"] | undefined) => state === "ready";

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與引擎的原文；用 t() 顯示。 */
export const speclink = {
  status: (project: string) => invoke<SpeclinkStatus>("project_speclink", { project }),
  /** 找不找得到 `speclink` 指令，可能要等好幾秒；`recheck` 時重新找一次。 */
  command: (recheck: boolean) => invoke<boolean>("speclink_command", { recheck }),
  enable: (project: string, tools: AgentId[]) => invoke<void>("enable_speclink", { project, tools }),
  later: (project: string) => invoke<void>("speclink_later", { project }),
};
