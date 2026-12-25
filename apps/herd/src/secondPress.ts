import { useRef, type MouseEvent } from "react";

/**
 * 連按兩下時，第一下可能換掉了畫面，第二下就落在剛出現的東西上。加在它身上：出現之後還沒被按過時，
 * 第二下不管落在哪個按鈕都不算，也不拿走焦點。`hidden` 是它現在藏著，再出現時重新算。
 */
export function useIgnoreSecondPress(hidden = false) {
  const fresh = useRef(true);
  if (hidden) fresh.current = true;
  const ignore = (event: MouseEvent) => {
    if (event.detail < 2) fresh.current = false;
    else if (fresh.current) {
      event.preventDefault();
      event.stopPropagation();
    }
  };
  return { onMouseDownCapture: ignore, onClickCapture: ignore };
}
