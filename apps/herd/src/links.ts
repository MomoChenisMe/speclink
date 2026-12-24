import type { MouseEvent } from "react";

const linkOf = (event: MouseEvent) => (event.target as HTMLElement).closest("a");

/** 給顯示 Markdown 的容器：按連結時交給 `open`，不讓視窗自己換頁。 */
export const linksTo = (open: (url: string) => void) => ({
  onClick: (event: MouseEvent) => {
    const url = linkOf(event)?.getAttribute("href");
    if (url === undefined) return;
    event.preventDefault();
    if (url) open(url);
  },
  // 右鍵選單的「打開連結」會繞過上面的檢查，讓視窗自己換頁。
  onContextMenu: (event: MouseEvent) => {
    if (linkOf(event)) event.preventDefault();
  },
});
