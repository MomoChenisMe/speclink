import { useEffect, useId, useRef, type FormEvent } from "react";
import { Button, Card, cn, Input, NESTED_CARD_BUTTON, SEMANTIC_TONE, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { agents, type SendError } from "../agents";
import type { Row } from "../herdState";
import { CloseButton } from "./CloseButton";
import { RowState, RowTitle, stepText } from "./TerminalRow";

/** 在一格裡打的一句話。 */
export interface Draft {
  text: string;
  sending?: boolean;
  /** 上次沒有送出的原因。 */
  problem?: string;
}

const BLANK: Draft = { text: "" };

export interface AgentCardProps {
  row: Row;
  /** 目前畫面的最後幾行；讀不到時是 null，還沒讀時沒有。 */
  lines: string[] | null | undefined;
  /** 由外面保管：送出可能要等一分鐘，這段時間使用者會離開專案頁。 */
  draft: Draft | undefined;
  onDraft: (draft: Draft) => void;
  onOpen: () => void;
  onClosed: (reopens: boolean) => void;
}

/** 專案頁的一格：和左欄同一份名稱與狀態、最後幾行，以及傳一句話。點一格進入它的終端機。 */
export function AgentCard({ row, lines, draft = BLANK, onDraft, onOpen, onClosed }: AgentCardProps) {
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
      {row.agent !== "terminal" && <Say row={row} draft={draft} onDraft={onDraft} />}
    </Card>
  );
}

/** 不進入終端機就傳一句話。 */
function Say({ row: { address, state }, draft, onDraft }: Pick<AgentCardProps, "row" | "onDraft"> & { draft: Draft }) {
  const { t } = useI18n();
  const id = useId();
  const { text, sending = false, problem } = draft;
  const shown = useRef(false);
  useEffect(() => {
    shown.current = true;
    return () => void (shown.current = false);
  }, []);
  const waiting = t("card.waiting").replace("{address}", address);
  const blocked = state === "blocked";
  const note = blocked ? waiting : problem;

  const send = async (event: FormEvent) => {
    event.preventDefault();
    onDraft({ text, sending: true });
    try {
      await agents.send(address, text);
      onDraft(BLANK);
    } catch (reason) {
      const error = reason as SendError;
      const why = error.kind === "blocked" ? waiting : t(error.reason);
      onDraft({ text, problem: why });
      // 使用者已經離開這一格，看不到裡面的說明。
      if (!shown.current) toast.error(t("card.notSent").replace("{address}", address), { description: why });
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
          onChange={({ target }) => onDraft({ text: target.value })}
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
