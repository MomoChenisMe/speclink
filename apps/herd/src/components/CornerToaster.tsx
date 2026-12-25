import { useLayoutEffect, useState } from "react";
import { Toaster } from "@speclink/ui";

import { zoneSelector } from "../dropZone";
import { useMeasured } from "../measured";

/** 沒有在看終端機時，離視窗的右邊與下面多遠。 */
const CORNER = { right: 16, bottom: 16 };
/** 看著終端機時，離那張卡的邊多遠。 */
const INSIDE = 8;

/**
 * 右下角的通知，一次只看得到一則。`area` 是主區，沒有在看終端機時是 null。
 * 看著終端機時留在那張卡的角落：不蓋住右欄最下面的按鈕，也不蓋住卡片下面的快捷鍵提示。
 */
export function CornerToaster({ area }: { area: HTMLElement | null }) {
  const [card, setCard] = useState<HTMLElement | null>(null);
  const [offset, setOffset] = useState(CORNER);
  useLayoutEffect(() => setCard(area && area.querySelector<HTMLElement>(zoneSelector("terminal"))), [area]);
  useMeasured(card, (element) => {
    const { right, bottom } = element.getBoundingClientRect();
    setOffset({ right: window.innerWidth - right + INSIDE, bottom: window.innerHeight - bottom + INSIDE });
  });
  return (
    // 關閉之後會把焦點還回去的通知不必管；其他的（更新的提示卡）按下時就不能拿走，使用者可能正在終端機裡打字。
    <div
      className="contents"
      onMouseDown={(event) => (event.target as Element).closest("[data-dismissible=false]") && event.preventDefault()}
    >
      <Toaster offset={card ? offset : CORNER} />
    </div>
  );
}
