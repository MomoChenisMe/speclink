import { useEffect, useRef, useState, type Ref } from "react";
import { X } from "lucide-react";
import { Button, cn, REVEAL_ON_GROUP_HOVER, SEMANTIC_TONE, useI18n } from "@speclink/ui";

import { agents } from "../agents";
import type { Row } from "../herdState";
import { useShowError } from "../showError";
import { withShortcut, type ShortcutName } from "../shortcuts";

/** 「關閉？」等使用者再按一次的時間。 */
const CONFIRM_MS = 3000;

export interface CloseButtonProps {
  row: Row;
  onClosed: (reopens: boolean) => void;
  /** 疊在左欄那一列的圓點上，滑鼠移到列上才出現；寫的是第一行的中線離列的上緣多遠。所在的列要有 `group` 與 `relative`。 */
  overlay?: number;
  /** 換了就取消「關閉？」，包括還沒等到回應的；按鈕仍是同一個，焦點不會不見。 */
  resetKey?: string;
  /** 滑鼠停在上面時，寫在名稱後面的按鍵。 */
  shortcut?: ShortcutName;
  size?: "icon-sm" | "icon-xs";
  disabled?: boolean;
  ref?: Ref<HTMLButtonElement>;
}

/** 關閉一個終端機。它在忙時先變成「關閉？」，再按一次才關閉；忙不忙由後端決定。 */
export function CloseButton({ row, onClosed, overlay, resetKey, shortcut, size = overlay ? "icon-xs" : "icon-sm", disabled, ref }: CloseButtonProps) {
  const { t } = useI18n();
  const showError = useShowError();
  /** 在等使用者再按一次；`children` 是會一起結束的數量。 */
  const [asking, setAsking] = useState<{ children: number } | null>(null);
  const [busy, setBusy] = useState(false);
  const [lastKey, setLastKey] = useState(resetKey);
  if (resetKey !== lastKey) {
    setLastKey(resetKey);
    setAsking(null);
  }
  const latestKey = useRef(resetKey);
  latestKey.current = resetKey;

  useEffect(() => {
    if (!asking || busy) return;
    const timer = setTimeout(() => setAsking(null), CONFIRM_MS);
    return () => clearTimeout(timer);
  }, [asking, busy]);

  const press = async () => {
    setBusy(true);
    try {
      const [result] = await agents.close([row], asking !== null);
      setAsking(null);
      if (result.outcome === "closed") onClosed(result.reopens);
      if (result.outcome === "failed") showError(result.reason);
      if (latestKey.current !== resetKey) return;
      if (result.outcome === "needsConfirm") setAsking({ children: result.children });
      if (result.outcome === "changed") setAsking({ children: row.children });
    } catch (reason) {
      setAsking(null);
      showError(reason);
    } finally {
      setBusy(false);
    }
  };

  const label = t("close.label").replace("{address}", row.address);
  const note = !!asking?.children && (
    <span
      role="status"
      className={cn("shrink-0 text-xs", overlay && "block pb-1 pl-10", SEMANTIC_TONE.warning)}
    >
      {t("close.children").replace("{n}", String(asking.children))}
    </span>
  );
  return (
    <>
      {!overlay && note}
      <Button
        ref={ref}
        type="button"
        variant={asking ? "danger" : "subtle"}
        size={asking ? "sm" : size}
        disabled={busy || disabled}
        data-close={asking ? "asking" : ""}
        aria-label={asking ? undefined : label}
        title={asking ? undefined : withShortcut(label, shortcut)}
        // 連按兩下的第二下不算：「關閉？」就出現在滑鼠底下，會變成一次就關掉。
        onClick={({ detail }) => detail < 2 && void press()}
        className={cn(
          "shrink-0",
          overlay && "absolute right-0.5",
          overlay && asking && "right-1.5 h-5 px-1.5",
          overlay && !asking && !busy && REVEAL_ON_GROUP_HOVER,
        )}
        // 按鈕高 24px，「關閉？」高 20px，只蓋住第一行。
        style={overlay ? { top: overlay - (asking ? 10 : 12) } : undefined}
      >
        {asking ? t("close.confirm") : <X aria-hidden="true" className="h-4 w-4" />}
      </Button>
      {overlay && note}
    </>
  );
}
