// app 自己的設定。欄位的意義見 apps/herd/core/src/settings.rs。
import { invoke } from "@tauri-apps/api/core";
import { applyThemePreference } from "@speclink/ui";

export type Appearance = "system" | "light" | "dark";

export interface AppSettings {
  appearance: Appearance;
  /** 這次打開時設定檔讀不出來，原本的內容保留在這裡。 */
  backup: string | null;
}

export const saveAppearance = (appearance: Appearance) => invoke<void>("set_appearance", { appearance });

export const applyAppearance = (appearance: Appearance) =>
  applyThemePreference(appearance === "system" ? null : appearance);

/** 讀取設定並套用外觀；在畫面出現之前呼叫，才不會先閃過系統的外觀。 */
export async function loadSettings(): Promise<AppSettings> {
  const settings = await invoke<AppSettings>("get_settings").catch(
    (): AppSettings => ({ appearance: "system", backup: null }),
  );
  applyAppearance(settings.appearance);
  return settings;
}
