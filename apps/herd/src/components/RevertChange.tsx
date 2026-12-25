import { useState } from "react";
import {
  ConfirmDialog,
  RevertBlockedDialog,
  RevertBlockedError,
  toRevertError,
  useI18n,
  type RevertBlockedInfo,
} from "@speclink/ui";

import { board } from "../board";
import { useShowError } from "../showError";

export interface RevertChangeProps {
  project: string;
  /** 使用者正在確認要不要退回的變更；沒有在問時是 null。 */
  change: string | null;
  onClose: () => void;
  refresh: () => Promise<void>;
}

/** 退回提案中：先確認；已經做了一部分、不能退回時說明原因。 */
export function RevertChange({ project, change, onClose, refresh }: RevertChangeProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const [refused, setRefused] = useState<RevertBlockedInfo | null>(null);

  const revert = async (change: string) => {
    try {
      await board.revert(project, change);
    } catch (reason) {
      const error = toRevertError(reason);
      if (error instanceof RevertBlockedError) {
        setRefused({ change, checkedTasks: error.checkedTasks, touchedFiles: error.touchedFiles });
      } else {
        showError(error.message);
      }
    }
    void refresh();
  };

  return (
    <>
      <ConfirmDialog
        open={change !== null}
        onOpenChange={(open) => !open && onClose()}
        title={t("board.revertTitle")}
        description={t("board.revertDesc").replace("{name}", change ?? "")}
        confirmLabel={t("board.revertConfirm")}
        onConfirm={() => void (change && revert(change))}
      />
      <RevertBlockedDialog info={refused} onClose={() => setRefused(null)} />
    </>
  );
}
