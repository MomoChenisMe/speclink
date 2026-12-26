import type { ReactNode } from "react";
import { cn } from "@speclink/ui";

/** 寫入之前給使用者看的完整內容，可以捲動；`className` 決定最高多少。 */
export const WrittenContent = ({ label, className, children }: { label: string; className: string; children: ReactNode }) => (
  <div
    role="region"
    aria-label={label}
    tabIndex={0}
    className={cn("min-h-24 overflow-y-auto rounded-lg bg-muted px-3 py-2.5 font-mono text-[11.5px] leading-[1.7]", className)}
  >
    {children}
  </div>
);
