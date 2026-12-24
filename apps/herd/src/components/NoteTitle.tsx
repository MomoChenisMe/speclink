import type { ReactNode } from "react";
import { X } from "lucide-react";
import { Button, useI18n } from "@speclink/ui";

/** 說明框的標題，右邊有收起它的「✕」。 */
export function NoteTitle({ children, onClose }: { children: ReactNode; onClose: () => void }) {
  const { t } = useI18n();
  return (
    <span className="flex items-center gap-2 text-[13px]">
      <span className="min-w-0 flex-1 whitespace-pre-line break-words">{children}</span>
      <Button type="button" variant="subtle" size="icon-xs" aria-label={t("note.close")} onClick={onClose}>
        <X aria-hidden="true" className="h-3.5 w-3.5" />
      </Button>
    </span>
  );
}
