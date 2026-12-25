import { ArrowLeft } from "lucide-react";
import { Button } from "@speclink/ui";

/** 主區左上角回到上一層的按鈕，和 Esc 相同；`label` 寫出會回到哪裡。 */
export function BackButton({ label, onBack }: { label: string; onBack: () => void }) {
  return (
    <Button type="button" variant="ghost" size="sm" className="-ml-2 max-w-[40%] gap-1.5" onClick={onBack}>
      <ArrowLeft aria-hidden="true" className="h-4 w-4" />
      <span className="truncate">{label}</span>
    </Button>
  );
}
