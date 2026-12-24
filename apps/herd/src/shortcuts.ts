// 快捷鍵只有這一張表，也只有這裡在聽；要顯示按鍵的地方也從這裡取文字。只在 macOS 有作用。
import { useEffect, useRef } from "react";
import { detectPlatform } from "@speclink/ui";

import { textOf } from "./terminal/keys";

const SHORTCUTS = {
  newAgent: { letter: "t", shift: false },
  newTerminal: { letter: "t", shift: true },
  close: { letter: "w", shift: false },
  nextWaiting: { letter: "j", shift: false },
  settings: { letter: ",", shift: false },
};

export type ShortcutName = keyof typeof SHORTCUTS;
export const SHORTCUT_NAMES = Object.keys(SHORTCUTS) as ShortcutName[];

/** 顯示給使用者看的按鍵；這個平台沒有快捷鍵時是 null。 */
export function shortcutText(name: ShortcutName): string | null {
  if (detectPlatform() !== "macos") return null;
  const { letter, shift } = SHORTCUTS[name];
  return `⌘${shift ? "⇧" : ""}${letter.toUpperCase()}`;
}

function pressed(event: KeyboardEvent): ShortcutName | undefined {
  if (!event.metaKey || event.ctrlKey || event.altKey) return undefined;
  const letter = textOf(event);
  return SHORTCUT_NAMES.find((name) => SHORTCUTS[name].letter === letter && SHORTCUTS[name].shift === event.shiftKey);
}

/** 沒有給動作的快捷鍵不攔截，留給系統：例如 ⌘W 就是關閉視窗。 */
export function useShortcuts(actions: Partial<Record<ShortcutName, () => void>>): void {
  const latest = useRef(actions);
  latest.current = actions;
  useEffect(() => {
    if (detectPlatform() !== "macos") return;
    const onKey = (event: KeyboardEvent) => {
      const name = pressed(event);
      if (!name) return;
      const act = latest.current[name];
      // 按住 ⌘W 時，第一下關掉 agent 之後就沒有動作了，後面重複的不能變成關閉視窗。
      const idle = event.repeat || document.querySelector("[role=alertdialog], [role=dialog]") !== null;
      if (!act && !idle) return;
      event.preventDefault();
      if (!idle) act?.();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
}
