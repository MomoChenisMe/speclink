import { useEffect, useState, type RefObject } from "react";

/**
 * 從終端機回到專案之後，鍵盤焦點放在主區上方正在看的頁籤。`page` 是主區正在看的專案；回傳正要回到哪一個，
 * 與指定它的函式，null 是不等了。第一次打開的專案要等它畫出來；使用者先去了別的地方時，不搶走焦點。
 */
export function useLanding(main: RefObject<HTMLElement | null>, page: string | null) {
  const [landing, setLanding] = useState<string | null>(null);
  const isLanding = landing !== null && landing === page;
  useEffect(() => {
    if (!isLanding) return;
    const land = () => {
      const isNowhere = document.activeElement === null || document.activeElement === document.body;
      const tab = main.current!.querySelector<HTMLElement>("[role=tab][aria-selected=true]");
      if (isNowhere && !tab) return;
      if (isNowhere) tab!.focus();
      setLanding(null);
    };
    const drawn = new MutationObserver(land);
    drawn.observe(main.current!, { childList: true, subtree: true });
    land();
    return () => drawn.disconnect();
  }, [isLanding, main]);
  return [landing, setLanding] as const;
}
