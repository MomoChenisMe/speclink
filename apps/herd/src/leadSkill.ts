// 統籌用的技能 `herdr-speclink-lead` 的狀態與動作。欄位的意義見 apps/herd/core/src/lead_skill.rs。
import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import type { FileDiff } from "./guide";
import { useShowError } from "./showError";

export interface LeadSkillStatus {
  state: "absent" | "current" | "outdated" | "newer" | "changed" | "unmanaged";
  /** app 加入過，之後也沒有移除。 */
  isOurs: boolean;
  /** 讀得到 `SKILL.md`，統籌者用得了。 */
  isUsable: boolean;
  /** 技能的資料夾。 */
  path: string;
  /** app 帶的這一版，與它的檔案。 */
  version: number;
  files: { name: string; text: string }[];
  /** `unmanaged` 的原因。 */
  reason: string | null;
  canRestore: boolean;
}

/** 失敗時 reject 一行字串，用 `reasonText` 顯示。 */
export const leadSkill = {
  /** `replaceChanged` 時，使用者改過的或不是 app 加入的也換掉。 */
  put: (replaceChanged: boolean) => invoke<void>("lead_skill_put", { replaceChanged }),
  remove: () => invoke<void>("lead_skill_remove"),
  restore: () => invoke<void>("lead_skill_restore"),
  diff: () => invoke<FileDiff[]>("lead_skill_diff"),
};

/** 還沒讀到時是 undefined；沒有安裝 Claude Code 時是 null。 */
type Known = LeadSkillStatus | null | undefined;

export interface LeadSkillHandle {
  status: Known;
  /** 重讀狀態；讀不到時說明原因，回傳 undefined。 */
  refresh: () => Promise<Known>;
  /** 這次打開 app 時自動更新了技能，是它的位置。 */
  updated: string | null;
}

export function useLeadSkill(connected: boolean): LeadSkillHandle {
  const [status, setStatus] = useState<Known>(undefined);
  const [updated, setUpdated] = useState<string | null>(null);
  const [listening, setListening] = useState(false);
  const showError = useShowError();
  const refresh = useCallback(async () => {
    try {
      const next = await invoke<LeadSkillStatus | null>("lead_skill_status");
      setStatus(next);
      return next;
    } catch (reason) {
      showError(reason);
    }
  }, [showError]);

  // 啟動時的檢查只做一次，更新的通知也只送一次，所以斷線時也繼續聽。
  useEffect(() => {
    const started = listen<string>("lead-skill-updated", (event) => setUpdated(event.payload));
    void started.then(() => setListening(true));
    return () => void started.then((stop) => stop());
  }, []);
  // 連上之後的第一次讀取會觸發啟動時的檢查；先聽再讀，才不會漏掉更新的通知。
  useEffect(() => {
    if (connected && listening) void refresh();
  }, [connected, listening, refresh]);

  return { status, refresh, updated };
}
