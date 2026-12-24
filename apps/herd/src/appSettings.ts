// app 自己的設定。欄位的意義見 apps/herd/core/src/settings.rs。
import { invoke } from "@tauri-apps/api/core";
import { applyThemePreference, readThemePreference } from "@speclink/ui";

export interface AppSettings {
  /** 這次打開時設定檔讀不出來，原本的內容保留在這裡。 */
  backup: string | null;
}

/** 套用外觀並讀取設定；在畫面出現之前呼叫，才不會先閃過系統的外觀。 */
export function loadSettings(): Promise<AppSettings> {
  applyThemePreference(readThemePreference());
  return invoke<AppSettings>("get_settings").catch(() => ({ backup: null }));
}
