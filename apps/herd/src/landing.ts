import { useEffect, useState } from "react";

/** 焦點不在任何東西上：使用者沒有先去別的地方，可以移動它。 */
export const isFocusNowhere = () => document.activeElement === null || document.activeElement === document.body;

/**
 * 從終端機回到專案之後，鍵盤焦點放在主區上方正在看的頁籤。`page` 是主區正在看的專案；回傳正要回到哪一個，
 * 與指定它的函式，null 是不等了。第一次打開的專案要等它畫出來；使用者先去了別的地方時，不搶走焦點。
 */
export function useLanding(main: HTMLElement | null, page: string | null) {
  const [landing, setLanding] = useState<string | null>(null);
  const isLanding = landing !== null && landing === page;
  useEffect(() => {
    if (!isLanding || !main) return;
    const land = () => {
      const tab = main.querySelector<HTMLElement>("[role=tab][aria-selected=true]");
      if (isFocusNowhere()) {
        if (!tab) return;
        tab.focus();
      }
      setLanding(null);
    };
    const drawn = new MutationObserver(land);
    drawn.observe(main, { childList: true, subtree: true });
    land();
    return () => drawn.disconnect();
  }, [isLanding, main]);
  return [landing, setLanding] as const;
}
