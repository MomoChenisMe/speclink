import { ArrowLeft } from "lucide-react";
import { Button, DetailActionsSlot, useI18n, type BoardMode } from "@speclink/ui";

import type { Detail } from "../detail";

export interface DetailHeaderProps {
  /** 從看板還是路線圖打開的。 */
  mode: BoardMode;
  /** 上一頁的詳情；沒有時會回到看板或路線圖。 */
  previous: Detail | undefined;
  onBack: () => void;
  /** 放右上角動作的位置，交給 `DetailActionsSlotProvider`。 */
  slotRef: (slot: HTMLDivElement | null) => void;
}

/** 主區上方：左邊回到上一頁，右邊是這一頁詳情的動作。 */
export function DetailHeader({ mode, previous, onBack, slotRef }: DetailHeaderProps) {
  const { t } = useI18n();
  const home = t(mode === "cards" ? "detail.backToBoard" : "detail.backToRoadmap");
  return (
    <>
      <Button type="button" variant="ghost" size="sm" className="-ml-2 max-w-[40%] gap-1.5" onClick={onBack}>
        <ArrowLeft aria-hidden="true" className="h-4 w-4" />
        <span className="truncate">{previous ? t("detail.backTo").replace("{name}", previous.name) : home}</span>
      </Button>
      {/* 視窗窄到放不下時換行，每個動作都還看得到。 */}
      <DetailActionsSlot ref={slotRef} className="ml-auto min-w-0 shrink flex-wrap justify-end pr-0" />
    </>
  );
}
