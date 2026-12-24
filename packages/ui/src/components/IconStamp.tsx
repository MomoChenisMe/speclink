import type { ReactNode } from "react";

import { Tooltip, TooltipContent, TooltipTrigger } from "./ui/tooltip";

/** 只有圖示的小章：`label` 是螢幕閱讀器念的名稱，`title` 是滑鼠停在上面時的說明，沒有給時就是名稱。
 *  要在 `TooltipProvider` 裡面。 */
export function IconStamp({
  label,
  title = label,
  className,
  children,
}: {
  label: string;
  title?: string;
  className?: string;
  children?: ReactNode;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span role="img" aria-label={label} className={className}>
          {children}
        </span>
      </TooltipTrigger>
      <TooltipContent>{title}</TooltipContent>
    </Tooltip>
  );
}
