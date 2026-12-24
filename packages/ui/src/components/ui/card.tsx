import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "../../lib/utils";

/** 卡片：細框白底無陰影；容器內的小卡（看板卡片、對話框內清單卡）用 nested；接在卡片標頭
 *  分頁列（Tabs card variant）下方的內容卡用 attached="top"。呼叫端不以 className 覆蓋圓角與陰影。 */
const cardVariants = cva("border border-border bg-card text-card-foreground", {
  variants: {
    size: { default: "rounded-2xl", nested: "rounded-xl" },
    interactive: {
      true: "transition-colors hover:border-foreground/20 hover:bg-muted/40",
      false: "",
    },
    attached: { none: "", top: "rounded-t-none border-t-0" },
  },
  defaultVariants: { size: "default", interactive: false, attached: "none" },
});

/** 整格都可以按的小卡：加在卡裡的按鈕上，按的範圍與焦點框撐滿整格。卡要是 `size="nested"`（圓角和它相同）
 *  並加 `relative`；卡裡其他可以按的東西要疊在上面（`relative z-10`）。 */
export const NESTED_CARD_BUTTON =
  "outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ring";

export interface CardProps
  extends React.HTMLAttributes<HTMLDivElement>,
    VariantProps<typeof cardVariants> {}

export const Card = React.forwardRef<HTMLDivElement, CardProps>(
  ({ className, size, interactive, attached, ...props }, ref) => (
    <div ref={ref} className={cn(cardVariants({ size, interactive, attached }), className)} {...props} />
  ),
);
Card.displayName = "Card";

export const CardHeader = React.forwardRef<HTMLDivElement, React.HTMLAttributes<HTMLDivElement>>(
  ({ className, ...props }, ref) => (
    <div ref={ref} className={cn("flex flex-col gap-1.5 p-4", className)} {...props} />
  ),
);
CardHeader.displayName = "CardHeader";

export const CardTitle = React.forwardRef<HTMLDivElement, React.HTMLAttributes<HTMLDivElement>>(
  ({ className, ...props }, ref) => (
    <div ref={ref} className={cn("font-semibold leading-none tracking-tight", className)} {...props} />
  ),
);
CardTitle.displayName = "CardTitle";

export const CardContent = React.forwardRef<HTMLDivElement, React.HTMLAttributes<HTMLDivElement>>(
  ({ className, ...props }, ref) => (
    <div ref={ref} className={cn("p-4 pt-0 flex flex-col gap-2", className)} {...props} />
  ),
);
CardContent.displayName = "CardContent";

export const CardFooter = React.forwardRef<HTMLDivElement, React.HTMLAttributes<HTMLDivElement>>(
  ({ className, ...props }, ref) => (
    <div ref={ref} className={cn("flex items-center gap-2 p-4 pt-0", className)} {...props} />
  ),
);
CardFooter.displayName = "CardFooter";
