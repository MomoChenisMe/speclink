import type { ReactNode } from "react";
import { MoreHorizontal, type LucideIcon } from "lucide-react";

import { useI18n } from "../i18n";
import { Button } from "./ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "./ui/dropdown-menu";

export interface DetailMenuProps {
  /** 按鈕沒有外框，和旁邊的圖示鈕同一種；省略時有外框。 */
  frameless?: boolean;
  children: ReactNode;
}

/** 變更詳情標題列的「⋯」選單，兩種版面共用。 */
export function DetailMenu({ frameless = false, children }: DetailMenuProps) {
  const { t } = useI18n();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant={frameless ? "menu" : "outline"} size="icon-sm" aria-label={t("detail.more")}>
          <MoreHorizontal className="h-4 w-4" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-72">
        {children}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export interface MenuActionProps {
  icon: LucideIcon;
  label: string;
  /** 不能做的原因；給了就停用。 */
  reason?: string;
  /** 不必說明原因的停用。 */
  disabled?: boolean;
  destructive?: boolean;
  onSelect: () => void;
}

/** 「⋯」選單項：圖示＋標籤，停用時項目下方以灰字列出原因（選單項不接 hover 提示）。 */
export function MenuAction({ icon: Icon, label, reason, disabled, destructive, onSelect }: MenuActionProps) {
  return (
    <DropdownMenuItem
      variant={destructive ? "destructive" : undefined}
      className="h-auto py-1.5"
      disabled={disabled || reason !== undefined}
      onSelect={onSelect}
    >
      <span className="flex min-w-0 flex-col gap-0.5">
        <span className="flex items-center gap-2.5">
          <Icon />
          <span data-menu-label>{label}</span>
        </span>
        {reason && (
          <span data-menu-reason className="pl-[26px] text-xs whitespace-normal text-muted-foreground">
            {reason}
          </span>
        )}
      </span>
    </DropdownMenuItem>
  );
}
