import type { ReactNode } from "react";
import { Checkbox, cn } from "@speclink/ui";

interface CheckRowProps {
  /** 勾選框的無障礙名稱。 */
  label: string;
  /** 補充說明的元素 id，例如不能勾的原因。 */
  describedBy?: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (on: boolean) => void;
  className?: string;
  children: ReactNode;
}

/** 一個可以勾選的項目，整列都能按。 */
export function CheckRow({ label, describedBy, checked, disabled, onChange, className, children }: CheckRowProps) {
  return (
    <label className={cn("flex items-center gap-3 rounded-lg px-2 py-1.5 text-[13px] hover:bg-foreground/5", className)}>
      <Checkbox
        aria-label={label}
        aria-describedby={describedBy}
        checked={checked}
        disabled={disabled}
        onCheckedChange={(on) => onChange(on === true)}
      />
      {children}
    </label>
  );
}
