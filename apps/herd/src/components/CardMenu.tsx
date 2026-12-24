import type { ReactNode } from "react";
import { Ellipsis, Undo2 } from "lucide-react";
import {
  Button,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
  useI18n,
} from "@speclink/ui";

/** 看板卡片上的「⋯」選單。`name` 是 agent 的編號，沒有 agent 時是變更的名稱。 */
export function CardMenu({ name, children }: { name: string; children: ReactNode }) {
  const { t } = useI18n();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button type="button" variant="subtle" size="icon-xs" aria-label={t("column.menu").replace("{name}", name)}>
          <Ellipsis aria-hidden="true" className="h-4 w-4" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent
        align="end"
        className="max-h-(--radix-dropdown-menu-content-available-height) overflow-y-auto"
      >
        {children}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function RevertItem({ onSelect }: { onSelect: () => void }) {
  const { t } = useI18n();
  return (
    <DropdownMenuItem onSelect={onSelect}>
      <Undo2 />
      <span>{t("common.revert")}</span>
    </DropdownMenuItem>
  );
}
