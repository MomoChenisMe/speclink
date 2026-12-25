import { useCallback, useEffect, useState } from "react";
import { ChevronDown, Tag } from "lucide-react";
import {
  Button,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
  useI18n,
  type ChangeItem,
} from "@speclink/ui";

import { board } from "../board";
import type { Row } from "../herdState";
import { useShowError } from "../showError";
import { TALL_MENU } from "./ModelPicker";

/** 「不標記」在選單裡的值。變更的名稱不會是空的。 */
const NONE = "";

export interface WorkChoicesProps {
  row: Row;
  /** 可以選的變更：這個專案還沒封存的。 */
  changes: ChangeItem[];
}

/** 選單裡的一段：換掉 agent 標記的變更。只改標籤，不影響它正在做的事。終端機卡與看板的卡片用同一份。 */
export function WorkChoices({ row: { address, work }, changes }: WorkChoicesProps) {
  const { t } = useI18n();
  const showError = useShowError();
  // 標記的是討論時，哪一個都不勾。
  const current = work.change ?? (work.discussion ? undefined : NONE);
  const choose = (name: string) => {
    // 沒有標記、但最後碰過一個變更的 agent 也在看板上：再選一次「不標記」要能清掉。
    const clears = name === NONE && Boolean(work.focus);
    if (name !== current || clears) void board.setWork(address, name || null).catch(showError);
  };
  return (
    <DropdownMenuRadioGroup aria-label={t("work.choose")} value={current} onValueChange={choose}>
      <DropdownMenuLabel aria-hidden="true">{t("work.choose")}</DropdownMenuLabel>
      <DropdownMenuRadioItem value={NONE}>{t("work.none")}</DropdownMenuRadioItem>
      {changes.map(({ name }) => (
        <DropdownMenuRadioItem key={name} value={name} className="font-mono">
          {name}
        </DropdownMenuRadioItem>
      ))}
    </DropdownMenuRadioGroup>
  );
}

export interface WorkMenuProps {
  /** agent 所在的專案。換專案時要重新掛載。 */
  project: string;
  row: Row;
  disabled: boolean;
}

/** 終端機卡上方的選單，寫出目前標記的變更。讀不到這個專案的變更時不出現，例如還沒有 Speclink。 */
export function WorkMenu({ project, row, disabled }: WorkMenuProps) {
  const { t } = useI18n();
  const [changes, setChanges] = useState<ChangeItem[] | null>(null);
  const read = useCallback(
    () => void board.read(project).then((now) => setChanges(now.changes)).catch(() => {}),
    [project],
  );
  useEffect(read, [read, row.address]);

  if (!changes) return null;
  const marked = row.work.change ?? row.work.discussion;
  const text = marked ?? t("work.unset");
  return (
    <DropdownMenu onOpenChange={(shown) => shown && read()}>
      <DropdownMenuTrigger asChild>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={disabled}
          aria-label={t("work.current").replace("{name}", text)}
          title={text}
          className="min-w-0 max-w-48 shrink"
        >
          <Tag aria-hidden="true" className="h-3.5 w-3.5 shrink-0" />
          <span className={marked ? "truncate font-mono" : "truncate"}>{text}</span>
          <ChevronDown aria-hidden="true" className="h-3.5 w-3.5 shrink-0" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className={TALL_MENU}>
        <WorkChoices row={row} changes={changes} />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
