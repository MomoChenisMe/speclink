// herdr-core（hc）新版的狀態與動作。欄位的意義見 apps/herd/core/src/updates.rs。
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { useBackendState } from "./herdState";
import { useShowError } from "./showError";

export interface CoreUpdateState {
  kind: "notConnected" | "notChecked" | "upToDate" | "needsNewerHerd" | "managed" | "available" | "updating";
  current: string | null;
  latest: string | null;
  notes: string | null;
  installedBy: string | null;
  command: string | null;
  checkedAt: number;
  lastError: string | null;
  skipped: boolean;
}

export interface CoreUpdateHandle {
  /** 還沒讀到時是 null。 */
  state: CoreUpdateState | null;
  /** 正在提示有新版：左欄下方與設定的分類用同一個條件。 */
  noticed: boolean;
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
  /** 從哪裡按都打開對話框，更新好了自己關閉。 */
  update: () => Promise<void>;
}

const NOTICED: CoreUpdateState["kind"][] = ["available", "managed", "needsNewerHerd", "updating"];

export function useCoreUpdate(): CoreUpdateHandle {
  const { t } = useI18n();
  const showError = useShowError();
  const state = useBackendState<CoreUpdateState>("core-update-state", "core_update_state");
  const [open, setOpen] = useState(false);
  const [started, setStarted] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const busy = started || state?.kind === "updating";

  const close = () => {
    setOpen(false);
    setFailure(null);
  };
  return {
    state,
    noticed: state !== null && !state.skipped && NOTICED.includes(state.kind),
    open: open || busy,
    busy,
    failure,
    show: () => setOpen(true),
    close,
    check: async () => void (await invoke("check_core_update").catch(showError)),
    skip: () => invoke<void>("skip_core_update").then(close, showError),
    update: async () => {
      const version = state?.latest ?? "";
      setOpen(true);
      setStarted(true);
      setFailure(null);
      try {
        await invoke("update_core");
        close();
        toast.success(t("update.done").replace("{version}", version));
      } catch (reason) {
        setFailure(String(reason));
      }
      setStarted(false);
    },
  };
}
