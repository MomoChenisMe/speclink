import { Badge, Button, StatusDot, useI18n } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Row } from "../herdState";
import { stateLabel, stepText } from "./TerminalRow";

/** 一個 agent 縮成一顆：標誌、編號與狀態圓點。滑鼠提示寫出它正在做的事與狀態，按下它進入它的終端機。 */
export function AgentChip({ row, onOpen }: { row: Row; onOpen: () => void }) {
  const { t } = useI18n();
  const state = stateLabel(row);
  const doing = [stepText(row, t), state && t(state.key)].filter(Boolean).join(" · ");
  return (
    <Button type="button" variant="outline" size="sm" title={doing} className="gap-1.5 px-1.5" onClick={onOpen}>
      <AgentIcon agent={row.agent} /> <Badge variant="code">{row.address}</Badge>
      {state && <StatusDot tone={state.tone} />}
      <span className="sr-only"> {doing}</span>
    </Button>
  );
}
