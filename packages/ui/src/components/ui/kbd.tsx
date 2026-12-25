import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "../../lib/utils";

const kbdVariants = cva("font-mono text-[11px] tracking-wide", {
  variants: {
    variant: {
      default: "text-muted-foreground",
      /** 跟隨所在元素的字色：放在按鈕內（如「儲存 ⌘S」）。 */
      inherit: "opacity-80",
      /** 像一個按鍵：有框、淡灰底；放在說明文字裡。 */
      keycap: "rounded-[5px] border border-border bg-muted px-1.5 py-0.5 text-muted-foreground",
    },
    /** 跟內文同字型。等寬字型把「⌘」「↩」擠進一個字母的寬度，看起來小一號。 */
    plain: { true: "font-sans" },
  },
  defaultVariants: { variant: "default" },
});

/** 鍵盤快捷鍵（design D5）：等寬 11px；預設灰字，給選單項右端的快捷鍵槽用；`inherit` 跟隨
 *  所在元素的字色，給按鈕內的快捷鍵提示用；`keycap` 是一個有框的按鍵；`plain` 換成內文的字型。 */
function Kbd({
  className,
  variant,
  plain,
  ...props
}: React.ComponentProps<"kbd"> & VariantProps<typeof kbdVariants>) {
  return <kbd className={cn(kbdVariants({ variant, plain }), className)} {...props} />;
}

const MENU_END = "ml-auto text-xs text-muted-foreground";

/** 選單項右端的說明，例如目前的選擇或數量。 */
function MenuNote({ className, ...props }: React.ComponentProps<"span">) {
  return <span className={cn(MENU_END, className)} {...props} />;
}

export interface MenuShortcutProps extends React.ComponentProps<"kbd"> {
  /** 和 `MenuNote` 同字型、同大小。等寬字型把「⌘」擠進一個字母的寬度，看起來小一號。 */
  plain?: boolean;
}

/** 選單項右端的快捷鍵槽（下拉選單與右鍵選單共用）。 */
function MenuShortcut({ className, plain, ...props }: MenuShortcutProps) {
  if (plain) return <kbd className={cn(MENU_END, "[font-family:inherit]", className)} {...props} />;
  return <Kbd className={cn("ml-auto", className)} {...props} />;
}

export { Kbd, MenuNote, MenuShortcut };
