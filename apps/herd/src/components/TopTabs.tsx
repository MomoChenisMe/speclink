import type { ComponentProps } from "react";
import { cn, TabsList } from "@speclink/ui";

/** 最上面那一列的頁籤，和左欄的標題列一樣高；專案主區與技能跳窗共用。 */
export const TopTabs = ({ className, ...props }: Omit<ComponentProps<typeof TabsList>, "variant">) => (
  <TabsList variant="strip" className={cn("h-[46px] shrink-0 px-2.5 py-0 [&>[role=tablist]]:gap-0.5", className)} {...props} />
);
