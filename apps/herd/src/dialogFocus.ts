// 對話框與鍵盤焦點。
import { useEffect, useRef, useState } from "react";

/** 有對話框開著：它拿著焦點，別的地方不能搶走。 */
export const isDialogOpen = () => document.querySelector("[role=alertdialog][data-state=open]") !== null;

/** 使用者正在終端機以外的地方打字：對話框裡，或別的輸入框。 */
export const isTypingElsewhere = () =>
  isDialogOpen() || document.activeElement?.matches("input, textarea:not(.xterm-helper-textarea), [contenteditable=true]") === true;

/**
 * 會停用自己按鈕的對話框，展開給 `AlertDialogContent`。`busy` 時停用的按鈕會丟掉焦點，之後按 Tab 會跑到對話框後面，
 * 所以先移到對話框；關閉之後還給打開它之前拿著焦點的地方。
 */
export function useDialogFocus(busy: boolean) {
  const ref = useRef<HTMLDivElement>(null);
  const [opener] = useState(() => document.activeElement as HTMLElement | null);
  useEffect(() => {
    if (busy) ref.current?.focus();
  }, [busy]);
  return { ref, onCloseAutoFocus: () => opener?.focus() };
}
