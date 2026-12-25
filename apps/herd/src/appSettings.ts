// app 自己的設定。欄位的意義見 apps/herd/core/src/settings.rs。
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { applyThemePreference, readThemePreference } from "@speclink/ui";

import { useShowError } from "./showError";

/** 按「開工」時在哪裡做；`ask` 是每次問。 */
export type StartIn = "ask" | "worktree" | "main";

export interface AppSettings {
  /** 這次打開時設定檔讀不出來，原本的內容保留在這裡。 */
  backup: string | null;
  startIn: StartIn;
}

/** 套用外觀並讀取設定；在畫面出現之前呼叫，才不會先閃過系統的外觀。 */
export function loadSettings(): Promise<AppSettings> {
  applyThemePreference(readThemePreference());
  return invoke<AppSettings>("get_settings").catch(() => ({ backup: null, startIn: "ask" }));
}

/** 存一項設定：存好之後才做 `saved`，失敗時說明原因。`busy` 是還在存。 */
function useSave() {
  const [busy, setBusy] = useState(false);
  const showError = useShowError();
  const save = async (command: string, value: Record<string, unknown>, saved: () => void) => {
    setBusy(true);
    await invoke<void>(command, value).then(saved, showError);
    setBusy(false);
  };
  return { busy, save };
}

export type NotifyKind = "waiting" | "done";
export type NotifySettings = Record<NotifyKind, boolean>;

/** 要收到哪些通知；還沒讀到時 `notify` 是 null。 */
export function useNotifySettings() {
  const [notify, setNotify] = useState<NotifySettings | null>(null);
  const { busy, save } = useSave();
  const showError = useShowError();
  useEffect(() => {
    invoke<{ notify: NotifySettings }>("get_settings").then((settings) => setNotify(settings.notify), showError);
  }, [showError]);
  const set = (kind: NotifyKind, on: boolean) =>
    save("set_notify", { kind, on }, () => setNotify((now) => now && { ...now, [kind]: on }));
  return { notify, busy, set };
}

/** 按「開工」時在哪裡做。 */
export function useStartIn(saved: StartIn) {
  const [value, setValue] = useState(saved);
  const { busy, save } = useSave();
  const choose = (next: StartIn) => save("set_start_in", { value: next }, () => setValue(next));
  return { value, busy, choose };
}

export type StartInHandle = ReturnType<typeof useStartIn>;
