import { useEffect, useId, useRef, type FormEvent } from "react";
import { Button, cn, Input, SEMANTIC_TONE, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { agents, type SendError } from "../agents";
import type { Row } from "../herdState";

/** 在一格裡打的一句話。 */
export interface Draft {
  text: string;
  sending?: boolean;
  /** 上次沒有送出的原因。 */
  problem?: string;
}

const BLANK: Draft = { text: "" };

export interface SayProps {
  row: Row;
  /** 由外面保管：送出可能要等一分鐘，這段時間使用者會離開這一頁。 */
  draft: Draft | undefined;
  onDraft: (draft: Draft) => void;
}

/** 不進入終端機就傳一句話。 */
export function Say({ row: { address, state }, draft = BLANK, onDraft }: SayProps) {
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
