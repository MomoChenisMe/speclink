import { useId, useState, type FormEvent } from "react";
import { Button, Card, cn, Input, SEMANTIC_TONE, StatusDot, StatusText, useI18n } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import { agents, type SendError } from "../agents";
import type { Row } from "../herdState";
import { CloseButton } from "./CloseButton";
import { nameText, RowName, stateLabel, stepText } from "./TerminalRow";

export interface AgentCardProps {
  row: Row;
  /** 目前畫面的最後幾行；讀不到時是 null，還沒讀時沒有。 */
  lines: string[] | null | undefined;
  onOpen: () => void;
  onClosed: (reopens: boolean) => void;
}

/** 專案頁的一格：和左欄同一份名稱與狀態、最後幾行，以及傳一句話。點一格進入它的終端機。 */
export function AgentCard({ row, lines, onOpen, onClosed }: AgentCardProps) {
  const { t } = useI18n();
  const id = useId();
  const state = stateLabel(row);
  return (
    <Card size="nested" interactive role="group" aria-labelledby={id} className="relative flex flex-col gap-2 p-3">
      <div className="flex items-start gap-2">
        {/* 按鈕的範圍撐滿整格；格子裡其他可以按的疊在它上面。 */}
        <button
          type="button"
          id={id}
          data-card-title
          onClick={onOpen}
          className="flex min-w-0 flex-1 flex-col gap-0.5 text-left outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ring"
        >
          <span className="flex h-7 items-center gap-2">
            <AgentIcon agent={row.agent} />
            <span title={nameText(row, t)} className="truncate font-semibold">
              <RowName row={row} />
            </span>{" "}
            <span className="shrink-0 text-xs text-muted-foreground">{row.address}</span>{" "}
            {state && (
              <span className="ml-auto flex shrink-0 items-center gap-1.5 text-xs">
                <StatusDot tone={state.tone} />
                <StatusText tone={state.tone}>{t(state.key)}</StatusText>
              </span>
            )}
          </span>{" "}
          <span className="truncate text-xs text-muted-foreground">{stepText(row, t)}</span>
        </button>
        <span className="relative z-10 flex items-center gap-1.5">
          <CloseButton row={row} onClosed={onClosed} />
        </span>
      </div>
      <div className="h-[104px] overflow-hidden rounded-md bg-muted/60 px-2 py-1 text-[11px] leading-4 text-muted-foreground">
        {lines ? (
          lines.map((line, index) => (
            <p key={index} className="truncate whitespace-pre font-mono">
              {line}
            </p>
          ))
        ) : (
          <p>{t(lines === null ? "card.unreadable" : "column.reading")}</p>
        )}
      </div>
      {row.agent !== "terminal" && <Say row={row} />}
    </Card>
  );
}

/** 不進入終端機就傳一句話。 */
function Say({ row: { address, state } }: { row: Row }) {
  const { t } = useI18n();
  const id = useId();
  const [text, setText] = useState("");
  const [sending, setSending] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const waiting = t("card.waiting").replace("{address}", address);
  const blocked = state === "blocked";
  const note = blocked ? waiting : problem;

  const send = async (event: FormEvent) => {
    event.preventDefault();
    setSending(true);
    setProblem(null);
    try {
      await agents.send(address, text);
      setText("");
    } catch (reason) {
      const error = reason as SendError;
      setProblem(error.kind === "blocked" ? waiting : t(error.reason));
    } finally {
      setSending(false);
    }
  };

  return (
    <form onSubmit={(event) => void send(event)} className="relative z-10 flex flex-col gap-1">
      <div className="flex gap-2">
        <Input
          aria-label={t("card.sendTo").replace("{address}", address)}
          aria-describedby={note ? id : undefined}
          placeholder={t("card.placeholder")}
          value={text}
          autoComplete="off"
          disabled={blocked || sending}
          onChange={({ target }) => {
            setText(target.value);
            setProblem(null);
          }}
        />
        <Button type="submit" variant="outline" size="toolbar" disabled={blocked || sending || !text.trim()}>
          {t(sending ? "card.sending" : "card.send")}
        </Button>
      </div>
      {note && (
        <p id={id} role={blocked ? undefined : "alert"} className={cn("text-xs", SEMANTIC_TONE.warning)}>
          {note}
        </p>
      )}
    </form>
  );
}
