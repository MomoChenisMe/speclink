// 「Herdr 用法」段落的狀態與動作。欄位的意義見 apps/herd/core/src/guide/files.rs。
import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type AgentId = "claude" | "codex" | "pi" | "antigravity";

export interface AgentStatus {
  id: AgentId;
  name: string;
  path: string;
  /** 還沒選過時是 null。 */
  enabled: boolean | null;
  state: "absent" | "current" | "outdated" | "newer" | "edited" | "broken";
  reason: string | null;
  shadowedBy: string | null;
  canRestore: boolean;
  kept: boolean;
}

export interface GuideStatus {
  version: number;
  content: string;
  agents: AgentStatus[];
}

export interface Written {
  id: AgentId;
  path: string;
  canRestore: boolean;
}

export interface Applied {
  written: Written[];
  failed: { id: AgentId; reason: string }[];
}

export interface DiffLine {
  kind: "same" | "old" | "new";
  text: string;
}

/** 失敗時 reject 一行字串：介面字典的鍵，或系統的原文；用 t() 顯示。 */
export const guide = {
  apply: (agents: AgentId[], replaceEdited = false) => invoke<Applied>("guide_apply", { agents, replaceEdited }),
  disable: (agent: AgentId) => invoke<void>("guide_disable", { agent }),
  keepMine: (agent: AgentId) => invoke<void>("guide_keep_mine", { agent }),
  restore: (agent: AgentId) => invoke<void>("guide_restore", { agent }),
  diff: (agent: AgentId) => invoke<DiffLine[]>("guide_diff", { agent }),
};

export interface GuideHandle {
  status: GuideStatus | null;
  /** 重讀狀態；`recheck` 時重新找一次裝了哪些 agent。 */
  refresh: (recheck?: boolean) => Promise<GuideStatus>;
  /** 連上時還沒選過、規則檔裡也沒有這一段的 agent。 */
  asking: AgentStatus[];
  /** 這次打開 app 時自動更新的檔案。 */
  updated: Written[];
}

export function useGuide(connected: boolean): GuideHandle {
  const [status, setStatus] = useState<GuideStatus | null>(null);
  const [asking, setAsking] = useState<AgentStatus[]>([]);
  const [updated, setUpdated] = useState<Written[]>([]);
  const refresh = useCallback(async (recheck = false) => {
    const next = await invoke<GuideStatus>("guide_status", { recheck });
    setStatus(next);
    return next;
  }, []);

  useEffect(() => {
    if (!connected) return;
    // 連上之後的第一次讀取會觸發啟動時的檢查；先聽再讀，才不會漏掉更新的通知。
    const listening = listen<Written[]>("guide-updated", (event) => setUpdated(event.payload));
    void listening
      .then(() => refresh())
      .then(({ agents }) => setAsking(agents.filter((agent) => agent.enabled === null && agent.state === "absent")));
    return () => void listening.then((stop) => stop());
  }, [connected, refresh]);

  return { status, refresh, asking, updated };
}
