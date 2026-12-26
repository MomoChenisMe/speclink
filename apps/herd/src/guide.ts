// 「Herdr 用法」段落的狀態與動作。欄位的意義見 apps/herd/core/src/guide/files.rs。
import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import type { AgentId } from "./herdState";
import { useShowError } from "./showError";

export interface AgentStatus {
  id: AgentId;
  path: string;
  /** 還沒選過時是 null。 */
  enabled: boolean | null;
  state: "absent" | "current" | "outdated" | "newer" | "edited" | "broken";
  /** 使用者改過這一段，不論是哪一版寫的。 */
  edited: boolean;
  reason: string | null;
  shadowedBy: string | null;
  canRestore: boolean;
  kept: boolean;
}

export interface GuideStatus {
  version: number;
  content: string;
  /** 規則檔的位置確定沒錯；不確定時只是猜的。 */
  certain: boolean;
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

/** 一個檔案的差異。 */
export interface FileDiff {
  name: string;
  lines: DiffLine[];
}

/** 失敗時 reject 一行字串：介面字典的鍵，或系統的原文；用 t() 顯示。 */
export const guide = {
  apply: (agents: AgentId[], replaceEdited = false) => invoke<Applied>("guide_apply", { agents, replaceEdited }),
  disable: (agent: AgentId) => invoke<void>("guide_disable", { agent }),
  keepMine: (agent: AgentId) => invoke<void>("guide_keep_mine", { agent }),
  restore: (agent: AgentId) => invoke<void>("guide_restore", { agent }),
  diff: (agent: AgentId) => invoke<DiffLine[]>("guide_diff", { agent }),
};

/** 讀寫規則檔失敗的原因。字典裡沒有的是系統的原文，補上可以怎麼做。 */
export function reasonText(reason: string, t: (key: string) => string): string {
  const text = t(reason);
  return text === reason ? t("guide.systemReason").replace("{reason}", reason) : text;
}

export interface GuideHandle {
  status: GuideStatus | null;
  /** 重讀狀態；`recheck` 時重新找一次裝了哪些 agent。讀不到時說明原因，回傳 null。 */
  refresh: (recheck?: boolean) => Promise<GuideStatus | null>;
  /** 連上時還沒選過、規則檔裡也沒有這一段的 agent。 */
  asking: AgentStatus[];
  /** 這次打開 app 時自動更新的檔案。 */
  updated: Written[];
}

export function useGuide(connected: boolean): GuideHandle {
  const [status, setStatus] = useState<GuideStatus | null>(null);
  const [asking, setAsking] = useState<AgentStatus[]>([]);
  const [updated, setUpdated] = useState<Written[]>([]);
  const [listening, setListening] = useState(false);
  const showError = useShowError();
  const refresh = useCallback(
    async (recheck = false) => {
      try {
        const next = await invoke<GuideStatus>("guide_status", { recheck });
        setStatus(next);
        return next;
      } catch (reason) {
        showError(reason);
        return null;
      }
    },
    [showError],
  );

  // 啟動時的檢查只做一次，更新的通知也只送一次，所以斷線時也繼續聽。
  useEffect(() => {
    const started = listen<Written[]>("guide-updated", (event) => setUpdated(event.payload));
    void started.then(() => setListening(true));
    return () => void started.then((stop) => stop());
  }, []);

  useEffect(() => {
    // 連上之後的第一次讀取會觸發啟動時的檢查；先聽再讀，才不會漏掉更新的通知。
    if (!connected || !listening) return;
    void refresh().then((next) => {
      // 不確定規則檔在哪裡時不問：同意之後會寫到猜的位置。
      if (!next?.certain) return;
      setAsking(next.agents.filter((agent) => agent.enabled === null && agent.state === "absent"));
    });
  }, [connected, listening, refresh]);

  return { status, refresh, asking, updated };
}
