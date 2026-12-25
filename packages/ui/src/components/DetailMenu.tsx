import type { ReactElement, ReactNode } from "react";
import { MoreHorizontal } from "lucide-react";

import { useI18n } from "../i18n";
import { Button } from "./ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "./ui/dropdown-menu";

/** 詳情頁標題列的「⋯」選單：變更與討論共用。 */
export function DetailMenu({ children }: { children: ReactNode }) {
  const { t } = useI18n();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" size="icon-sm" aria-label={t("detail.more")}>
          <MoreHorizontal className="h-4 w-4" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-72">
        {children}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/** 「⋯」選單項：圖示＋標籤，停用時項目下方以灰字列出原因（選單項不接 hover 提示）。 */
export function MenuAction({ icon, label, reason }: { icon: ReactElement; label: string; reason?: string }) {
  return (
    <span className="flex min-w-0 flex-col gap-0.5">
      <span className="flex items-center gap-2.5">
        {icon}
        <span data-menu-label>{label}</span>
      </span>
      {reason && (
        <span data-menu-reason className="pl-[26px] text-xs whitespace-normal text-muted-foreground">
          {reason}
        </span>
      )}
    </span>
  );
}
