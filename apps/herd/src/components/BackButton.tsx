import { ChevronLeft } from "lucide-react";
import { Button } from "@speclink/ui";

export interface BackButtonProps {
  /** 會回到哪裡。 */
  label: string;
  /** `label` 沒有寫出「返回」時的完整名稱，也是滑鼠提示。 */
  name?: string;
  /** 現在不能返回的原因；沒有時可以按。 */
  blocked?: string;
  onBack: () => void;
}

/** 左上角回到上一層的按鈕，每個地方都用這一顆。在主區上方時和 Esc 相同。 */
export function BackButton({ label, name, blocked, onBack }: BackButtonProps) {
  return (
    // 停用的按鈕收不到滑鼠，提示寫在外層。
    <span title={blocked ?? name} className="flex max-w-[40%] shrink-0">
      <Button type="button" variant="outline" size="sm" className="min-w-0" aria-label={name} disabled={blocked !== undefined} onClick={onBack}>
        <ChevronLeft aria-hidden="true" className="h-3.5 w-3.5 shrink-0" />
        <span className="truncate">{label}</span>
      </Button>
    </span>
  );
}
