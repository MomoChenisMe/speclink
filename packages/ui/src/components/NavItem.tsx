import type { ReactNode } from "react";
import { Slot, Slottable } from "@radix-ui/react-slot";

import { cn } from "../lib/utils";

export interface NavItemProps {
  /** 子項變體不傳。 */
  icon?: ReactNode;
  label: ReactNode;
  /** 標籤的全文，滑鼠停在被截短的標籤上時顯示。 */
  title?: string;
  /** `sub`：上層分類底下的子項——無圖示、28px 高、文字左緣與預設變體的文字對齊
   *  （左內距 10px＋圖示 16px＋間距 8px＝34px）。
   *  `group`：底下還有其他項目的一列——34px 高、名稱粗體，作用中只換底色。
   *  `entry`：清單裡的一列——字比預設的小一號；有 `detail` 時圖示對齊第一行，沒有時 28px 高。 */
  variant?: keyof typeof STYLES;
  active?: boolean;
  /** 右端計數徽章（如已封存數）；未給即不渲染。 */
  count?: number;
  /** 標籤之後的標記槽（如設定分類項的解析失敗警示點）；不併入無障礙名稱時由呼叫端設 aria-hidden。 */
  badge?: ReactNode;
  /** 第二行。設定時高度隨內容，第一行的標籤是粗體、`badge` 靠右；第二行哪一段可以截短由呼叫端決定。 */
  detail?: ReactNode;
  /** 列尾的按鈕，和這一列並排，按了不會觸發 `onClick`；圓角與底色由包住兩者的外層負責。 */
  action?: ReactNode;
  /** 設定時無障礙名稱不被徽章數字污染。 */
  ariaLabel?: string;
  onClick?: () => void;
  /** 渲染成唯一子元素（如路由連結），圖示與標籤放進子元素內。 */
  asChild?: boolean;
  children?: ReactNode;
  /** 只放版面（如 mt-auto 沉底）。 */
  className?: string;
}

/** 有第二行時的排法。 */
const TWO_LINES = { item: "py-1.5 leading-5 [&>svg]:mt-0.5", detail: "text-xs" };
/** 每一種列的樣式：`line` 是只有一行時的高度，`lines` 是有第二行時的排法，`active` 是作用中的字。 */
const STYLES = {
  default: { item: "px-2.5", line: "h-8", lines: TWO_LINES, active: "font-medium text-primary" },
  sub: { item: "pl-[34px] pr-2.5", line: "h-7", lines: TWO_LINES, active: "font-medium text-primary" },
  group: { item: "px-2 font-semibold", line: "h-[34px]", lines: TWO_LINES, active: "text-foreground" },
  entry: {
    item: "px-2.5 text-xs",
    line: "h-7",
    lines: { item: "py-[7px] leading-[18px] [&>:first-child]:mt-px", detail: "pt-px text-[11.5px] leading-normal" },
    active: "font-medium text-primary",
  },
};

/** 導覽項（design D4）：desktop 專案欄與 server-web 管理面導覽共用。 */
export function NavItem({
  icon,
  label,
  title,
  variant = "default",
  active,
  count,
  badge,
  detail,
  action,
  ariaLabel,
  onClick,
  asChild,
  children,
  className,
}: NavItemProps) {
  const Comp = asChild ? Slot : "button";
  const fill = active ? "bg-primary/12" : "hover:bg-foreground/5";
  const style = STYLES[variant];
  const ink = active ? style.active : "text-foreground";
  const item = (
    <Comp
      type={asChild ? undefined : "button"}
      aria-label={ariaLabel}
      aria-current={active ? "page" : undefined}
      onClick={onClick}
      className={cn(
        "flex w-full gap-2 rounded-lg text-[13px] transition-colors [&_svg]:h-4 [&_svg]:w-4 [&_svg]:shrink-0",
        style.item,
        detail === undefined ? ["items-center", style.line] : ["items-start text-left", style.lines.item],
        ink,
        action ? "min-w-0 flex-1" : [fill, className],
      )}
    >
      {variant !== "sub" && icon}
      {asChild && <Slottable>{children}</Slottable>}
      {detail === undefined ? (
        <>
          <span title={title} className="truncate">
            {label}
          </span>
          {badge}
        </>
      ) : (
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="flex items-center gap-2">
            <span title={title} className="truncate font-semibold">
              {label}
            </span>{" "}
            {badge && <span className="ml-auto flex shrink-0 items-center gap-1.5">{badge}</span>}
          </span>{" "}
          <span className={cn("flex items-center gap-1.5 font-normal text-muted-foreground", style.lines.detail)}>{detail}</span>
        </span>
      )}
      {count !== undefined && (
        <span className="ml-auto inline-flex h-4 min-w-4 items-center justify-center rounded-full bg-muted px-1 text-[11px] tabular-nums text-muted-foreground">
          {count}
        </span>
      )}
    </Comp>
  );
  if (!action) return item;
  return (
    <div className={cn("flex items-center rounded-lg pr-1 transition-colors", fill, className)}>
      {item}
      {action}
    </div>
  );
}
