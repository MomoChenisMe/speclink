import type { ReactNode } from "react";
import { SlidersHorizontal, WandSparkles } from "lucide-react";
import { Button, useI18n } from "@speclink/ui";

import { shortcutText } from "../shortcuts";
import type { OpenSkills } from "../skillPicker";
import { TopTabs } from "./TopTabs";

export interface ProjectBarProps {
  /** 左邊的頁籤；要放在 `Tabs` 裡。 */
  children: ReactNode;
  onSkills: OpenSkills;
  /** 打開專案設定；這個專案沒有時不畫。 */
  onSettings?: () => void;
  /** 正在專案設定裡：那顆按鈕是選取的，按了沒有作用。 */
  inSettings?: boolean;
  /** 排在最右邊。 */
  action?: ReactNode;
}

/** 專案主區最上面的一列：左邊是這個專案的頁面，右邊是對它做的事。空白處可以拖動視窗。 */
export function ProjectBar({ children, onSkills, onSettings, inSettings, action }: ProjectBarProps) {
  const { t } = useI18n();
  const actions = (
    <>
      <Button type="button" variant="subtle" size="sm" title={shortcutText("skills") ?? undefined} onClick={({ currentTarget }) => onSkills({ targets: [] }, currentTarget)}>
        <WandSparkles aria-hidden="true" className="h-3.5 w-3.5" />
        {t("picker.title")}
      </Button>
      {(onSettings || inSettings) && (
        <Button type="button" variant={inSettings ? "secondary" : "subtle"} size="sm" aria-pressed={inSettings} onClick={onSettings}>
          <SlidersHorizontal aria-hidden="true" className="h-3.5 w-3.5" />
          {t("projectSettings.title")}
        </Button>
      )}
      {action}
    </>
  );
  return (
    <div data-tauri-drag-region="deep" className="shrink-0 select-none">
      <TopTabs aria-label={t("page.label")} actions={actions}>
        {children}
      </TopTabs>
    </div>
  );
}

/** 還不知道有哪些頁面時的那一列。 */
export const BlankBar = () => <div data-tauri-drag-region="deep" className="h-[46px] shrink-0 border-b border-border" />;
