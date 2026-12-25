import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "../../lib/utils";

const badgeVariants = cva(
  "inline-flex items-center rounded-full border px-1.5 py-px text-[11px] font-medium transition-colors",
  {
    variants: {
      variant: {
        default: "border-transparent bg-primary text-primary-foreground",
        secondary: "border-transparent bg-muted text-foreground",
        /** 次要資訊（「未啟用」之類的狀態註記）：灰底灰字。 */
        muted: "border-transparent bg-muted text-muted-foreground",
        outline: "text-foreground",
        /** 中性色裡對比最強的一種（需求文的「不可」標籤）：深底反白字，暗色主題隨顏色變數反轉。 */
        inverse: "border-transparent bg-foreground text-background",
        /** 無底灰字（需求文的「說明」標籤）：與其他變體同寬同高，所以和它們排成一欄時文字對齊。 */
        plain: "border-transparent text-muted-foreground",
        /** 編號、代號：方角、等寬字，底色很淡，放在有底色的列上也看得出來。 */
        code: "rounded border-transparent bg-foreground/5 px-1 py-0.5 font-mono leading-none text-muted-foreground",
      },
    },
    defaultVariants: { variant: "secondary" },
  },
);

export interface BadgeProps
  extends React.HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeVariants> {}

export function Badge({ className, variant, ...props }: BadgeProps) {
  return <span className={cn(badgeVariants({ variant }), className)} {...props} />;
}

export { badgeVariants };
