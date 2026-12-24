import type { ReactNode } from "react";
import { Ellipsis, FileText, Undo2 } from "lucide-react";
import {
  Button,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
  useI18n,
} from "@speclink/ui";

import { TALL_MENU } from "./ModelPicker";

/** 看板卡片上的「⋯」選單。`name` 是 agent 的編號，或這張卡片的變更或討論的名稱。 */
export function CardMenu({ name, children }: { name: string; children: ReactNode }) {
  const { t } = useI18n();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button type="button" variant="subtle" size="icon-xs" aria-label={t("column.menu").replace("{name}", name)}>
          <Ellipsis aria-hidden="true" className="h-4 w-4" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className={TALL_MENU}>
        {children}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function DetailItem({ onSelect }: { onSelect: () => void }) {
  const { t } = useI18n();
  return (
    <DropdownMenuItem onSelect={onSelect}>
      <FileText />
      <span>{t("detail.see")}</span>
    </DropdownMenuItem>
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
