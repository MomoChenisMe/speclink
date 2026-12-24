import { Loader2, Plus } from "lucide-react";
import { Button } from "@speclink/ui";

export interface PlusButtonProps {
  label: string;
  /** 停留時的說明；沒有給時是 `label`。 */
  title?: string;
  /** 正在開，換成轉圈。 */
  busy: boolean;
  disabled: boolean;
  onClick: () => void;
}

/** 標題上的「＋」：在專案裡開一個 agent。 */
export function PlusButton({ label, title = label, busy, disabled, onClick }: PlusButtonProps) {
  return (
    <Button
      type="button"
      variant="subtle"
      size="icon-xs"
      disabled={disabled}
      aria-busy={busy}
      aria-label={label}
      title={title}
      onClick={onClick}
    >
      {busy ? (
        <Loader2 aria-hidden="true" className="h-4 w-4 animate-spin motion-reduce:animate-none" />
      ) : (
        <Plus aria-hidden="true" className="h-4 w-4" />
      )}
    </Button>
  );
}
