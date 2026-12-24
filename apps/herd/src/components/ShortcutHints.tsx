import { Kbd, useI18n } from "@speclink/ui";

import { hasShortcuts, shortcutText, type ShortcutName } from "../shortcuts";

const HINTS: ShortcutName[] = ["newAgent", "newTerminal", "close", "nextWaiting"];

/** 終端機卡下方的一行小字；這個平台沒有快捷鍵時不顯示。 */
export function ShortcutHints() {
  const { t } = useI18n();
  if (!hasShortcuts()) return null;
  return (
    <ul
      aria-label={t("shortcut.title")}
      className="flex h-6 shrink-0 select-none gap-4 overflow-hidden whitespace-nowrap px-4 text-[11px] text-muted-foreground"
    >
      {HINTS.map((name) => (
        <li key={name}>
          <Kbd>{shortcutText(name)}</Kbd> {t(`shortcut.${name}`)}
        </li>
      ))}
    </ul>
  );
}
