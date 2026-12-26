// app 會自動更新自己寫進使用者電腦的檔案。每次打開只在第一次連上時檢查一次，更新了什麼以事件通知一次。
import { useEffect, useRef, useState, type ReactNode } from "react";
import { listen } from "@tauri-apps/api/event";
import { useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { UNTIL_CLOSED } from "./showError";

/** 連上時以 `read` 讀狀態，後端會趁第一次做檢查；回傳 `event` 說更新了什麼，沒有時是 null。 */
export function useStartupCheck<T>(event: string, connected: boolean, read: () => unknown): T | null {
  const [updated, setUpdated] = useState<T | null>(null);
  const [listening, setListening] = useState(false);
  // 通知只送一次，所以斷線時也繼續聽。
  useEffect(() => {
    const started = listen<T>(event, ({ payload }) => setUpdated(payload));
    void started.then(() => setListening(true));
    return () => void started.then((stop) => stop());
  }, [event]);
  // 先聽再讀，才不會漏掉更新的通知。
  useEffect(() => {
    if (connected && listening) void read();
  }, [connected, listening, read]);
  return updated;
}

/** 說明更新了什麼，留到使用者關閉。`id` 是提示的識別，`title` 是介面字典的鍵。 */
export function useUpdatedToast<T>(id: string, title: string, updated: T | null, describe: (updated: T) => ReactNode) {
  const { t } = useI18n();
  const latest = useRef(describe);
  latest.current = describe;
  useEffect(() => {
    if (updated !== null) toast(t(title), { id, ...UNTIL_CLOSED, description: latest.current(updated) });
  }, [id, title, updated, t]);
}
