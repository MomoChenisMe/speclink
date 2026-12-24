import { useId, useState } from "react";
import { ChevronDown, CircleStop, Copy, FolderOpen } from "lucide-react";
import {
  Button,
  cn,
  DropdownMenuItem,
  DropdownMenuSeparator,
  NESTED_CARD_BUTTON,
  StatusDot,
  StatusText,
  useI18n,
  type ChangeItem,
} from "@speclink/ui";
import { toast } from "sonner";

import { AgentIcon } from "../agentIcons";
import { herd } from "../herdState";
import { openFolderLabel } from "../openFolder";
import { useShowError } from "../showError";
import { CardMenu, RevertItem } from "./CardMenu";
import { CloseButton } from "./CloseButton";
import { LastLines, useLines } from "./LastLines";
import { Say, type SayProps } from "./Say";
import { stateLabel, stepText } from "./TerminalRow";
import { WorkChoices } from "./WorkMenu";

export interface CardAgentProps extends SayProps {
  /** 可以換成的變更。 */
  changes: ChangeItem[];
  expanded: boolean;
  onExpand: (expanded: boolean) => void;
  onOpen: () => void;
  onClosed: (reopens: boolean) => void;
  /** 沒有給時不能退回提案中。 */
  onRevert?: () => void;
}

/** 看板卡片上的一個 agent。點它進入它的終端機；展開後看得到最後幾行，並可以傳一句話。 */
export function CardAgent(props: CardAgentProps) {
  const { row, changes, draft, onDraft, expanded, onExpand, onOpen, onClosed, onRevert } = props;
  const { address, folder } = row;
  const { t } = useI18n();
  const id = useId();
  const state = stateLabel(row);
  const showError = useShowError();
  const [interrupting, setInterrupting] = useState(false);

  const interrupt = async () => {
    setInterrupting(true);
    try {
      const outcome = await herd.interrupt(address);
      const explain = (why: string) =>
        toast.warning(t("card.interrupted").replace("{address}", address), { description: t(why) });
      if (outcome === "stillWorking") explain("terminal.stillWorking");
      if (outcome === "unknown") explain("terminal.interruptUnknown");
    } catch (reason) {
      showError(reason);
    } finally {
      setInterrupting(false);
    }
  };

  return (
    <div role="group" aria-label={address} className="group/agent relative flex flex-col gap-1.5 rounded-xl bg-muted/60 p-2">
      <div className="flex items-center gap-1">
        <button
          type="button"
          id={`${id}-agent`}
          aria-labelledby={`${id}-agent ${id}-doing`}
          onClick={onOpen}
          className={cn("flex min-w-0 flex-1 items-center gap-1.5 overflow-hidden text-xs", NESTED_CARD_BUTTON)}
        >
          <AgentIcon agent={row.agent} />
          <span className="text-muted-foreground">{address}</span>
          {state && <StatusDot tone={state.tone} />}
        </button>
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
            {onRevert && <RevertItem onSelect={onRevert} />}
            <DropdownMenuSeparator />
            <WorkChoices row={row} changes={changes} />
          </CardMenu>
        </span>
        <span className="relative z-10 flex shrink-0 items-center gap-1.5">
          <CloseButton row={row} onClosed={onClosed} />
        </span>
      </div>
      {/* 自己一行：欄位窄時也寫得下在等什麼。 */}
      <p id={`${id}-doing`} className="flex gap-1.5 text-xs">
        <span className="truncate text-muted-foreground">{stepText(row, t)}</span>{" "}
        {state && <StatusText tone={state.tone}>{t(state.key)}</StatusText>}
      </p>
      {expanded && (
        <>
          <Screen address={address} />
          <Say row={row} draft={draft} onDraft={onDraft} />
        </>
      )}
    </div>
  );
}

/** 畫出來的時候才讀。 */
function Screen({ address }: { address: string }) {
  return <LastLines lines={useLines([address])[address]} />;
}
