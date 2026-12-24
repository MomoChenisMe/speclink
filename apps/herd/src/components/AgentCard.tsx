import { useId } from "react";
import { Card, cn, NESTED_CARD_BUTTON, useI18n } from "@speclink/ui";

import { CloseButton } from "./CloseButton";
import { LastLines, type Lines } from "./LastLines";
import { Say, type SayProps } from "./Say";
import { RowState, RowTitle, stepText } from "./TerminalRow";

export interface AgentCardProps extends SayProps {
  lines: Lines | undefined;
  onOpen: () => void;
  onClosed: (reopens: boolean) => void;
}

/** 專案頁的一格：和左欄同一份名稱與狀態、最後幾行，以及傳一句話。點一格進入它的終端機。 */
export function AgentCard({ row, lines, draft, onDraft, onOpen, onClosed }: AgentCardProps) {
  const { t } = useI18n();
  const id = useId();
  return (
    <Card size="nested" interactive role="group" aria-labelledby={id} className="relative flex flex-col gap-2 p-3">
      <div className="flex items-start gap-2">
        <button
          type="button"
          id={id}
          data-card-title
          onClick={onOpen}
          className={cn("flex min-w-0 flex-1 flex-col gap-0.5 text-left", NESTED_CARD_BUTTON)}
        >
          <span className="flex h-7 items-center gap-2">
            <RowTitle row={row} />{" "}
            <span className="ml-auto shrink-0">
              <RowState row={row} />
            </span>
          </span>{" "}
          <span className="truncate text-xs text-muted-foreground">{stepText(row, t)}</span>
        </button>
        <span className="relative z-10 flex items-center gap-1.5">
          <CloseButton row={row} onClosed={onClosed} />
        </span>
      </div>
      <LastLines lines={lines} />
      {row.agent !== "terminal" && <Say row={row} draft={draft} onDraft={onDraft} />}
    </Card>
  );
}
