import { useState } from "react";
import { ArrowLeft } from "lucide-react";
import { NavItem, SearchField, StatusDot, useI18n } from "@speclink/ui";

import { matchSettings, type SettingsCategory, type SettingsPageProps } from "../settingsCatalog";
import { ColumnFrame } from "./ColumnFrame";

export interface SettingsColumnProps {
  /** 和目前那一頁拿到的相同。 */
  page: SettingsPageProps;
  current: SettingsCategory;
  onSelect: (category: SettingsCategory) => void;
  onBack: () => void;
  onSearch: () => void;
}

/** 設定打開時的左欄：返回、搜尋與分類。搜尋只過濾分類，不換掉右側的那一頁。 */
export function SettingsColumn({ page, current, onSelect, onBack, onSearch }: SettingsColumnProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const categories = matchSettings(query, page, t);
  return (
    <ColumnFrame aria-label={t("settings.title")} onSearch={onSearch}>
      <div className="flex min-h-0 flex-1 flex-col overflow-y-auto px-2 pb-2.5 pt-0.5">
        <NavItem
          icon={<ArrowLeft />}
          label={<span className="font-semibold">{t("settings.title")}</span>}
          ariaLabel={t("settings.back")}
          onClick={onBack}
          className="mb-1.5 shrink-0"
        />
        <SearchField value={query} onChange={setQuery} label={t("settings.search")} placeholder={t("settings.search")} />
        <nav aria-label={t("settings.categories")} className="flex flex-col gap-0.5 pt-2">
          {categories.map((category) => (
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
              onClick={() => onSelect(category)}
            />
          ))}
        </nav>
        <p role="status" className="px-2.5 text-xs leading-7 text-muted-foreground">
          {categories.length === 0 && t("settings.noMatch")}
        </p>
      </div>
    </ColumnFrame>
  );
}
