import { Loader2, Plus } from "lucide-react";
import { Button, cn } from "@speclink/ui";

export interface PlusButtonProps {
  label: string;
  /** 停留時的說明；沒有給時是 `label`。 */
  title?: string;
  /** 正在開，換成轉圈。 */
  busy: boolean;
  disabled: boolean;
  onClick: () => void;
  /** 圖示的顏色；沒有給時和按鈕相同。 */
  iconTone?: string;
}

/** 標題上的「＋」：在專案裡開一個 agent。 */
export function PlusButton({ label, title = label, busy, disabled, onClick, iconTone }: PlusButtonProps) {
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
        <Loader2 aria-hidden="true" className={cn("h-4 w-4 animate-spin motion-reduce:animate-none", iconTone)} />
      ) : (
        <Plus aria-hidden="true" className={cn("h-4 w-4", iconTone)} />
      )}
    </Button>
  );
}
