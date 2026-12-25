import { DetailActionsSlot, useI18n } from "@speclink/ui";

import type { ViewMode } from "../board";
import type { Detail } from "../detail";
import { BackButton } from "./BackButton";

export interface DetailHeaderProps {
  /** 「變更」頁停在哪一種看法。 */
  mode: ViewMode;
  /** 上一頁的詳情；沒有時會回到「變更」頁。 */
  previous: Detail | undefined;
  /** 從終端機旁邊打開的，會回到終端機。 */
  fromTerminal: boolean;
  onBack: () => void;
  /** 放右上角動作的位置，交給 `DetailActionsSlotProvider`。 */
  slotRef: (slot: HTMLDivElement | null) => void;
}

/** 回到「變更」頁的哪一種看法。 */
const BACK: Record<ViewMode, string> = { cards: "detail.backToBoard", roadmap: "detail.backToRoadmap", checks: "detail.backToChecks" };

/** 主區上方：左邊回到上一頁，右邊是這一頁詳情的動作。 */
export function DetailHeader({ mode, previous, fromTerminal, onBack, slotRef }: DetailHeaderProps) {
  const { t } = useI18n();
  const home = t(fromTerminal ? "detail.terminal" : BACK[mode]);
  return (
    <>
      <BackButton label={previous ? t("detail.backTo").replace("{name}", previous.name) : home} onBack={onBack} />
      {/* 視窗窄到放不下時換行，每個動作都還看得到。 */}
      <DetailActionsSlot ref={slotRef} className="ml-auto min-w-0 shrink flex-wrap justify-end pr-0" />
    </>
  );
}
