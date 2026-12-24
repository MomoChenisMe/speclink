// 應用程式設定的分類目錄（desktop-settings-mode design D1）；專案設定的在 @speclink/ui 的 project-settings。
// 分類帶各頁列標籤的 i18n 鍵——分類欄搜尋以分類名與這些列標籤做大小寫不敏感比對。
import {
  Info,
  RefreshCw,
  Server,
  Settings2,
  SquareTerminal,
  type LucideIcon,
} from "lucide-react";

export interface AppSettingsCategory {
  id: "general" | "updates" | "cli" | "servers" | "about";
  labelKey: string;
  icon: LucideIcon;
  /** app＝「應用程式」群組；about＝其後的「關於」群組（desktop-about-page design D4）。 */
  group: "app" | "about";
  /** 該頁各列標籤的 i18n 鍵。 */
  rows: string[];
}

export type SettingsSection = AppSettingsCategory["id"];

export const APP_SETTINGS_CATEGORIES: AppSettingsCategory[] = [
  {
    id: "general",
    labelKey: "settings.section.general",
    icon: Settings2,
    group: "app",
    rows: ["settings.displayLanguage", "settings.appearance", "settings.shortcutsTitle"],
  },
  {
    id: "updates",
    labelKey: "settings.section.updates",
    icon: RefreshCw,
    group: "app",
    rows: [
      "updater.check",
      "updater.currentVersion",
      "updater.page.latest",
      "releaseNotes.open",
      "updater.page.autoCheck",
    ],
  },
  {
    id: "cli",
    labelKey: "settings.section.cli",
    icon: SquareTerminal,
    group: "app",
    rows: ["cliInstall.rowLabel", "cli.page.deployDir"],
  },
  {
    id: "servers",
    labelKey: "settings.section.servers",
    icon: Server,
    group: "app",
    rows: [
      "servers.page.addConnection",
      "servers.page.connectionsCard",
      "servers.page.defaultForNew",
      "servers.page.browserLogin",
      "servers.page.deviceLogin",
      "servers.page.pat",
    ],
  },
  {
    id: "about",
    labelKey: "settings.section.about",
    icon: Info,
    group: "about",
    rows: [
      "about.copyInfo",
      "about.source",
      "about.docs",
      "about.report",
      "about.license",
      "about.thirdParty",
    ],
  },
];

/** 分類欄搜尋：分類名或任一列標籤含查詢字串（大小寫不敏感）；空查詢全數保留。 */
export function matchAppSettings(
  query: string,
  t: (key: string) => string,
): AppSettingsCategory[] {
  const q = query.trim().toLowerCase();
  if (!q) return APP_SETTINGS_CATEGORIES;
  return APP_SETTINGS_CATEGORIES.filter((category) =>
    [category.labelKey, ...category.rows].some((key) => t(key).toLowerCase().includes(q)),
  );
}
