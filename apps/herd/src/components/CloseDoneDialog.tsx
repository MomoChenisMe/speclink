import { ConfirmDialog, useI18n } from "@speclink/ui";

import { agents } from "../agents";
import type { Row } from "../herdState";
import { useShowError } from "../showError";
import { nameText } from "./TerminalRow";

interface CloseDoneDialogProps {
  rows: Row[];
  onClosed: (rows: Row[], reopens: boolean, note?: string) => void;
  onClose: () => void;
}

/** 列出會關閉哪幾個，確認後才關閉。這段時間又開始工作的會留著。 */
export function CloseDoneDialog({ rows, onClosed, onClose }: CloseDoneDialogProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const close = async () => {
    try {
      const results = await agents.close(rows, false);
      const left = results.filter(({ outcome }) => outcome === "changed" || outcome === "needsConfirm").length;
      const notes = [
        left > 0 && t("close.restarted").replace("{n}", String(left)),
        ...results.map((one) => one.outcome === "failed" && `${one.address}：${t(one.reason)}`),
      ].filter((note) => note !== false);
      const closed = results.filter((one) => one.outcome === "closed");
      const gone = rows.filter(({ address }) => closed.some((one) => one.address === address));
      onClosed(gone, closed.some(({ reopens }) => reopens), notes.join(" ") || undefined);
    } catch (reason) {
      showError(reason);
    }
  };
  return (
    <ConfirmDialog
      open
      onOpenChange={(open) => !open && onClose()}
      title={t("close.doneTitle")}
      description={t("close.doneDesc")}
      confirmLabel={t("close.doneConfirm").replace("{n}", String(rows.length))}
      onConfirm={close}
    >
      <ul className="flex max-h-72 flex-col overflow-y-auto text-[13px]">
        {rows.map((row) => (
          <li key={row.address} className="flex items-baseline gap-2 py-1">
            <span title={nameText(row, t)} className="truncate">
              {nameText(row, t)}
            </span>{" "}
            <span className="shrink-0 text-xs text-muted-foreground">{row.address}</span>
          </li>
        ))}
      </ul>
    </ConfirmDialog>
  );
}
