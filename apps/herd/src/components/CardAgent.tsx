import { useId, useRef, useState, type ReactNode } from "react";
import { ChevronDown, CircleStop, Copy, FolderOpen } from "lucide-react";
import {
  Badge,
  Button,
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
import { herd, INTERRUPT_NOTE, needsUser, type Row } from "../herdState";
import { openFolderLabel } from "../openFolder";
import { useShowError } from "../showError";
import { CardMenu } from "./CardMenu";
import { CloseButton } from "./CloseButton";
import { LastLines, useLines } from "./LastLines";
import { Say, type SayProps } from "./Say";
import { DoingLine, stateLabel, stepText } from "./TerminalRow";
import { WorkChoices } from "./WorkMenu";

export interface AgentLineProps {
  row: Row;
  /** 沒有給時是它自己的狀態。 */
  status?: StatusPillLabel | null;
  /** 在第一行寫出狀態文字。沒有時只有圓點，要使用者處理時才寫在第二行。 */
  writesState?: boolean;
  onOpen: () => void;
  /** 自己一格時排在最上面的名稱；這時整格都可以按，外面要是 `size="nested"`、加了 `relative` 的卡。 */
  heading?: ReactNode;
  /** 第一行右邊的按鈕。 */
  actions?: ReactNode;
  /** 可以從這裡關閉時才有關閉的按鈕，排在最右邊。 */
  onClosed?: (reopens: boolean) => void;
  /** 排在正在做的事下面。 */
  children?: ReactNode;
}

/**
 * 一個 agent：第一行是標誌、編號與狀態圓點，第二行是正在做的事，看板的卡片、專案頁的一格與手動驗收用同一份。
 * 點這兩行進入它的終端機。沒有自己的外框，由所在的卡片隔開。
 */
export function AgentLine({ row, status = stateLabel(row), writesState, onOpen, heading, actions, onClosed, children }: AgentLineProps) {
  const { address } = row;
  const { t } = useI18n();
  const id = useId();
  const doing = stepText(row, t);
  /** 只有要使用者處理時，文字才用狀態的顏色。 */
  const tone = status && needsUser(row) ? status.tone : "neutral";
  return (
    <div
      role="group"
      aria-label={heading ? undefined : address}
      aria-labelledby={heading ? `${id}-heading ${id}-agent` : undefined}
      className="group/agent flex flex-col"
    >
      {heading && (
        <div id={`${id}-heading`} className="flex min-w-0 border-b border-border bg-card px-3 py-2">
          {heading}
        </div>
      )}
      <div className="flex items-start gap-1 p-1.5">
        <button
          type="button"
          id={`${id}-agent`}
          aria-labelledby={heading ? `${id}-heading ${id}-agent` : undefined}
          onClick={onOpen}
          className={cn(
            "flex min-w-0 flex-1 flex-col gap-1 rounded-md px-1 py-0.5 text-left text-xs transition-colors hover:bg-primary/10",
            // 焦點框畫在裡面，卡片裁切圓角時才不會連它一起裁掉。
            heading ? cn(NESTED_CARD_BUTTON, "focus-visible:after:ring-inset") : "outline-none focus-visible:ring-2 focus-visible:ring-ring",
          )}
        >
          {/* 欄位窄、放不下時，狀態整段換到下一行。 */}
          <span className="flex max-w-full flex-wrap items-center gap-x-1.5 gap-y-1">
            <AgentIcon agent={row.agent} tool={row.tool} /> <Badge variant="code">{address}</Badge>
            {status && (
              <>
                {" "}
                <span className="flex min-w-0 items-center gap-1.5">
                  <StatusDot tone={status.tone} busy={status.busy} />
                  {writesState && (
                    <StatusText tone={tone} title={t(status.key)} className="min-w-0 shrink truncate">
                      {t(status.key)}
                    </StatusText>
                  )}
                </span>
              </>
            )}
          </span>{" "}
          {!writesState ? (
            <DoingLine row={row} className="max-w-full" />
          ) : tone !== "neutral" ? (
            <StatusText tone={tone} title={doing} className="max-w-full truncate">
              {doing}
            </StatusText>
          ) : (
            <span title={doing} className="max-w-full truncate">
              {doing}
            </span>
          )}
        </button>
        {/* 右邊的按鈕疊在整格的按鈕上面。「關閉？」要的位置比較寬，這時先收起其他的。 */}
        {actions && <span className="relative z-10 flex shrink-0 items-center group-has-data-[close=asking]/agent:hidden">{actions}</span>}
        {onClosed && (
          // 放不下「會一起結束」時換行，不蓋到編號。
          <span className="relative z-10 flex flex-wrap items-center justify-end gap-x-1.5">
            <CloseButton row={row} size="icon-xs" onClosed={onClosed} />
          </span>
        )}
      </div>
      {children && <div className="flex flex-col gap-1.5 px-2.5 pb-2">{children}</div>}
    </div>
  );
}

export interface CardAgentProps extends SayProps {
  /** 可以換成的變更。 */
  changes: ChangeItem[];
  expanded: boolean;
  onExpand: (expanded: boolean) => void;
  onOpen: () => void;
  onClosed: (reopens: boolean) => void;
  /** 併進「⋯」的卡片項目；`button` 給出那顆「⋯」，打開別的東西之後焦點要回到它。 */
  cardItems?: (button: () => HTMLElement | null) => ReactNode;
}

/** 看板卡片上的一個 agent。展開後看得到最後幾行，並可以傳一句話。 */
export function CardAgent(props: CardAgentProps) {
  const { row, changes, draft, onDraft, expanded, onExpand, onOpen, onClosed, cardItems } = props;
  const { address, folder } = row;
  const { t } = useI18n();
  const showError = useShowError();
  const [interrupting, setInterrupting] = useState(false);
  const menuButton = useRef<HTMLButtonElement>(null);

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
      <CardMenu name={address} buttonRef={menuButton}>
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
        {cardItems && (
          <>
            <DropdownMenuSeparator />
            {cardItems(() => menuButton.current)}
          </>
        )}
        <DropdownMenuSeparator />
        <WorkChoices row={row} changes={changes} />
      </CardMenu>
    </>
  );
  return (
    <AgentLine row={row} onOpen={onOpen} actions={actions} onClosed={onClosed}>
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
