import { useState } from "react";
import { NavItem, StatusDot, useI18n } from "@speclink/ui";

import { SETTINGS_CATEGORIES, type SettingsPageProps } from "../settingsCatalog";

/** 設定頁：左側是分類，右側一次顯示一頁。「完成」與 Esc 在 App。 */
export function SettingsView(page: SettingsPageProps) {
  const { t } = useI18n();
  const [current, setCurrent] = useState(SETTINGS_CATEGORIES[0]);

  return (
    <div className="flex min-h-0 flex-1">
      <nav aria-label={t("settings.categories")} className="flex w-44 shrink-0 flex-col gap-0.5 p-2">
        {SETTINGS_CATEGORIES.map((category) => (
          <NavItem
            key={category.label}
            icon={<category.icon />}
            label={t(category.label)}
            badge={
              category.hasNews?.(page) && (
                <span role="img" aria-label={t("settings.hasNews")} title={t("settings.hasNews")} className="ml-auto flex">
                  <StatusDot tone="warning" />
                </span>
              )
            }
            active={category === current}
            onClick={() => setCurrent(category)}
          />
        ))}
      </nav>
      <div className="min-w-0 flex-1 overflow-y-auto px-6 pb-6">
        <div className="mx-auto flex max-w-2xl flex-col gap-6">
          <current.page {...page} />
        </div>
      </div>
    </div>
  );
}
