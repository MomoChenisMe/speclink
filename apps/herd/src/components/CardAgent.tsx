import { useId, useState, type ReactNode } from "react";
import { ChevronDown, CircleStop, Copy, FolderOpen } from "lucide-react";
import {
  Button,
  Card,
  cn,
  DropdownMenuItem,
  DropdownMenuSeparator,
  NESTED_CARD_BUTTON,
  StatusDot,
  StatusText,
  useI18n,
  type ChangeItem,
  type StatusPillLabel,
} from "@speclink/ui";
import { toast } from "sonner";

import { AgentIcon } from "../agentIcons";
import { herd, INTERRUPT_NOTE, type Row } from "../herdState";
import { openFolderLabel } from "../openFolder";
import { useShowError } from "../showError";
import { CardMenu } from "./CardMenu";
import { CloseButton } from "./CloseButton";
import { LastLines, useLines } from "./LastLines";
import { Say, type SayProps } from "./Say";
import { stateLabel, stepText } from "./TerminalRow";
import { WorkChoices } from "./WorkMenu";

export interface AgentLineProps {
  row: Row;
  /** 沒有給時是它自己的狀態。 */
  status?: StatusPillLabel | null;
  onOpen: () => void;
  /** 編號旁邊的按鈕；要疊在整格的按鈕上面。 */
  actions?: ReactNode;
  /** 排在正在做的事下面。 */
  children?: ReactNode;
}

/** 一個 agent 的圖示、編號、狀態與正在做的那一步，看板的卡片與路線圖的列用同一份。點它進入它的終端機。 */
export function AgentLine({ row, status = stateLabel(row), onOpen, actions, children }: AgentLineProps) {
  const { address } = row;
  const { t } = useI18n();
  const id = useId();
  return (
    <Card size="nested" interactive role="group" aria-label={address} className="group/agent relative flex flex-col gap-1.5 p-2">
      <div className="flex items-center gap-1">
        <button
          type="button"
          id={`${id}-agent`}
          aria-labelledby={`${id}-agent ${id}-doing`}
          onClick={onOpen}
          className={cn("flex flex-auto shrink-0 items-center gap-1.5 text-xs", NESTED_CARD_BUTTON)}
        >
          <AgentIcon agent={row.agent} />
          <span className="text-muted-foreground">{address}</span>
          {status && <StatusDot tone={status.tone} />}
        </button>
        {actions}
      </div>
      {/* 自己一行：欄位窄時也寫得下在等什麼。 */}
      <p id={`${id}-doing`} className="flex gap-1.5 text-xs">
        <span className="truncate text-muted-foreground">{stepText(row, t)}</span>{" "}
        {status && <StatusText tone={status.tone}>{t(status.key)}</StatusText>}
      </p>
      {children}
    </Card>
  );
}

export interface CardAgentProps extends SayProps {
  /** 可以換成的變更。 */
  changes: ChangeItem[];
  expanded: boolean;
  onExpand: (expanded: boolean) => void;
  onOpen: () => void;
  onClosed: (reopens: boolean) => void;
}

/** 看板卡片上的一個 agent。展開後看得到最後幾行，並可以傳一句話。 */
export function CardAgent(props: CardAgentProps) {
  const { row, changes, draft, onDraft, expanded, onExpand, onOpen, onClosed } = props;
  const { address, folder } = row;
  const { t } = useI18n();
  const showError = useShowError();
  const [interrupting, setInterrupting] = useState(false);

  const interrupt = async () => {
    setInterrupting(true);
    try {
      const note = INTERRUPT_NOTE[await herd.interrupt(address)];
      if (note) toast.warning(t("card.interrupted").replace("{address}", address), { description: t(note) });
    } catch (reason) {
      showError(reason);
    } finally {
      setInterrupting(false);
    }
  };

  const actions = (
    <>
      {/* 「關閉？」要的位置比較寬，這時先收起另外兩個。 */}
      <span className="relative z-10 flex shrink-0 items-center group-has-data-[close=asking]/agent:hidden">
        <Button
          type="button"
          variant="subtle"
          size="icon-xs"
          aria-expanded={expanded}
          aria-label={t("card.peek").replace("{address}", address)}
          onClick={() => onExpand(!expanded)}
        >
          <ChevronDown aria-hidden="true" className={cn("h-4 w-4 transition-transform", expanded && "rotate-180")} />
        </Button>
        <CardMenu name={address}>
          <DropdownMenuItem disabled={row.state !== "working" || interrupting} onSelect={() => void interrupt()}>
            <CircleStop />
            <span>{t("terminal.interrupt")}</span>
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => void herd.openFolder(folder).catch(showError)}>
            <FolderOpen />
            <span>{openFolderLabel(t)}</span>
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => void navigator.clipboard.writeText(address).catch(showError)}>
            <Copy />
            <span>{t("terminal.copyAddress")}</span>
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <WorkChoices row={row} changes={changes} />
        </CardMenu>
      </span>
      {/* 放不下「會一起結束」時換行，不蓋到編號。 */}
      <span className="relative z-10 flex flex-wrap items-center justify-end gap-x-1.5">
        <CloseButton row={row} onClosed={onClosed} />
      </span>
    </>
  );
  return (
    <AgentLine row={row} onOpen={onOpen} actions={actions}>
      {expanded && (
        <>
          <Screen address={address} />
          <Say row={row} draft={draft} onDraft={onDraft} />
        </>
      )}
    </AgentLine>
  );
}

/** 它目前畫面的最後幾行，畫出來的時候才讀。 */
export function Screen({ address }: { address: string }) {
  return <LastLines lines={useLines([address])[address]} />;
}
