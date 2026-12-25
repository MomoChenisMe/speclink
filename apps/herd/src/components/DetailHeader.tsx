import { DetailActionsSlot, useI18n } from "@speclink/ui";

import type { ViewMode } from "../board";
import { titleOf, type Detail } from "../detail";
import { BackButton } from "./BackButton";
import { homeOf, type ProjectPage } from "./ProjectTabs";

export interface DetailHeaderProps {
  /** 從四頁的哪一頁打開的；「變更」頁再看停在哪一種看法。 */
  page: ProjectPage;
  mode: ViewMode;
  /** 上一頁的詳情；沒有時會回到打開它的那一頁。 */
  previous: Detail | undefined;
  /** 從終端機旁邊打開的，會回到終端機。 */
  fromTerminal: boolean;
  onBack: () => void;
  /** 放右上角動作的位置，交給 `DetailActionsSlotProvider`。 */
  slotRef: (slot: HTMLDivElement | null) => void;
}

/** 主區上方：左邊回到上一頁，右邊是這一頁詳情的動作。 */
export function DetailHeader({ page, mode, previous, fromTerminal, onBack, slotRef }: DetailHeaderProps) {
  const { t } = useI18n();
  const home = t(fromTerminal ? "detail.terminal" : `detail.backTo${homeOf(page, mode)}`);
  return (
    <>
      <BackButton label={previous ? t("detail.backTo").replace("{name}", titleOf(previous)) : home} onBack={onBack} />
      {/* 視窗窄到放不下時換行，每個動作都還看得到。 */}
      <DetailActionsSlot ref={slotRef} className="ml-auto min-w-0 shrink flex-wrap justify-end pr-0" />
    </>
  );
}
