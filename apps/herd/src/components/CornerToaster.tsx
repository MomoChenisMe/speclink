import { useLayoutEffect, useState } from "react";
import { Toaster } from "@speclink/ui";

/** 沒有在看終端機時，離視窗的右邊與下面多遠。 */
const CORNER = { right: 16, bottom: 16 };
/** 看著終端機時，離那張卡的邊多遠。 */
const INSIDE = 8;

/**
 * 右下角的通知。`area` 是主區，沒有在看終端機時是 null。
 * 看著終端機時留在那張卡的角落：不蓋住右欄最下面的按鈕，也不蓋住卡片下面的快捷鍵提示。
 */
export function CornerToaster({ area }: { area: HTMLElement | null }) {
  const [offset, setOffset] = useState(CORNER);
  useLayoutEffect(() => {
    const card = area?.querySelector("[data-drop-zone=terminal]");
    if (!card) return setOffset(CORNER);
    const measure = () => {
      const { right, bottom } = card.getBoundingClientRect();
      setOffset({ right: window.innerWidth - right + INSIDE, bottom: window.innerHeight - bottom + INSIDE });
    };
    measure();
    const resized = new ResizeObserver(measure);
    resized.observe(card);
    return () => resized.disconnect();
  }, [area]);
  return <Toaster offset={offset} />;
}
