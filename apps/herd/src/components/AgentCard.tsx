import { Card, useI18n } from "@speclink/ui";

import { AgentLine } from "./CardAgent";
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
    <Card size="nested" interactive className="relative overflow-hidden bg-sidebar">
      <AgentLine
        row={row}
        writesState
        onOpen={onOpen}
        heading={
          <span title={nameText(row, t)} className="truncate font-semibold">
            <RowName row={row} />
          </span>
        }
        onClosed={onClosed}
      >
        <LastLines lines={lines} />
        {row.agent !== "terminal" && <Say row={row} draft={draft} onDraft={onDraft} />}
      </AgentLine>
    </Card>
  );
}
