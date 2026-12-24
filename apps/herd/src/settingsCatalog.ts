// 設定頁的分類：一個分類一筆，依這個順序列出。
import type { ComponentType } from "react";
import { BookOpen, Bot, Info, RefreshCw, Settings2, type LucideIcon } from "lucide-react";

import type { AgentsHandle } from "./agents";
import type { CoreUpdateHandle } from "./coreUpdate";
import type { GuideHandle } from "./guide";
import type { Connection } from "./herdState";
import { AboutPage } from "./views/settings/AboutPage";
import { AgentPage } from "./views/settings/AgentPage";
import { GeneralPage } from "./views/settings/GeneralPage";
import { GuidePage } from "./views/settings/GuidePage";
import { UpdatesPage } from "./views/settings/UpdatesPage";
import type { WorkHandle } from "./work";

/** 每一頁都拿到同一份資料，各取所需。 */
export interface SettingsPageProps {
  connection: Connection;
  guide: GuideHandle;
  agents: AgentsHandle;
  coreUpdate: CoreUpdateHandle;
  work: Pick<WorkHandle, "startIn" | "chooseStartIn">;
}

export interface SettingsCategory {
  /** 名稱在介面字典的鍵，也是頁標題。 */
  label: string;
  icon: LucideIcon;
  page: ComponentType<SettingsPageProps>;
  /** 成立時分類旁有一個圓點，表示裡面有新版。 */
  hasNews?: (props: SettingsPageProps) => boolean;
}

export const SETTINGS_CATEGORIES: SettingsCategory[] = [
  { label: "settings.general", icon: Settings2, page: GeneralPage },
  { label: "settings.agent", icon: Bot, page: AgentPage },
  { label: "settings.guide", icon: BookOpen, page: GuidePage },
  { label: "settings.updates", icon: RefreshCw, page: UpdatesPage, hasNews: ({ coreUpdate }) => coreUpdate.noticed },
  { label: "settings.about", icon: Info, page: AboutPage },
];
