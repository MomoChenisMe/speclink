import type { ReactNode } from "react";
import { Checkbox } from "@speclink/ui";

interface CheckRowProps {
  /** 勾選框的無障礙名稱。 */
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (on: boolean) => void;
  children: ReactNode;
}

/** 一個可以勾選的項目，整列都能按。 */
export function CheckRow({ label, checked, disabled, onChange, children }: CheckRowProps) {
  return (
    <label className="flex items-center gap-3 rounded-lg px-2 py-1.5 text-[13px] hover:bg-foreground/5">
      <Checkbox
        aria-label={label}
        checked={checked}
        disabled={disabled}
        onCheckedChange={(on) => onChange(on === true)}
      />
      {children}
    </label>
  );
}
