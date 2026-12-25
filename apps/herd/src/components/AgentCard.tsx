import { Card, useI18n } from "@speclink/ui";

import { AgentLine } from "./CardAgent";
import { CloseButton } from "./CloseButton";
import { LastLines, type Lines } from "./LastLines";
import { Say, type SayProps } from "./Say";
import { nameText, RowName } from "./TerminalRow";

export interface AgentCardProps extends SayProps {
  lines: Lines | undefined;
  onOpen: () => void;
  onClosed: (reopens: boolean) => void;
}

/** 專案頁的一格：名稱，和看板卡片同一份的 agent、最後幾行，以及傳一句話。點一格進入它的終端機。 */
export function AgentCard({ row, lines, draft, onDraft, onOpen, onClosed }: AgentCardProps) {
  const { t } = useI18n();
  return (
    <Card size="nested" className="flex flex-col overflow-hidden">
      <div className="flex-1 bg-sidebar">
        <AgentLine
          row={row}
          onOpen={onOpen}
          heading={
            <span title={nameText(row, t)} className="truncate font-semibold">
              <RowName row={row} />
            </span>
          }
          actions={
            <span className="relative z-10 flex flex-wrap items-center justify-end gap-x-1.5">
              <CloseButton row={row} size="icon-xs" onClosed={onClosed} />
            </span>
          }
        >
          <LastLines lines={lines} />
          {row.agent !== "terminal" && <Say row={row} draft={draft} onDraft={onDraft} />}
        </AgentLine>
      </div>
    </Card>
  );
}
