import { useState, type ReactNode } from "react";
import { Button, cn, SEMANTIC_TONE, useI18n } from "@speclink/ui";

import { reasonText } from "../guide";
import { useShowError } from "../showError";

/** 做一個動作，再以 `refresh` 重讀狀態；失敗時說明原因。做完之前是 `busy`。 */
export function useItemAction(refresh: () => Promise<unknown>) {
  const { t } = useI18n();
  const showError = useShowError();
  const [busy, setBusy] = useState(false);
  const run = async (action: Promise<unknown>) => {
    setBusy(true);
    await action.catch((reason) => showError(reasonText(String(reason), t)));
    await refresh();
    setBusy(false);
  };
  return { busy, run };
}

export interface ItemStatusProps {
  text: string;
  /** 不必使用者處理；不是的話以提醒的顏色寫。 */
  isFine: boolean;
  /** 其他要說的，寫在狀態下面。 */
  note?: ReactNode;
  busy: boolean;
  /** `label` 是介面字典的鍵。 */
  actions: { label: string; act: () => void }[];
}

/** 設定裡一項由 app 寫入的內容：現在的狀態，與使用者可以做的事。 */
export function ItemStatus({ text, isFine, note, busy, actions }: ItemStatusProps) {
  const { t } = useI18n();
  return (
    <div className="flex flex-col gap-2 text-xs">
      <p className={cn("break-words", isFine ? "text-muted-foreground" : SEMANTIC_TONE.warning)}>{text}</p>
      {note}
      {actions.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {actions.map(({ label, act }) => (
            <Button key={label} type="button" variant="outline" size="sm" disabled={busy} onClick={act}>
              {t(label)}
            </Button>
          ))}
        </div>
      )}
    </div>
  );
}
