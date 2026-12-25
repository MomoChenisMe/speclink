// herdr-core（hc）新版的狀態與動作。欄位的意義見 apps/herd/core/src/updates.rs。
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { useBackendState } from "./herdState";
import { useShowError } from "./showError";

export interface CoreUpdateState {
  kind: "notConnected" | "notChecked" | "upToDate" | "needsNewerHerd" | "managed" | "available" | "updating" | "overdue";
  current: string | null;
  latest: string | null;
  notes: string | null;
  installedBy: string | null;
  command: string | null;
  checkedAt: number;
  lastError: string | null;
  skipped: boolean;
}

/** 使用者按過「知道了」的版本。和「略過這一版」不同：左欄那一行還在。 */
const SEEN_KEY = "speclink-herd.core-update-seen";

function readSeen(): string | null {
  try {
    return localStorage.getItem(SEEN_KEY);
  } catch {
    return null;
  }
}

/** 有新版，還沒開始更新。 */
export const isNew = ({ kind }: CoreUpdateState) => kind === "available" || kind === "managed" || kind === "needsNewerHerd";

export interface CoreUpdateHandle {
  /** 還沒讀到時是 null。 */
  state: CoreUpdateState | null;
  /** 正在提示有新版：左欄下方與設定的分類用同一個條件。 */
  noticed: boolean;
  /** 右下角有提示卡：這一版還沒按過「知道了」，對話框也沒有開著。 */
  announced: boolean;
  /** 對話框開著。更新中一定開著，蓋住後面「hc 沒在執行」的說明。 */
  open: boolean;
  busy: boolean;
  /** 上一次更新失敗的原因。 */
  failure: string | null;
  show: () => void;
  close: () => void;
  /** 檢查失敗的原因在 `state.lastError`。 */
  check: () => Promise<void>;
  skip: () => Promise<void>;
  /** 收起提示卡，`version` 這一版之後不再出現。 */
  acknowledge: (version: string | null) => void;
  /** 從哪裡按都打開對話框，更新好了自己關閉。 */
  update: () => Promise<void>;
}

export function useCoreUpdate(): CoreUpdateHandle {
  const { t } = useI18n();
  const showError = useShowError();
  const state = useBackendState<CoreUpdateState>("core-update-state", "core_update_state");
  const [open, setOpen] = useState(false);
  const [started, setStarted] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const [seen, setSeen] = useState(readSeen);
  const overdue = state?.kind === "overdue";
  const busy = started || state?.kind === "updating";
  // 等太久時後端不再擋住畫面，但 `update_core` 要等到有結果才回傳。
  useEffect(() => {
    if (overdue) setStarted(false);
  }, [overdue]);
  // 已經是最新時，上一次的失敗不再成立；不清掉的話，下一次出新版時會又冒出來。
  const upToDate = state?.kind === "upToDate";
  useEffect(() => {
    if (upToDate) setFailure(null);
  }, [upToDate, failure]);

  const close = () => {
    setOpen(false);
    setFailure(null);
  };
  const noticed = state !== null && !state.skipped && (isNew(state) || state.kind === "updating" || overdue);
  return {
    state,
    noticed,
    announced: noticed && isNew(state) && state.latest !== seen && !open && !busy,
    open: open || busy,
    busy,
    failure,
    show: () => setOpen(true),
    close,
    check: async () => void (await invoke("check_core_update").catch(showError)),
    skip: () => invoke<void>("skip_core_update", { version: state?.latest }).then(close, showError),
    acknowledge: (version) => {
      setSeen(version);
      try {
        localStorage.setItem(SEEN_KEY, version ?? "");
      } catch {
        // 記不住時，重開 app 會再出現一次。
      }
    },
    update: async () => {
      setOpen(true);
      setStarted(true);
      setFailure(null);
      try {
        const version = await invoke<string>("update_core");
        close();
        toast.success(t("update.done").replace("{version}", version));
      } catch (reason) {
        setFailure(String(reason));
      }
      setStarted(false);
    },
  };
}
