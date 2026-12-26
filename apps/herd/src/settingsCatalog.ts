// 設定頁的分類：一個分類一筆，依這個順序列出。
import type { ComponentType } from "react";
import { Bot, FileText, Info, RefreshCw, Settings2, type LucideIcon } from "lucide-react";
import { detectPlatform } from "@speclink/ui";

import { offered, type AgentsHandle } from "./agents";
import type { StartInHandle } from "./appSettings";
import type { CoreUpdateHandle } from "./coreUpdate";
import type { GuideHandle } from "./guide";
import type { Connection } from "./herdState";
import { LEAD_SKILL } from "./lead";
import type { LeadSkillHandle } from "./leadSkill";
import { hasShortcuts, SHORTCUT_NAMES } from "./shortcuts";
import { AboutPage } from "./views/settings/AboutPage";
import { AgentPage } from "./views/settings/AgentPage";
import { GeneralPage } from "./views/settings/GeneralPage";
import { GuidePage } from "./views/settings/GuidePage";
import { UpdatesPage } from "./views/settings/UpdatesPage";

/** 每一頁都拿到同一份資料，各取所需。 */
export interface SettingsPageProps {
  connection: Connection;
  guide: GuideHandle;
  leadSkill: LeadSkillHandle;
  agents: AgentsHandle;
  coreUpdate: CoreUpdateHandle;
  startIn: StartInHandle;
}

export interface SettingsCategory {
  /** 名稱在介面字典的鍵，也是頁標題。 */
  label: string;
  icon: LucideIcon;
  page: ComponentType<SettingsPageProps>;
  /** 那一頁現在有哪些列，搜尋時用：名稱在介面字典的鍵，或名稱本身。 */
  rows: (props: SettingsPageProps) => string[];
  /** 成立時分類旁有一個圓點，表示裡面有新版。 */
  hasNews?: (props: SettingsPageProps) => boolean;
}

const NOTIFY_ROWS = ["general.notify.waiting", "general.notify.done"];

export const SETTINGS_CATEGORIES: SettingsCategory[] = [
  {
    label: "settings.general",
    icon: Settings2,
    page: GeneralPage,
    rows: () => [
      "general.appearance",
      ...(detectPlatform() === "macos" ? NOTIFY_ROWS : []),
      ...(hasShortcuts() ? SHORTCUT_NAMES.map((name) => `shortcut.${name}`) : []),
    ],
  },
  {
    label: "settings.agent",
    icon: Bot,
    page: AgentPage,
    rows: ({ agents: { list } }) => [
      ...(list && offered(list, (key) => key).length > 0 ? ["agents.default"] : []),
      "startIn.label",
      ...(list?.agents ?? []).filter(({ installed }) => installed).map(({ id }) => `agent.${id}`),
      ...(list?.custom ?? []).map(({ name }) => name),
    ],
  },
  {
    label: "settings.guide",
    icon: FileText,
    page: GuidePage,
    rows: ({ guide: { status }, leadSkill }) => [
      ...(status?.agents ?? []).map(({ id }) => `agent.${id}`),
      "leadSkill.title",
      ...(leadSkill.status ? [LEAD_SKILL] : []),
    ],
  },
  {
    label: "settings.updates",
    icon: RefreshCw,
    page: UpdatesPage,
    rows: () => ["update.running", "update.latest", "update.checkedAt"],
    hasNews: ({ coreUpdate }) => coreUpdate.noticed,
  },
  {
    label: "settings.about",
    icon: Info,
    page: AboutPage,
    rows: () => ["Speclink Herd", "herdr-core", "about.license", "about.source", "about.report"],
  },
];

/** 名稱或任何一列的名稱裡有 `query` 的分類，不分大小寫；沒有輸入時是全部。 */
export function matchSettings(query: string, props: SettingsPageProps, t: (key: string) => string): SettingsCategory[] {
  const wanted = query.trim().toLowerCase();
  return SETTINGS_CATEGORIES.filter(({ label, rows }) =>
    [label, ...rows(props)].some((name) => t(name).toLowerCase().includes(wanted)),
  );
}
