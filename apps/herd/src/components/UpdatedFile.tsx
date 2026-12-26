import { useState } from "react";
import { Button, useI18n } from "@speclink/ui";

import { reasonText } from "../guide";
import { useShowError } from "../showError";

export interface UpdatedFileProps {
  path: string;
  /** 沒有換新前的內容時，只寫出位置。 */
  canRestore: boolean;
  onCompare: () => void;
  /** 還原，再重讀狀態，開著的設定頁才會跟著變。 */
  restore: () => Promise<unknown>;
}

/** 自動更新通知裡的一個位置，可以看差異與還原。 */
export function UpdatedFile({ path, canRestore, onCompare, restore }: UpdatedFileProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const [restored, setRestored] = useState(false);
  const [busy, setBusy] = useState(false);
  const run = async () => {
    setBusy(true);
    await restore().then(
      () => setRestored(true),
      (reason) => showError(reasonText(String(reason), t)),
    );
    setBusy(false);
  };
  return (
    <div className="flex flex-col items-start gap-1">
      <span className="break-all">{path}</span>
      {restored ? (
        <span>{t("updated.restored")}</span>
      ) : (
        canRestore && (
          <span className="flex gap-2">
            <Button type="button" variant="outline" size="sm" onClick={onCompare}>
              {t("guide.compare")}
            </Button>
            <Button type="button" variant="outline" size="sm" disabled={busy} onClick={() => void run()}>
              {t("guide.restore")}
            </Button>
          </span>
        )
      )}
    </div>
  );
}
