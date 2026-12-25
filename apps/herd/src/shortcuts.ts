// app 自己的快捷鍵只有這一張表，也只有這裡在聽；要顯示按鍵的地方也從這裡取文字。表上的只在 macOS 有作用，Esc 每個平台都有。
// 看板與路線圖的 ⌘F、專案設定的 ⌘S 屬於那一頁，由 @speclink/ui 的元件處理。拖右欄的分隔線時，Esc 由分隔線先收走。
// 技能跳窗的 Enter 與 ⌘Enter（其他平台是 Ctrl+Enter）只在跳窗裡有作用，由它自己聽，按鍵寫在它的按鈕上；搜尋的也一樣，寫在視窗下方。
// 關閉對話框的 Esc 由對話框處理；寫在一句話裡時直接寫在字典（例如 `picker.closeHint`），畫成按鍵時用 `ESCAPE`。
import { useEffect, useRef } from "react";
import { detectPlatform } from "@speclink/ui";

import { textOf } from "./terminal/keys";

const SHORTCUTS = {
  newAgent: { key: "t", shift: false },
  newTerminal: { key: "t", shift: true },
  close: { key: "w", shift: false },
  nextWaiting: { key: "j", shift: false },
  search: { key: "k", shift: false },
  skills: { key: "n", shift: true },
  settings: { key: ",", shift: false },
};

/** 畫成按鍵時怎麼寫。Enter 後面的 U+FE0E 是要文字的樣子；沒有它，內文字型會換成彩色的表情符號。 */
export const ENTER = "↩\uFE0E";
export const ESCAPE = "esc";

export type ShortcutName = keyof typeof SHORTCUTS;
export const SHORTCUT_NAMES = Object.keys(SHORTCUTS) as ShortcutName[];

/** 這個平台有沒有快捷鍵。 */
export const hasShortcuts = () => detectPlatform() === "macos";

/** 顯示給使用者看的按鍵；這個平台沒有快捷鍵時是 null。 */
export function shortcutText(name: ShortcutName): string | null {
  if (!hasShortcuts()) return null;
  const { key, shift } = SHORTCUTS[name];
  return `⌘${shift ? "⇧" : ""}${key.toUpperCase()}`;
}

/** 提示的文字：名稱後面接按鍵；沒有給快捷鍵，或這個平台沒有時只有名稱。 */
export const withShortcut = (label: string, name?: ShortcutName) =>
  [label, name && shortcutText(name)].filter(Boolean).join(" ");

function pressed(event: KeyboardEvent): ShortcutName | undefined {
  if (!event.metaKey || event.ctrlKey || event.altKey) return undefined;
  const key = textOf(event);
  return SHORTCUT_NAMES.find((name) => SHORTCUTS[name].key === key && SHORTCUTS[name].shift === event.shiftKey);
}

/** 沒有給動作的快捷鍵不攔截，留給系統：例如 ⌘W 就是關閉視窗。 */
export function useShortcuts(actions: Partial<Record<ShortcutName, () => void>>): void {
  const latest = useRef(actions);
  latest.current = actions;
  useEffect(() => {
    if (!hasShortcuts()) return;
    const onKey = (event: KeyboardEvent) => {
      const name = pressed(event);
      if (!name) return;
      const act = latest.current[name];
      // 按住 ⌘W 時，第一下關掉 agent 之後就沒有動作了，後面重複的不能變成關閉視窗。
      // 對話框與選單（包括下拉選單）開著時鍵盤焦點留在裡面，換掉主區的話，接著打的字會被它們收走。
      // 標了這個快捷鍵的對話框，是它自己打開的，再按一次可以關閉。
      const open = [...document.querySelectorAll("[role=alertdialog], [role=dialog], [role=menu], [role=listbox]")];
      const idle = event.repeat || open.some((one) => !one.closest(`[data-shortcut=${name}]`));
      if (!act && !idle) return;
      event.preventDefault();
      if (!idle) act?.();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
}

/** 按 Esc 離開疊在主區上的一層；沒有給動作時不理會。按住不放只算第一下，疊了好幾層時一次離開一層。 */
export function useEscape(leave: (() => void) | undefined): void {
  const latest = useRef(leave);
  latest.current = leave;
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      // 對話框與展開的選單先用掉這個 Esc；正在打字時，它是輸入法與編輯器的。
      const typing = (event.target as Element).closest?.("input, textarea, [contenteditable=true]");
      const modified = event.metaKey || event.ctrlKey || event.altKey || event.shiftKey;
      if (event.key !== "Escape" || modified || event.repeat || event.defaultPrevented || typing) return;
      if (!latest.current) return;
      event.preventDefault();
      latest.current();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
}
