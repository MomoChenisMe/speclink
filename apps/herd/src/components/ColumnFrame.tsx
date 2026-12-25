import type { ComponentProps } from "react";
import { Search } from "lucide-react";
import { Button, cn, detectPlatform, useI18n } from "@speclink/ui";

import logo from "../../src-tauri/icons/source.svg";
import { withShortcut } from "../shortcuts";

/** 左欄的外框與最上面的標題列；下面是專案清單，或設定的分類。 */
export function ColumnFrame({ onSearch, className, children, ...props }: ComponentProps<"aside"> & { onSearch: () => void }) {
  const { t } = useI18n();
  const isMac = detectPlatform() === "macos";
  return (
    <aside {...props} className={cn("relative flex w-[268px] shrink-0 flex-col border-r border-border bg-sidebar", className)}>
      {/* macOS 的視窗按鈕疊在這一條的左端；整條可以拖曳視窗。 */}
      <div
        data-tauri-drag-region="deep"
        className={cn("flex h-[46px] shrink-0 select-none items-center gap-2 pr-2", isMac ? "pl-[84px]" : "pl-4")}
      >
        <img src={logo} alt="" className="h-[22px] w-[22px]" />
        <span className="text-[13.5px] font-semibold">Speclink Herd</span>
        <Button
          type="button"
          variant="subtle"
          size="icon-sm"
          aria-label={t("search.title")}
          title={withShortcut(t("search.open"), "search")}
          // 用滑鼠按時不拿走焦點：關閉搜尋之後，還給原本在打字的地方。
          onMouseDown={(event) => event.preventDefault()}
          onClick={onSearch}
          className="ml-auto"
        >
          <Search aria-hidden="true" className="h-4 w-4" />
        </Button>
      </div>
      {children}
    </aside>
  );
}
