// 設定頁的分類：一個分類一筆，依這個順序列出。
import type { ComponentType } from "react";
import { BookOpen, Info, Settings2, type LucideIcon } from "lucide-react";

import type { Appearance } from "./appSettings";
import type { GuideHandle } from "./guide";
import type { Connection } from "./herdState";
import { AboutPage } from "./views/settings/AboutPage";
import { GeneralPage } from "./views/settings/GeneralPage";
import { GuidePage } from "./views/settings/GuidePage";

/** 每一頁都拿到同一份資料，各取所需。 */
export interface SettingsPageProps {
  connection: Connection;
  appearance: Appearance;
  onAppearance: (appearance: Appearance) => void;
  guide: GuideHandle;
}

export interface SettingsCategory {
  /** 名稱在介面字典的鍵，也是頁標題。 */
  label: string;
  icon: LucideIcon;
  page: ComponentType<SettingsPageProps>;
}

export const SETTINGS_CATEGORIES: SettingsCategory[] = [
  { label: "settings.general", icon: Settings2, page: GeneralPage },
  { label: "settings.guide", icon: BookOpen, page: GuidePage },
  { label: "settings.about", icon: Info, page: AboutPage },
];
