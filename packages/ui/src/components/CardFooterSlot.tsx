import type { ReactNode, SyntheticEvent } from "react";

const stop = (event: SyntheticEvent) => event.stopPropagation();

/**
 * 看板卡片最下面由宿主提供的內容，變更卡與討論卡共用；沒有內容時不佔位置。貼齊卡片的左右與底部，和卡片
 * 自己的內容之間一條分隔線，所以要是卡片內容區（內距 12px）的最後一個。
 * 在裡面按下與點擊都留在裡面：選字不會變成拖曳卡片，也不會打開卡片。
 */
export function CardFooterSlot({ children }: { children?: ReactNode }) {
  if (!children) return null;
  return (
    <div
      data-card-footer
      className="-mx-3 -mb-3 cursor-auto rounded-b-[11px] border-t border-border bg-sidebar"
      onPointerDown={stop}
      onClick={stop}
    >
      {children}
    </div>
  );
}
