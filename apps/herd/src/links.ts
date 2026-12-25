import type { MouseEvent } from "react";

import { herd } from "./herdState";
import { useShowError } from "./showError";

const linkOf = (event: MouseEvent) => (event.target as HTMLElement).closest("a");

/** 給顯示 Markdown 的容器：按連結時交給 `open`，不讓視窗自己換頁。 */
export const linksTo = (open: (url: string) => void) => ({
  onClick: (event: MouseEvent) => {
    const url = linkOf(event)?.getAttribute("href");
    // 手冊連到別頁的連結，手冊自己已經換過去了。
    if (url === undefined || event.defaultPrevented) return;
    event.preventDefault();
    if (url) open(url);
  },
  // 右鍵選單的「打開連結」會繞過上面的檢查，讓視窗自己換頁。
  onContextMenu: (event: MouseEvent) => {
    if (linkOf(event)) event.preventDefault();
  },
});

/** 和 `linksTo` 相同，由瀏覽器打開；打不開時說明原因。 */
export function useWebLinks() {
  const showError = useShowError();
  return linksTo((url) => void herd.openUrl(url).catch(showError));
}
