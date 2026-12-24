import type { ReactNode, SyntheticEvent } from "react";

const stop = (event: SyntheticEvent) => event.stopPropagation();

/**
 * 看板卡片最下面由宿主提供的內容，變更卡與討論卡共用；沒有內容時不佔位置。
 * 在裡面按下與點擊都留在裡面：選字不會變成拖曳卡片，也不會打開卡片。
 */
export function CardFooterSlot({ children }: { children?: ReactNode }) {
  if (!children) return null;
  return (
    <div data-card-footer className="cursor-auto" onPointerDown={stop} onClick={stop}>
      {children}
    </div>
  );
}
