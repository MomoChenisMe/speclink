import * as React from "react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "../../lib/utils";

const SUBTLE = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground";

const OUTLINE = "border border-input bg-background hover:bg-accent hover:text-accent-foreground";

const buttonVariants = cva(
  "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50",
  {
    variants: {
      variant: {
        default: "bg-primary text-primary-foreground hover:bg-primary/90",
        secondary: "bg-primary/10 text-primary hover:bg-primary/15",
        outline: OUTLINE,
        /** 並排單選的一項：選到的（`data-state="active"`）是主色框與淡底，其他和 `outline` 相同。 */
        choice: `${OUTLINE} data-[state=active]:border-primary data-[state=active]:bg-primary/10 data-[state=active]:text-primary`,
        ghost: "hover:bg-accent hover:text-accent-foreground",
        /** 圖示鈕：靜態無底，hover 才浮出淡底。 */
        subtle: SUBTLE,
        /** 打開選單的圖示鈕：和 `subtle` 相同，選單還開著時淡底也留著。 */
        menu: `${SUBTLE} data-[state=open]:bg-foreground/5 data-[state=open]:text-foreground`,
        /** 開關圖示鈕（看板篩選）：8px 圓角、靜態無底；展開態（aria-expanded）淺灰底深字。 */
        toggle:
          "rounded-lg text-muted-foreground hover:bg-foreground/5 hover:text-foreground aria-expanded:bg-muted aria-expanded:text-foreground",
        link: "text-primary underline-offset-4 hover:underline",
        destructive: "bg-destructive text-white hover:bg-destructive/90",
        danger: "bg-destructive/10 text-destructive hover:bg-destructive/15",
      },
      size: {
        default: "h-9 px-4 py-2",
        sm: "h-7 px-2.5 text-xs",
        toolbar: "h-8 px-3",
        icon: "h-8 w-8",
        "icon-sm": "h-7 w-7",
        "icon-xs": "h-6 w-6",
      },
      /** 兩顆併成一塊時是哪一半：相接的那一側沒有圓角。 */
      joined: { none: "", start: "rounded-r-none", end: "rounded-l-none" },
    },
    defaultVariants: { variant: "default", size: "default", joined: "none" },
  },
);

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {
  asChild?: boolean;
}

export const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, joined, asChild = false, ...props }, ref) => {
    const Comp = asChild ? Slot : "button";
    return (
      <Comp className={cn(buttonVariants({ variant, size, joined, className }))} ref={ref} {...props} />
    );
  },
);
Button.displayName = "Button";

export { buttonVariants };
