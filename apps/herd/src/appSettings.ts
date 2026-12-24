// app 自己的設定。欄位的意義見 apps/herd/core/src/settings.rs。
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { applyThemePreference, readThemePreference } from "@speclink/ui";

import { useShowError } from "./showError";

export interface AppSettings {
  /** 這次打開時設定檔讀不出來，原本的內容保留在這裡。 */
  backup: string | null;
}

/** 套用外觀並讀取設定；在畫面出現之前呼叫，才不會先閃過系統的外觀。 */
export function loadSettings(): Promise<AppSettings> {
  applyThemePreference(readThemePreference());
  return invoke<AppSettings>("get_settings").catch(() => ({ backup: null }));
}

export type NotifyKind = "waiting" | "done";

export interface NotifySettings {
  notify: Record<NotifyKind, boolean>;
  /** flockbell 正在執行，由它通知。 */
  flockbell: boolean;
}

/** 多久看一次 flockbell 是不是開了或結束了。 */
const RECHECK_MS = 10_000;

/** 通知的設定；還沒讀到時是 null。`set` 失敗時說明原因，設定不變。 */
export function useNotifySettings() {
  const [settings, setSettings] = useState<NotifySettings | null>(null);
  const showError = useShowError();
  /** 改過幾次。重讀的回應可能比較晚到，不能蓋掉剛改的。 */
  const changes = useRef(0);
  useEffect(() => {
    const read = () => {
      const before = changes.current;
      invoke<NotifySettings>("get_settings").then((next) => {
        if (changes.current === before) setSettings(next);
      }, showError);
    };
    read();
    const timer = setInterval(read, RECHECK_MS);
    return () => clearInterval(timer);
  }, [showError]);
  const set = (kind: NotifyKind, on: boolean) =>
    invoke<void>("set_notify", { kind, on }).then(() => {
      changes.current += 1;
      setSettings((now) => now && { ...now, notify: { ...now.notify, [kind]: on } });
    }, showError);
  return { settings, set };
}
